//! Rules that apply another rule to each of several things.

use std::sync::Arc;

use super::parts::{Apply, At, Between, From, To, directions, holds, or_usual};
use super::{Moves, Purpose, Then, attach};
use crate::direction::Facing;
use crate::language::Call;
use crate::play::{Effect, Move};
use crate::rules::groups::each_group;
use crate::rules::{
    Bool, Builder, Context, Directions, Int, Numbers, Result, Role, Sites, StackEnd, View, Who,
};
use crate::site::{OFF, SiteType};
use crate::state::Location;

/// A rule for each of several things.
#[derive(Clone, Debug)]
pub(super) enum Each {
    Piece(Pieces),
    Die(Dice),
    Site(OnSites),
    /// For each group of pieces.
    Group(Groups),
    Value(Values, Moves),
    /// For some players, or for all of them.
    Player(Option<Numbers>, Moves),
    Team(Moves),
    Direction(Box<Ways>),
    Level(Levels),
}

/// For each piece of a player.
#[derive(Clone, Debug)]
pub(super) struct Pieces {
    /// Only pieces on this kind of site.
    kind: Option<SiteType>,
    /// Only pieces in this container.
    container: Int,
    /// Which components take part, by their owner. The last list is the one for all players.
    components: Vec<Vec<i32>>,
    /// Applies instead of the piece's own rule.
    rule: Option<Moves>,
    player: Who,
    /// Whether only pieces on top of their stack take part.
    top: Bool,
}

/// For each die that was thrown.
#[derive(Clone, Debug)]
pub(super) struct Dice {
    hand: Int,
    /// Whether dice can also be used together.
    combined: Bool,
    /// Whether equal dice are used twice.
    replay_double: Bool,
    test: Bool,
    rule: Moves,
}

/// For each site of a set, with another rule for when nothing can be done there.
#[derive(Clone, Debug)]
pub(super) struct OnSites {
    sites: Sites,
    rule: Moves,
    otherwise: Option<Moves>,
    then: Option<Arc<Then>>,
}

/// For each site that lies in some direction from a site.
#[derive(Clone, Debug)]
pub(super) struct Ways {
    from: From,
    directions: Directions,
    /// How far to look, and what has to hold on the way.
    between: Between,
    test: Option<Bool>,
    rule: Moves,
}

/// For each group of the mover's pieces, or of pieces that pass a test.
#[derive(Clone, Debug)]
pub(super) struct Groups {
    kind: SiteType,
    directions: Directions,
    of: Option<Bool>,
    rule: Moves,
}

/// For each piece of a stack.
#[derive(Clone, Debug)]
pub(super) struct Levels {
    kind: Option<SiteType>,
    at: Int,
    /// Which piece comes first.
    from: StackEnd,
    rule: Moves,
}

/// The numbers that a rule is applied to.
#[derive(Clone, Debug)]
pub(super) enum Values {
    Listed(Numbers),
    Between(Int, Int),
}

impl Each {
    /// Whether the rule deals with what follows itself, or Java forgets it.
    pub(super) fn drops_then(&self) -> bool {
        matches!(self, Self::Site(_) | Self::Player(..))
    }

    pub(super) fn generate(&self, ctx: &mut Context<'_>) -> Vec<Move> {
        match self {
            Self::Piece(pieces) => pieces.generate(ctx),
            Self::Die(dice) => dice.generate(ctx),
            Self::Site(on) => on.generate(ctx),
            Self::Group(groups) => groups.generate(ctx),
            Self::Value(values, rule) => values.generate(rule, ctx),
            Self::Player(players, rule) => for_players(players.as_ref(), rule, ctx),
            Self::Team(rule) => for_teams(rule, ctx),
            Self::Direction(ways) => ways.generate(None, ctx),
            Self::Level(levels) => levels.generate(ctx),
        }
    }

    pub(super) fn is_direction(&self) -> bool {
        matches!(self, Self::Direction(_))
    }

    /// The moves of [`Self::generate`] that go to a site. Moves to other sites may be among them.
    pub(super) fn moves_to(&self, target: i32, ctx: &mut Context<'_>) -> Vec<Move> {
        match self {
            Self::Direction(ways) => ways.generate(Some(target), ctx),
            _ => self.generate(ctx),
        }
    }

    /// Whether some move goes to a site.
    pub(super) fn can_move_to(&self, target: i32, ctx: &mut Context<'_>) -> bool {
        match self {
            Self::Piece(pieces) => {
                let leads = |rule: &Moves, ctx: &mut Context<'_>| rule.leads_to(target, ctx);
                pieces.visit(Some(target), ctx, &leads, &mut |found, _| found)
            }
            _ => self.moves_to(target, ctx).iter().any(|m| m.to == target),
        }
    }

    /// Whether some move passes a test. Pieces are only looked at until one does.
    pub(super) fn any(
        &self,
        purpose: Purpose,
        ctx: &mut Context<'_>,
        test: &mut dyn FnMut(&Move, &mut Context<'_>) -> bool,
    ) -> bool {
        let only = purpose.only();
        match self {
            Self::Piece(pieces) => {
                let mover = match purpose {
                    Purpose::Probe => pieces.player.number(ctx),
                    Purpose::List | Purpose::Reach(_) => ctx.mover(),
                };
                let find = |rule: &Moves, ctx: &mut Context<'_>| rule.moves_for(purpose, ctx);
                pieces.visit(only, ctx, &find, &mut |found, ctx| {
                    found.into_iter().any(|m| test(&Move { mover, ..m }, ctx))
                })
            }
            Self::Level(levels) => levels.visit(ctx, &mut |rule, ctx| rule.any(purpose, ctx, test)),
            _ => match only {
                Some(target) => self.moves_to(target, ctx).iter().any(|m| test(m, ctx)),
                None => self.generate(ctx).iter().any(|m| test(m, ctx)),
            },
        }
    }
}

impl Groups {
    fn generate(&self, ctx: &mut Context<'_>) -> Vec<Move> {
        let mut moves = vec![];
        each_group(ctx, self.kind, &self.directions, self.of.as_ref(), |ctx| {
            moves.extend(self.rule.generate(ctx));
            true
        });
        moves
    }
}

impl Values {
    fn generate(&self, rule: &Moves, ctx: &mut Context<'_>) -> Vec<Move> {
        let before = ctx.vars.value;
        let mut moves = vec![];
        let mut look = |value, ctx: &mut Context<'_>| {
            ctx.vars.value = value;
            moves.extend(rule.generate(ctx));
            ctx.budget.spend(1)
        };
        match self {
            Self::Listed(numbers) => {
                let numbers = numbers.eval(ctx);
                numbers.into_iter().all(|value| look(value, ctx));
            }
            Self::Between(min, max) => {
                let (min, max) = (min.eval(ctx), max.eval(ctx));
                (min..=max).all(|value| look(value, ctx));
            }
        }
        ctx.vars.value = before;
        moves
    }
}

/// The moves of a rule for each of these players, or for all of them.
fn for_players(players: Option<&Numbers>, rule: &Moves, ctx: &mut Context<'_>) -> Vec<Move> {
    let before = ctx.vars.player;
    let count = ctx.players();
    let players = match players {
        Some(players) => players.eval(ctx),
        None => (1..=count).collect(),
    };
    let mut moves = vec![];
    for player in players.into_iter().filter(|player| (0..=count + 1).contains(player)) {
        ctx.vars.player = player;
        moves.extend(rule.generate(ctx));
    }
    ctx.vars.player = before;
    moves
}

/// The moves of a rule for each team that has players.
fn for_teams(rule: &Moves, ctx: &mut Context<'_>) -> Vec<Move> {
    let before = ctx.vars.team.take();
    let count = ctx.players();
    let mut moves = vec![];
    for team in 1..=count as usize {
        let teams = &ctx.play.state.players;
        let members = (1..=count).filter(|&player| teams.team(player as usize) == Some(team));
        let members: Arc<[i32]> = members.collect();
        if !members.is_empty() {
            ctx.vars.team = Some(members);
            moves.extend(rule.generate(ctx));
        }
    }
    ctx.vars.team = before;
    moves
}

impl Levels {
    fn generate(&self, ctx: &mut Context<'_>) -> Vec<Move> {
        let mut moves = vec![];
        self.visit(ctx, &mut |rule, ctx| {
            moves.extend(rule.generate(ctx));
            false
        });
        moves
    }

    /// Looks at the rule on each level until it is enough.
    fn visit(
        &self,
        ctx: &mut Context<'_>,
        enough: &mut dyn FnMut(&Moves, &mut Context<'_>) -> bool,
    ) -> bool {
        let site = self.at.eval(ctx);
        // In a hand, Java looks at cells whatever the rule says.
        let kind = self.kind.unwrap_or(ctx.game.default_site);
        let kind = ctx.play.state.layout().kind_at(kind, site);
        let before = (ctx.vars.to, ctx.vars.site);
        let last = ctx.play.state.stack_size(kind, site) as i32 - 1;
        let level = |step| if self.from == StackEnd::FromBottom { step } else { last - step };
        let is_found = (0..=last).any(|step| {
            ctx.vars.level = level(step);
            enough(&self.rule, ctx)
        });
        if last >= 0 {
            // Java always leaves the last level in place for the rules that come after.
            ctx.vars.level = level(last);
        }
        (ctx.vars.to, ctx.vars.site) = before;
        is_found
    }
}

impl Pieces {
    fn generate(&self, ctx: &mut Context<'_>) -> Vec<Move> {
        let mut moves = vec![];
        let mover = ctx.mover();
        self.visit(None, ctx, &Moves::generate, &mut |found, _| {
            moves.extend(found.into_iter().map(|m| Move { mover, ..m }));
            false
        });
        moves
    }

    /// Looks for something in the rule of each piece until it is enough. With `only`, pieces that
    /// cannot move to that site may be passed over.
    fn visit<T>(
        &self,
        only: Option<i32>,
        ctx: &mut Context<'_>,
        find: &dyn Fn(&Moves, &mut Context<'_>) -> T,
        enough: &mut dyn FnMut(T, &mut Context<'_>) -> bool,
    ) -> bool {
        let outer = ctx.vars.outdated.take();
        let found = self.look_through(only, ctx, find, enough);
        let own = ctx.vars.outdated.take();
        ctx.vars.outdated = outer.or(own);
        found
    }

    fn look_through<T>(
        &self,
        only: Option<i32>,
        ctx: &mut Context<'_>,
        find: &dyn Fn(&Moves, &mut Context<'_>) -> T,
        enough: &mut dyn FnMut(T, &mut Context<'_>) -> bool,
    ) -> bool {
        let player = self.player.number(ctx);
        let container = usize::try_from(self.container.eval(ctx)).unwrap_or(usize::MAX);
        let top = self.top.eval(ctx);
        let everyone = matches!(self.player, Who::Role(Role::All | Role::Each));
        let components = usize::try_from(player).ok().and_then(|p| self.components.get(p));
        let shape = ctx.play.state.layout().features().containers.get(container).copied();
        let (Some(components), Some(shape), true) =
            (components, shape, ctx.play.standing.outcome.is_none())
        else {
            return false;
        };
        let kind = self.kind.unwrap_or(ctx.game.default_site);
        let first = shape.first_site as i32;
        let count = if container == 0 { ctx.play.state.board_sites(kind) } else { shape.sites };
        let sites = first..first + count as i32;
        let (game, board) = (ctx.game, ctx.board());
        for &component in components {
            let own = || game.piece_moves.get(component as usize)?.as_ref();
            let rule = self.rule.as_ref().or_else(own);
            let lines = only.and_then(|target| Some((rule?.lines()?, target)));
            let owner = if everyone { ctx.play.state.layout().owner(component) } else { player };
            for index in 0.. {
                let Some(place) = self.place(owner, component, index, everyone, ctx) else { break };
                if !ctx.budget.spend(1) {
                    return false;
                }
                let Some(rule) = rule else { continue };
                let beside = lines.filter(|&(kind, to)| !board.in_line(kind, place.site, to));
                if let Some((_, target)) = beside {
                    let goes = |m: &Move| m.to == target;
                    let reached = ctx.rehearse(|ctx| {
                        at_piece(place, player, ctx, |ctx| rule.generate(ctx)).iter().any(goes)
                    });
                    debug_assert!(ctx.is_as_rehearsed(reached, &false), "no line to {target}");
                    continue;
                }
                // The stack is that of the chosen container, which may be a hand.
                let holder = ctx.play.state.container(container);
                let height = || holder.map_or(0, |held| held.stack_size(kind, place.site)) as i32;
                if !sites.contains(&place.site) || top && height() != place.level + 1 {
                    continue;
                }
                let found = at_piece(place, player, ctx, |ctx| find(rule, ctx));
                if enough(found, ctx) {
                    return true;
                }
            }
        }
        false
    }

    /// The place of one of the pieces of this kind. Java goes on with the lists that it had when it
    /// began, even once a move that was tried has changed them.
    fn place(
        &self,
        owner: i32,
        component: i32,
        index: usize,
        everyone: bool,
        ctx: &Context<'_>,
    ) -> Option<Location> {
        let owned = &ctx.play.state.owned;
        let outdated = ctx.vars.outdated.as_ref().filter(|_| everyone || !owned.is_flat());
        let places = outdated.unwrap_or(owned).locations(usize::try_from(owner).ok()?, component);
        match self.kind {
            Some(kind) => places.iter().rev().filter(|place| place.kind == kind).nth(index),
            None => places.get(index),
        }
        .copied()
    }
}

/// Looks from the place of a piece, as its player.
fn at_piece<T>(
    place: Location,
    player: i32,
    ctx: &mut Context<'_>,
    look: impl FnOnce(&mut Context<'_>) -> T,
) -> T {
    let before = (ctx.vars.from, ctx.vars.level);
    (ctx.vars.from, ctx.vars.level) = (place.site, place.level);
    let found = as_owner(player, ctx, look);
    (ctx.vars.from, ctx.vars.level) = before;
    found
}

/// Looks as the player whose piece it is: a piece of another player moves as if it were that
/// player's turn.
fn as_owner<T>(player: i32, ctx: &mut Context<'_>, look: impl FnOnce(&mut Context<'_>) -> T) -> T {
    let mover = ctx.mover();
    if player == mover || player == 0 || player > ctx.players() {
        look(ctx)
    } else {
        ctx.as_player(player, mover, mover, look)
    }
}

impl Dice {
    fn generate(&self, ctx: &mut Context<'_>) -> Vec<Move> {
        let hand = self.hand.eval(ctx);
        let index = usize::try_from(hand).unwrap_or(usize::MAX);
        let thrown = ctx.play.state.dice.current.get(index).cloned();
        let (Some(thrown), Some(site)) = (thrown, ctx.dice_sites(index).map(|sites| sites.start))
        else {
            return vec![];
        };
        let equal = thrown.windows(2).all(|pair| pair[0] == pair[1]);
        let double = self.replay_double.eval(ctx) && equal;
        let before = ctx.vars.pips;
        let used = |die: usize| Effect::UseDie { hand, die: die as i32, site: site + die as i32 };
        let mut moves = vec![];
        for (die, &pips) in thrown.iter().enumerate() {
            let mut effects = vec![used(die)];
            let temp = ctx.play.state.temp();
            if double {
                effects.push(Effect::SetTemp(if temp == OFF { pips } else { OFF }));
            } else if temp != OFF {
                effects.extend(ctx.dice_showing(temp - 1));
            }
            self.with_pips(pips, &effects, &mut moves, ctx);
        }
        if self.combined.eval(ctx) {
            for dice in combinations(thrown.len()) {
                if dice.iter().all(|&die| thrown[die] != 0) {
                    let pips = dice.iter().map(|&die| thrown[die]).sum();
                    let effects: Vec<Effect> = dice.iter().map(|&die| used(die)).collect();
                    self.with_pips(pips, &effects, &mut moves, ctx);
                }
            }
        }
        ctx.vars.pips = before;
        moves
    }

    /// Adds the moves for one number of pips, each with some effects at its end.
    fn with_pips(&self, pips: i32, add: &[Effect], moves: &mut Vec<Move>, ctx: &mut Context<'_>) {
        ctx.vars.pips = pips;
        if !self.test.eval(ctx) {
            return;
        }
        for mut m in self.rule.generate(ctx) {
            for _ in 0..m.copies {
                m.actions.extend(add.iter().map(|effect| effect.clone().follows()));
            }
            moves.push(m);
        }
    }
}

/// Which dice can be used together: both of two, or all three and then each two of three.
fn combinations(dice: usize) -> &'static [&'static [usize]] {
    match dice {
        2 => &[&[0, 1]],
        3 => &[&[0, 1, 2], &[0, 1], &[0, 2], &[1, 2]],
        _ => &[],
    }
}

impl OnSites {
    fn generate(&self, ctx: &mut Context<'_>) -> Vec<Move> {
        let before = (ctx.vars.to, ctx.vars.site);
        let mut moves = vec![];
        for site in self.sites.eval(ctx).iter() {
            (ctx.vars.to, ctx.vars.site) = (site, site);
            moves.extend(self.rule.generate(ctx));
        }
        if moves.is_empty()
            && let Some(otherwise) = &self.otherwise
        {
            return otherwise.generate(ctx);
        }
        attach(&mut moves, self.then.as_ref());
        (ctx.vars.to, ctx.vars.site) = before;
        moves
    }
}

impl Ways {
    /// With `only`, moves to other sites may be left out.
    fn generate(&self, only: Option<i32>, ctx: &mut Context<'_>) -> Vec<Move> {
        // Java finds no moves from a set of sites.
        let At::Site(start) = &self.from.at else { return vec![] };
        let (kind, from) = (self.from.kind, start.eval(ctx));
        let board = ctx.board();
        if board.element(kind, from).is_none() {
            return vec![];
        }
        let (min, max) = self.between.range.as_ref().map_or((1, 1), |range| range.eval(ctx));
        let before = (ctx.vars.from, ctx.vars.to, ctx.vars.between);
        if before.0 < 0 {
            return vec![];
        }
        // The piece that looks is the one of the enclosing rule, which need not stand at the start.
        // An empty site sees like a piece that faces nowhere.
        let piece = ctx.play.state.what(kind, before.0);
        let view =
            View { piece: Some(piece), facing: self.facing(kind, ctx), ..View::from(kind, from) };
        // If every move goes to the end of a line, only the lines through a site can lead there.
        let through = only
            .filter(|_| self.rule.ends_at_to() && !ctx.play.state.layout().features().large.any());
        if through.is_some_and(|only| !board.in_line(kind, from, only)) {
            return vec![];
        }
        let looks_between = min > 1 && self.between.test.is_some();
        // The test of `between` can ask for `to`, which is still the one of the line before.
        let through = through.filter(|_| !looks_between);
        let ways = self.directions.eval(view, ctx);
        let mut moves = vec![];
        for &way in ways.iter() {
            for radial in board.radials(kind, from, way) {
                let sites = radial.ahead(max);
                if through.is_some_and(|only| !sites.contains(&only)) {
                    continue;
                }
                for (steps, &to) in (1..).zip(sites) {
                    if !ctx.budget.spend(1) {
                        return moves;
                    }
                    if looks_between && steps < min {
                        ctx.vars.between = to;
                        // Java leaves `between` in place when this does not hold.
                        if !holds(self.between.test.as_ref(), ctx) {
                            break;
                        }
                        ctx.vars.between = before.2;
                    }
                    ctx.vars.to = to;
                    if !holds(self.test.as_ref(), ctx) {
                        break;
                    }
                    if steps >= min {
                        moves.extend(match only {
                            Some(target) => self.rule.moves_to(target, ctx),
                            None => self.rule.generate(ctx),
                        });
                    }
                }
            }
        }
        (ctx.vars.from, ctx.vars.to, ctx.vars.between) = before;
        moves
    }

    /// Which way the enclosing move goes, if it is a single step. Pieces then see from that side.
    fn facing(&self, kind: SiteType, ctx: &Context<'_>) -> Option<Facing> {
        let (from, to) = (ctx.vars.from, ctx.vars.to);
        let board = ctx.board();
        let steps = board.steps(kind, from).iter();
        let steps = steps.filter(|step| step.kind() == kind && step.to() == to);
        let ways = steps.fold(0, |all, step| all | step.ways());
        let known = board.directions(kind, crate::board::Relation::All).iter();
        known.copied().rfind(|facing| ways & facing.direction().bit() != 0)
    }
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Each> {
    let args = b.args(call);
    Ok(match call.word() {
        "Piece" => Each::Piece(pieces(call, b)?),
        "Die" => Each::Die(Dice {
            hand: args.or("handDiceIndex", Int::Const(0))?,
            combined: args.or("combined", Bool::Const(false))?,
            replay_double: args.or("replayDouble", Bool::Const(false))?,
            test: args.or("if", Bool::Const(true))?,
            rule: args.get("moves")?,
        }),
        "Site" => Each::Site(OnSites {
            sites: args.get("regionFn")?,
            rule: args.get("generator")?,
            otherwise: args.get("noMoveYet")?,
            then: args.get("then")?,
        }),
        "Value" => {
            let values = match args.get("values")? {
                Some(numbers) => Values::Listed(numbers),
                None => Values::Between(args.get("min")?, args.get("max")?),
            };
            Each::Value(values, args.get("generator")?)
        }
        "Group" => Each::Group(Groups {
            kind: args.kind("type")?,
            directions: directions(args)?,
            of: args.get("if")?,
            rule: args.get("moves")?,
        }),
        "Team" => Each::Team(args.get("moves")?),
        "Direction" => Each::Direction(ways(call, b)?.into()),
        "Level" => Each::Level(Levels {
            kind: args.get("type")?,
            at: args.get("site")?,
            from: args.or("stackDirection", StackEnd::FromTop)?,
            rule: args.get("moves")?,
        }),
        "Player" => Each::Player(None, args.get("moves")?),
        _ if args.has("players") => Each::Player(Some(args.get("players")?), args.get("moves")?),
        _ => return Err(b.unsupported(call)),
    })
}

fn pieces(call: &Call, b: &Builder<'_>) -> Result<Pieces> {
    let args = b.args(call);
    let names: Vec<Arc<str>> = args.list("item", "items")?;
    let player = args.any(&["player", "role"])?.unwrap_or(Who::Role(Role::Mover));
    let everyone = matches!(player, Who::Role(Role::All | Role::Each));
    let shared = b.players + 1;
    let of = |owner: i32| {
        b.equipment.components_where(|component| {
            (component.owner == owner || everyone && owner == shared)
                && (names.is_empty() || names.iter().any(|name| component.is_called(name)))
        })
    };
    let container = match args.get::<Option<Arc<str>>>("containerName")? {
        Some(name) => {
            let containers = b.equipment.containers.iter();
            let index = containers.zip(0..).find(|(container, _)| *container.name == *name);
            Int::Const(index.map_or(0, |(_, index)| index))
        }
        None => args.unprepared_or("container", Int::Const(0))?,
    };
    Ok(Pieces {
        kind: args.get("on")?,
        container,
        components: (0..=shared).map(of).collect(),
        rule: args.get("specificMoves")?,
        player,
        top: args.unprepared_or("top", Bool::Const(false))?,
    })
}

fn ways(call: &Call, b: &Builder<'_>) -> Result<Ways> {
    let args = b.args(call);
    let to: Option<To> = args.get("to")?;
    let (test, effect) =
        to.map_or((None, None), |to| (to.test, to.apply.and_then(|Apply { effect, .. }| effect)));
    let rule = match effect {
        Some(effect) => effect,
        None => args.get("moves")?,
    };
    Ok(Ways {
        from: or_usual(call, "from", b, From::usual)?,
        directions: directions(args)?,
        between: args.or("between", Between::default())?,
        test,
        rule,
    })
}
