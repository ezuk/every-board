//! Moves along a line of sites or a track, and shots along a line.

use super::parts::{Apply, At, From, Pieces, To, between, carry, holds, or_usual};
use super::travel::unwanted;
use crate::board::Stop;
use crate::direction::Direction;
use crate::language::Call;
use crate::play::{Action, Effect, Move, Place, Shift};
use crate::rules::range::INFINITY;
use crate::rules::{Bool, Builder, Context, Directions, Int, Result, View};
use crate::site::{OFF, SiteType};

/// A move along a line.
#[derive(Clone, Debug)]
pub(super) enum Slide {
    /// Moves a piece any number of steps.
    Piece(Box<Glide>),
    /// Puts a component any number of steps away.
    Shot(Box<Shot>),
}

/// Moves a piece any number of steps in a line, or along a track.
#[derive(Clone, Debug)]
pub(super) struct Glide {
    from: From,
    path: Path,
    /// The fewest and the most steps.
    fewest: Int,
    most: Int,
    /// What may be passed over. Only empty sites if nothing says.
    through: Option<Bool>,
    /// Where the slide must end.
    stop: Option<Bool>,
    /// Which of the moves found count.
    keep: Option<Bool>,
    /// What else happens where the slide ends.
    at_end: Option<Apply>,
    /// What happens to each site passed over.
    on_the_way: Option<Apply>,
    /// The component left on each site that the piece leaves.
    trail: Option<Int>,
    /// Whether the whole stack goes.
    stack: bool,
}

/// Which way a slide goes.
#[derive(Clone, Debug)]
enum Path {
    Lines(Directions),
    /// Along these tracks of the board. With every track, a move only counts after a bump.
    Tracks {
        tracks: Vec<usize>,
        after_bump: bool,
    },
}

/// Puts a component on any empty site in line with another.
#[derive(Clone, Debug)]
pub(super) struct Shot {
    from: From,
    direction: Directions,
    piece: Pieces,
    /// What may be shot over and onto. Only empty cells if nothing says.
    onto: Option<Bool>,
}

/// Where a slide starts, and what is the same for all its moves.
struct Start {
    site: i32,
    /// The level of the piece in its stack, or [`OFF`].
    level: i32,
    fewest: i32,
    most: i32,
    chosen: bool,
    /// The only site that is of interest, if there is one.
    only: Option<i32>,
}

impl Slide {
    pub(super) fn lines(&self) -> Option<SiteType> {
        match self {
            Self::Piece(glide) if matches!(glide.path, Path::Lines(_)) => glide.from.lines(),
            _ => None,
        }
    }

    pub(super) fn generate(
        &self,
        chosen: bool,
        only: Option<i32>,
        ctx: &mut Context<'_>,
    ) -> Vec<Move> {
        match self {
            Self::Piece(glide) => glide.generate(chosen, only, ctx),
            Self::Shot(shot) => shot.generate(chosen, ctx),
        }
    }
}

impl Glide {
    fn generate(&self, chosen: bool, only: Option<i32>, ctx: &mut Context<'_>) -> Vec<Move> {
        // Java finds no moves from a set of sites.
        let At::Site(at) = &self.from.at else { return vec![] };
        let (site, fewest) = (at.eval(ctx), self.fewest.eval(ctx));
        if site == OFF {
            return vec![];
        }
        let start = Start { site, level: OFF, fewest, most: 0, chosen, only };
        let before = (ctx.vars.from, ctx.vars.to, ctx.vars.between);
        let moves = match &self.path {
            Path::Lines(directions) => self.along_lines(directions, start, ctx),
            Path::Tracks { tracks, .. } if tracks.is_empty() => return vec![],
            Path::Tracks { tracks, after_bump } => {
                // Java works these out a second time.
                let (site, fewest) = (at.eval(ctx), self.fewest.eval(ctx));
                self.along_tracks(tracks, *after_bump, Start { site, fewest, ..start }, ctx)
            }
        };
        // Java forgets to put these back when the piece cannot start.
        if moves.is_some() {
            (ctx.vars.from, ctx.vars.to, ctx.vars.between) = before;
        }
        moves.unwrap_or_default()
    }

    /// The moves in every direction, unless the piece cannot start.
    fn along_lines(
        &self,
        directions: &Directions,
        start: Start,
        ctx: &mut Context<'_>,
    ) -> Option<Vec<Move>> {
        let (kind, board, between) = (self.from.kind, ctx.board(), ctx.vars.between);
        board.element(kind, start.site)?;
        ctx.vars.from = start.site;
        let directions = directions.eval(View::from(kind, start.site), ctx);
        let level = self.from.level.as_ref().map_or(OFF, |level| level.eval(ctx));
        if level < OFF {
            return None;
        }
        let most = self.most.eval(ctx);
        if !holds(self.from.test.as_ref(), ctx) {
            return None;
        }
        // What happens on the way changes `between` for the conditions that are asked next.
        let only = start.only.filter(|_| self.on_the_way.is_none());
        let start = Start { level, most, only, ..start };
        let mut moves = vec![];
        for &direction in directions.iter() {
            for radial in board.radials(kind, start.site, direction) {
                if only.is_none_or(|only| radial.sites().contains(&only)) {
                    ctx.vars.between = between;
                    self.along_line(radial.sites(), &start, &mut moves, ctx);
                }
            }
        }
        Some(moves)
    }

    /// Adds the moves along one line, which begins where the piece stands.
    fn along_line(
        &self,
        line: &[i32],
        start: &Start,
        moves: &mut Vec<Move>,
        ctx: &mut Context<'_>,
    ) {
        for (distance, &to) in line.iter().enumerate().skip(1) {
            if distance as i32 > start.most || !ctx.budget.spend(1) {
                return;
            }
            ctx.vars.to = to;
            let far_enough = start.fewest <= distance as i32;
            let must_stop = self.stop.as_ref().is_some_and(|stop| stop.eval(ctx)) && far_enough;
            if !must_stop {
                ctx.vars.between = to;
                if !self.passes(to, ctx) {
                    return;
                }
            }
            if far_enough && !unwanted(start.only, to) {
                moves.extend(self.slid(&line[..=distance], must_stop, start, ctx));
            }
            if must_stop {
                return;
            }
        }
    }

    /// Whether a slide can go on over a site.
    fn passes(&self, site: i32, ctx: &mut Context<'_>) -> bool {
        match &self.through {
            Some(through) => through.eval(ctx),
            None => ctx.play.state.is_empty(ctx.game.default_site, site),
        }
    }

    /// The move from the first of these sites to the last, unless it does not count.
    fn slid(
        &self,
        sites: &[i32],
        must_stop: bool,
        start: &Start,
        ctx: &mut Context<'_>,
    ) -> Option<Move> {
        let (&to, left) = sites.split_last()?;
        let passed = left.get(1..)?;
        let mut m = self.moved(to, start, ctx);
        // Short of the end, Java forgets the effect for stacks and levels.
        if must_stop || start.level == OFF && !self.stack {
            m = self.lead_at_end(m, ctx);
        }
        if let Some(trail) = &self.trail {
            let what = trail.eval(ctx);
            let kind = self.from.kind;
            m.actions.extend(left.iter().map(|&site| added(Place::new(kind, site), what)));
        }
        if let Some(apply) = &self.on_the_way {
            for &site in passed {
                ctx.vars.between = site;
                m = apply.lead(m, ctx);
            }
        }
        holds(self.keep.as_ref(), ctx).then(|| {
            let between = passed.to_vec();
            Move { from: start.site, to, between, mover: ctx.mover(), ..m }
        })
    }

    /// The move of the pieces alone.
    fn moved(&self, to: i32, start: &Start, ctx: &Context<'_>) -> Move {
        if start.level == OFF && !self.stack {
            return self.top_moved(to, start);
        }
        let kind = self.from.kind;
        let from = Place { level: start.level, ..Place::new(kind, start.site) };
        // Java counts these as chosen even when the rule is not a choice.
        carry(from, Place::new(kind, to), self.stack, true, ctx)
    }

    /// The move of the top piece. Java does not say at which level that is.
    fn top_moved(&self, to: i32, start: &Start) -> Move {
        let kind = self.from.kind;
        let effect = Effect::Shift(Shift::new(Place::new(kind, start.site), Place::new(kind, to)));
        Move::new(Action { effect, decision: start.chosen })
    }

    fn lead_at_end(&self, m: Move, ctx: &mut Context<'_>) -> Move {
        match &self.at_end {
            Some(apply) => apply.lead(m, ctx),
            None => m,
        }
    }

    /// The moves along every track, unless the piece cannot start.
    fn along_tracks(
        &self,
        tracks: &[usize],
        after_bump: bool,
        start: Start,
        ctx: &mut Context<'_>,
    ) -> Option<Vec<Move>> {
        ctx.vars.from = start.site;
        if !holds(self.from.test.as_ref(), ctx) {
            return None;
        }
        let start = Start { most: self.most.eval(ctx), ..start };
        let game = ctx.game;
        let mut moves = vec![];
        for track in tracks.iter().filter_map(|&track| game.equipment.board.tracks.get(track)) {
            for (place, stop) in track.stops.iter().enumerate() {
                if stop.site == start.site {
                    self.along_track(&track.stops, place, after_bump, &start, &mut moves, ctx);
                }
            }
        }
        Some(moves)
    }

    /// Adds the moves along one track, from one of its places.
    fn along_track(
        &self,
        stops: &[Stop],
        place: usize,
        after_bump: bool,
        start: &Start,
        moves: &mut Vec<Move>,
        ctx: &mut Context<'_>,
    ) {
        let mut bumps = 0;
        let mut at = stops.get(place);
        for distance in 1..=start.most.min(stops.len() as i32 - 1) {
            let Some(stop) = at else { return };
            let to = stop.next;
            if to < 0 || !ctx.budget.spend(1) {
                return;
            }
            bumps += stop.bump;
            ctx.vars.to = to;
            if bumps > 0 || !after_bump {
                let must_stop = self.stop.as_ref().is_some_and(|stop| stop.eval(ctx));
                let counts =
                    start.fewest <= distance && (must_stop || holds(self.keep.as_ref(), ctx));
                if counts && !unwanted(start.only, to) {
                    let mut m = self.top_moved(to, start);
                    // Along a track the effect only happens where the slide must end.
                    if must_stop {
                        m = self.lead_at_end(m, ctx);
                    }
                    // Java forgets to say who makes these moves.
                    moves.push(Move { from: start.site, to, mover: 0, ..m });
                }
                if counts && must_stop {
                    return;
                }
            }
            ctx.vars.between = to;
            if !self.passes(to, ctx) {
                return;
            }
            at = usize::try_from(stop.next_index).ok().and_then(|next| stops.get(next));
        }
    }
}

/// Putting one component on a site, as a consequence.
fn added(at: Place, what: i32) -> Action {
    let (state, rotation, value) = (OFF, OFF, OFF);
    Effect::Add { at, what, count: 1, state, rotation, value, stack: false }.follows()
}

impl Shot {
    fn generate(&self, chosen: bool, ctx: &mut Context<'_>) -> Vec<Move> {
        // Java finds no moves from a set of sites.
        let At::Site(at) = &self.from.at else { return vec![] };
        let site = at.eval(ctx);
        let before = (ctx.vars.to, ctx.vars.between);
        let kind = self.from.kind;
        let board = ctx.board();
        let what = self.piece.components.first().map_or(OFF, |piece| piece.eval(ctx));
        if board.element(kind, site).is_none() || what < 0 {
            return vec![];
        }
        let directions = self.direction.eval(View::from(kind, site), ctx);
        let mover = ctx.mover();
        let mut moves = vec![];
        let mut passed = vec![];
        for &direction in directions.iter() {
            for radial in board.radials(kind, site, direction) {
                passed.clear();
                ctx.vars.between = before.1;
                for &to in &radial.sites()[1..] {
                    ctx.vars.to = to;
                    if !ctx.budget.spend(1) || !self.lands(to, ctx) {
                        break;
                    }
                    ctx.vars.between = to;
                    let mut add = added(Place::new(kind, to), what);
                    add.decision = chosen;
                    let between = passed.clone();
                    moves.push(Move { from: to, to, between, mover, ..Move::new(add) });
                    passed.push(to);
                }
            }
        }
        (ctx.vars.to, ctx.vars.between) = before;
        moves
    }

    /// Whether a shot can reach a site.
    fn lands(&self, site: i32, ctx: &mut Context<'_>) -> bool {
        match &self.onto {
            Some(onto) => onto.eval(ctx),
            None => ctx.play.state.is_empty(SiteType::Cell, site),
        }
    }
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Slide> {
    let word = if call.name() == "Move" { call.word() } else { call.name() };
    if word == "Shoot" {
        Ok(Slide::Shot(shot(call, b)?.into()))
    } else {
        Ok(Slide::Piece(glide(call, b)?.into()))
    }
}

fn glide(call: &Call, b: &Builder<'_>) -> Result<Glide> {
    let args = b.args(call);
    let between = between(args)?;
    let to: Option<To> = args.get("to")?;
    let (stop, mut at_end) = to.map_or((None, None), |to| (to.test, to.apply));
    // The condition of the effect decides which moves count, not whether the effect happens.
    let keep = at_end.as_mut().and_then(|apply| apply.test.take());
    let (fewest, most) = match between.range {
        Some(range) => {
            let most = range.max.unwrap_or_else(|| range.min.clone());
            (range.min, most)
        }
        None => (Int::Const(OFF), Int::Const(INFINITY)),
    };
    let path = match args.get::<Option<std::sync::Arc<str>>>("track")? {
        Some(name) => {
            args.pass_over(&["directions"]);
            let every = &*name == "AllTracks";
            let all = b.equipment.board.tracks.iter().enumerate();
            let named = all.filter(|(_, track)| every || track.name == *name);
            Path::Tracks { tracks: named.map(|(index, _)| index).collect(), after_bump: every }
        }
        None => Path::Lines(args.or("directions", Directions::only(Direction::Adjacent))?),
    };
    Ok(Glide {
        from: or_usual(call, "from", b, From::usual)?,
        path,
        fewest,
        most,
        through: between.test,
        stop,
        keep,
        at_end,
        on_the_way: between.apply,
        trail: between.trail,
        stack: args.or("stack", false)?,
    })
}

fn shot(call: &Call, b: &Builder<'_>) -> Result<Shot> {
    let args = b.args(call);
    args.pass_over(&["between"]);
    let from =
        or_usual(call, "from", b, |b| From { at: At::Site(Int::last_to()), ..From::usual(b) })?;
    let to: Option<To> = args.get("to")?;
    Ok(Shot {
        from,
        direction: Directions::only(args.or("dirn", Direction::Adjacent)?),
        piece: args.unprepared("what")?,
        onto: to.and_then(|to| to.test),
    })
}
