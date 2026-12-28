//! Sowing seeds, as in mancala games.

use std::sync::Arc;

use super::Moves;
use super::parts::holds;
use crate::board::{Stop, Track};
use crate::language::Call;
use crate::play::{Action, Effect, Move, Place, Shift};
use crate::rules::{Bool, Builder, Context, Int, Result};
use crate::site::{OFF, SiteType};

/// How many holes in a row can be passed over. Java stops there too.
const MAX_SKIPS: usize = 10_000;

/// Java stops playing altogether when this happens.
const OFF_THE_END: &str = "Sowing runs off the end of its track";

/// Spreads the pieces of a site over the sites that follow it on a track.
#[derive(Clone, Debug)]
pub(super) struct Sow {
    kind: SiteType,
    start: Int,
    count: Int,
    per_hole: Int,
    /// The track to follow, by name. Without a name it is the first one.
    track: Option<Arc<str>>,
    owner: Option<Int>,
    /// Whether the starting site gets seeds when the sowing comes round to it.
    include_self: bool,
    /// Whether the first seeds stay at the starting site.
    origin: Option<Bool>,
    /// Which holes get nothing.
    skip: Option<Bool>,
    /// What happens before each hole gets its seeds.
    on_the_way: Option<Moves>,
    capture: Option<Capture>,
}

/// What happens where the sowing ends.
#[derive(Clone, Debug)]
struct Capture {
    test: Option<Bool>,
    effect: Moves,
    /// Whether to go on to the sites before.
    backtracking: Option<Bool>,
    /// Whether to go on to the sites after.
    forward: Option<Bool>,
}

/// The track that sowing and `(firstMoveOnTrack ...)` mean by a name and an owner.
pub(super) fn track_for<'a>(
    tracks: &'a [Track],
    name: Option<&str>,
    owner: i32,
) -> Option<&'a Track> {
    tracks.iter().find(|track| match name {
        None => true,
        Some(name) if owner == OFF => track.name == name,
        Some(name) => track.owner == owner && track.name.contains(name),
    })
}

/// A place on a track as an index, which is past the end where there is none.
fn index(place: i32) -> usize {
    usize::try_from(place).unwrap_or(usize::MAX)
}

impl Sow {
    pub(super) fn generate(&self, _chosen: bool, ctx: &mut Context<'_>) -> Vec<Move> {
        let start = self.start.eval(ctx);
        let count = self.count.eval(ctx);
        let per_hole = self.per_hole.eval(ctx);
        let before = (ctx.vars.from, ctx.vars.to, ctx.vars.value);
        let owner = self.owner.as_ref().map_or(OFF, |owner| owner.eval(ctx));
        let tracks = &ctx.game.equipment.board.tracks;
        let Some(track) = track_for(tracks, self.track.as_deref(), owner) else { return vec![] };

        let at = track.index_of(start).unwrap_or(track.stops.len());
        let mut hand = Hand { start, count, sown: 0, lost: false, at, m: Move::default() };
        ctx.vars.from = start;
        if self.origin.as_ref().is_some_and(|origin| origin.eval(ctx)) {
            self.pass_by(&mut hand, ctx);
            self.drop_seeds(&mut hand, start, per_hole, ctx);
            ctx.vars.to = start;
        }
        ctx.vars.from = before.0;
        // Java forgets to put `to` and `value` back when the start is not on the track.
        if !self.go_round(&mut hand, track, ctx) {
            return vec![];
        }
        if hand.lost {
            ctx.budget.fail(OFF_THE_END);
            return vec![];
        }
        if let Some(capture) = &self.capture {
            let captured = capture.actions(&hand, track, ctx);
            hand.m.actions.extend(captured);
        }
        (ctx.vars.from, ctx.vars.to, ctx.vars.value) = before;
        vec![hand.m]
    }

    /// Goes along the track until the seeds have run out. Says whether that worked.
    fn go_round(&self, hand: &mut Hand, track: &Track, ctx: &mut Context<'_>) -> bool {
        let (mut holes, mut skipped) = (0, 0);
        while hand.sown < hand.count && holes < hand.count {
            if !ctx.budget.spend(1) {
                return false;
            }
            ctx.vars.value = hand.count - holes;
            let Some(mut stop) = hand.stop(track, ctx) else { return false };
            ctx.vars.to = stop.next;
            if self.skip.as_ref().is_some_and(|skip| skip.eval(ctx)) && skipped < MAX_SKIPS {
                skipped += 1;
                hand.at = index(stop.next_index);
                continue;
            }
            skipped = 0;
            if !self.include_self && stop.next == hand.start {
                hand.at = index(stop.next_index);
                let Some(after) = hand.stop(track, ctx) else { return false };
                stop = after;
            }
            let per_hole = self.per_hole.eval(ctx);
            self.pass_by(hand, ctx);
            self.drop_seeds(hand, stop.next, per_hole, ctx);
            hand.at = index(stop.next_index);
            holes += 1;
        }
        true
    }

    /// The change that takes one seed from the starting site to another.
    fn seed(&self, start: i32, to: i32, ctx: &Context<'_>) -> Action {
        let kind = self.kind;
        let state = &ctx.play.state;
        // Java names what the hole has already, unless the starting site has the same.
        let differing = |from: i32, to: i32| if from == to { OFF } else { to };
        let shift = Shift {
            state: differing(state.state(kind, start), state.state(kind, to)),
            rotation: differing(state.rotation(kind, start), state.rotation(kind, to)),
            value: differing(state.value(kind, start), state.value(kind, to)),
            ..Shift::new(Place::new(kind, start), Place::new(kind, to))
        };
        Action { effect: Effect::Shift(shift), decision: false }
    }

    /// Adds what happens on the way to a hole.
    fn pass_by(&self, hand: &mut Hand, ctx: &mut Context<'_>) {
        if let Some(rule) = &self.on_the_way {
            let passed = rule.generate(ctx).into_iter().flat_map(|passed| passed.actions);
            hand.m.actions.extend(passed);
        }
    }

    /// Gives a hole its seeds, as long as there are any left.
    fn drop_seeds(&self, hand: &mut Hand, to: i32, per_hole: i32, ctx: &Context<'_>) {
        let dropped = per_hole.min(hand.count.saturating_sub(hand.sown)).max(0);
        hand.sown = hand.sown.saturating_add(per_hole.max(0));
        if to < 0 {
            hand.lost |= dropped > 0;
        } else if ctx.budget.keep(dropped as usize) {
            let seed = self.seed(hand.start, to, ctx);
            hand.m.actions.extend(std::iter::repeat_n(seed, dropped as usize));
        }
    }
}

/// The seeds of one sowing, on their way round.
struct Hand {
    /// The site that they come from.
    start: i32,
    /// How many there are.
    count: i32,
    /// How many of them the holes have been given.
    sown: i32,
    /// Whether some of them have left the board.
    lost: bool,
    /// The place on the track before the next hole.
    at: usize,
    /// What has happened so far.
    m: Move,
}

impl Hand {
    /// The stop before the next hole. There is none if the sowing starts beside the track.
    fn stop<'t>(&self, track: &'t Track, ctx: &Context<'_>) -> Option<&'t Stop> {
        let stop = track.stops.get(self.at);
        if stop.is_none() && self.at != track.stops.len() {
            ctx.budget.fail(OFF_THE_END);
        }
        stop
    }
}

impl Capture {
    /// What is captured once the seeds have been sown.
    fn actions(&self, hand: &Hand, track: &Track, ctx: &mut Context<'_>) -> Vec<Action> {
        let (start, mut at) = (hand.start, hand.at);
        ctx.ahead(|ahead| {
            ahead.make(&hand.m, false);
            let mut captured = vec![];
            // Java looks at no more sites than the track has.
            for _ in 0..track.stops.len() {
                if !ahead.budget.spend(1) || !holds(self.test.as_ref(), ahead) {
                    break;
                }
                ahead.vars.from = start;
                let game = ahead.game;
                for m in self.effect.generate(ahead) {
                    let done = ahead.ahead(|after| game.carry_out(&m, after));
                    captured.extend_from_slice(&done.actions);
                }
                if self.backtracking.is_none() && self.forward.is_none() {
                    break;
                }
                if let Some(test) = &self.backtracking {
                    if !test.eval(ahead) {
                        break;
                    }
                    let Some(stop) = track.stops.get(at) else { break };
                    at = index(stop.previous_index);
                    ahead.vars.to = stop.previous;
                    if !test.eval(ahead) || stop.previous == start {
                        break;
                    }
                }
                if let Some(test) = &self.forward {
                    if !test.eval(ahead) {
                        break;
                    }
                    let Some(stop) = track.stops.get(at) else { break };
                    if !track.looped && stop.next == OFF {
                        break;
                    }
                    at = index(stop.next_index);
                    ahead.vars.to = stop.next;
                    if !test.eval(ahead) {
                        break;
                    }
                }
            }
            captured
        })
    }
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Sow> {
    let args = b.args(call);
    let kind = args.kind("type")?;
    let start: Int = args.or("start", Int::last_to())?;
    let count = match args.get("count")? {
        Some(count) => count,
        None => Int::count_at(b.default_site, start.clone()),
    };
    let capture = match args.get("apply")? {
        None => {
            // Without anything to do at the end, Java never asks whether to do it.
            args.pass_over(&["if", "backtracking", "forward"]);
            None
        }
        Some(effect) => Some(Capture {
            test: args.get("if")?,
            effect,
            backtracking: args.get("backtracking")?,
            forward: args.get("forward")?,
        }),
    };
    Ok(Sow {
        kind,
        start,
        count,
        per_hole: args.or("numPerHole", Int::Const(1))?,
        track: args.get("trackName")?,
        owner: args.get("owner")?,
        include_self: args.or("includeSelf", true)?,
        origin: args.get("origin")?,
        skip: args.get("skipIf")?,
        on_the_way: args.get("sowEffect")?,
        capture,
    })
}
