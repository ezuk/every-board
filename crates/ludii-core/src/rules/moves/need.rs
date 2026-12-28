//! Rules that only let some of another rule's moves through.

use std::sync::Arc;

use super::sow::track_for;
use super::{Moves, Purpose};
use crate::board::Track;
use crate::budget::Budget;
use crate::language::Call;
use crate::play::{Action, Effect, Move};
use crate::rules::{Bool, Builder, Context, Result, Role, Vars};
use crate::site::{OFF, SiteType};

/// How often a loop can go round. Java stops there too.
const MAX_ROUNDS: usize = 10_000;

/// A rule about which moves of another rule are allowed.
#[derive(Clone, Debug)]
pub(super) enum Need {
    /// Makes the moves of the first rule and then lets the player choose one of the second rule.
    /// Without a second rule, the player chooses one of the first. The condition has to hold
    /// afterwards.
    Do { first: Moves, next: Option<Moves>, test: Option<Bool> },
    /// The moves of the first rule that has any.
    First(Vec<Moves>),
    /// Makes moves again and again while the condition holds.
    While(Bool, Moves),
    /// Moves that do not lead back to the position that was stored.
    NotAsStored(Moves),
    /// The moves that capture the most pieces, or the most valuable ones.
    MostCaptures { by_value: Bool, rule: Moves },
    /// The moves that start the longest turns, or those that capture the most value.
    LongestTurn { by_value: Bool, rule: Moves },
    /// Java works out how far the moves go along a track and then allows them all.
    Farthest(Named, Moves),
    /// The moves of the rule for the first site of a track that has any.
    FirstOnTrack(Named, Moves),
}

/// A track of the board, by its name and by who uses it.
#[derive(Clone, Debug)]
pub(super) struct Named {
    /// Without a name, it is the first track.
    name: Option<Arc<str>>,
    owner: Option<Role>,
}

impl Named {
    fn find<'a>(&self, ctx: &Context<'a>) -> Option<&'a Track> {
        let owner = self.owner.map_or(OFF, |owner| owner.number(ctx));
        track_for(&ctx.game.equipment.board.tracks, self.name.as_deref(), owner)
    }
}

impl Need {
    /// Whether Java forgets what should follow from the rule.
    pub(super) fn drops_then(&self) -> bool {
        matches!(
            self,
            Self::NotAsStored(_)
                | Self::MostCaptures { .. }
                | Self::LongestTurn { .. }
                | Self::Farthest(..)
                | Self::FirstOnTrack(..)
        )
    }

    pub(super) fn generate(&self, ctx: &mut Context<'_>) -> Vec<Move> {
        match self {
            Self::Do { first, next, test } => {
                let mut moves = match next {
                    Some(next) => after(first, next, ctx),
                    None if test.is_some() => first.generate(ctx),
                    None => vec![],
                };
                if let Some(test) = test
                    && !test.succeeds_anyway(ctx)
                {
                    moves.retain_mut(|m| {
                        let (holds, made) = tested(test, m, ctx);
                        m.keep_level(&made);
                        holds
                    });
                }
                moves
            }
            Self::First(rules) => {
                let mut moves = rules.iter().map(|rule| rule.generate(ctx));
                moves.find(|moves| !moves.is_empty()).unwrap_or_default()
            }
            Self::While(test, rule) => ctx.ahead(|ahead| {
                let mut made = vec![];
                for _ in 0..MAX_ROUNDS {
                    if !test.eval(ahead) {
                        return made;
                    }
                    for m in rule.generate(ahead) {
                        ahead.make(&m, false);
                        made.push(m);
                    }
                }
                ahead.budget.fail("A loop in the rules never ends");
                made
            }),
            Self::NotAsStored(rule) => {
                let mut moves = rule.generate(ctx);
                let stored = ctx.play.state.memory.stored_key;
                moves.retain(|m| {
                    ctx.ahead(|ahead| {
                        ahead.make(m, true);
                        ahead.play.positional_key() != stored
                    })
                });
                moves
            }
            Self::MostCaptures { by_value, rule } => {
                let mut moves = rule.generate(ctx);
                let worth = if by_value.eval(ctx) { Worth::Top } else { Worth::One };
                let mut counts = vec![];
                for m in &mut moves {
                    let done = tried(m, ctx);
                    counts.push(captured(&done, worth, ctx));
                    m.keep_level(&done);
                }
                most(moves, counts)
            }
            Self::LongestTurn { by_value, rule } => {
                let moves = rule.generate(ctx);
                let by_value = by_value.eval(ctx);
                let game = ctx.game;
                let mut counts = vec![];
                let mut rests = vec![];
                for m in &moves {
                    let count =
                        if by_value { captured(&tried(m, ctx), Worth::Itself, ctx) } else { 1 };
                    let (done, rest) = ctx.ahead(|ahead| {
                        let done = game.advance(m, ahead);
                        (done, rest_of_turn(by_value, ahead))
                    });
                    counts.push(rest.whole(count));
                    rests.push((done, rest));
                }
                let made = rests.iter().map(|(done, _)| Move::clone(done)).collect();
                let vars = ctx.vars.without_what_is_known();
                ctx.vars.rests = Some(Rests { by_value, vars, rests }.into());
                most(made, counts)
            }
            Self::Farthest(track, rule) => {
                if track.find(ctx).is_none() {
                    return vec![];
                }
                // Java lists the moves, measures them, and then lists them again.
                rule.generate(ctx);
                rule.generate(ctx)
            }
            Self::FirstOnTrack(track, rule) => {
                track.find(ctx).map_or(vec![], |track| first_on_track(track, rule, ctx))
            }
        }
    }

    pub(super) fn is_do(&self) -> bool {
        matches!(self, Self::Do { .. })
    }

    /// Whether a `(do ...)` leads to a site. Java asks the second rule without making the moves of
    /// the first.
    pub(super) fn can_move_to(&self, target: i32, ctx: &mut Context<'_>) -> bool {
        match self {
            Self::Do { next: Some(next), .. } => next.can_move_to(target, ctx),
            Self::Do { first, next: None, test: Some(test) } if test.succeeds_anyway(ctx) => {
                first.can_move_to(target, ctx)
            }
            // Looking ahead takes long, so only the moves that go there are tried.
            Self::Do { first, next: None, test: Some(test) } => {
                first.any(Purpose::Reach(target), ctx, &mut |m, ctx| {
                    m.to == target && holds_after(test, m, ctx)
                })
            }
            _ => false,
        }
    }

    /// Whether some move passes a test, for rules that do not have to generate all of them.
    pub(super) fn any(
        &self,
        purpose: Purpose,
        ctx: &mut Context<'_>,
        test: &mut dyn FnMut(&Move, &mut Context<'_>) -> bool,
    ) -> bool {
        match self {
            Self::Do { first, next: None, test: Some(needed) } => {
                // Java lists the moves of the first rule, even to see if there is any.
                let purpose = purpose.only().map_or(Purpose::List, Purpose::Reach);
                first.any_after_next(purpose, ctx, &mut |m, ctx| {
                    let fine = purpose.only().is_none_or(|target| m.to == target)
                        && (needed.succeeds_anyway(ctx) || holds_after(needed, m, ctx));
                    fine && test(m, ctx)
                })
            }
            _ => self.generate(ctx).iter().any(|m| test(m, ctx)),
        }
    }

    /// Whether there is any move, for rules where looking at the inner rules is enough.
    pub(super) fn can_move(&self, ctx: &mut Context<'_>) -> Option<bool> {
        match self {
            Self::First(rules) => Some(rules.iter().any(|rule| rule.can_move(ctx))),
            Self::LongestTurn { rule, .. } => Some(rule.can_move(ctx)),
            _ => None,
        }
    }
}

/// The moves of a rule for the first site along a track that it has any for.
fn first_on_track(track: &Track, rule: &Moves, ctx: &mut Context<'_>) -> Vec<Move> {
    let before = ctx.vars.site;
    let mut moves = vec![];
    for stop in track.stops.iter().filter(|stop| stop.site >= 0) {
        ctx.vars.site = stop.site;
        moves = rule.generate(ctx);
        if !moves.is_empty() {
            break;
        }
    }
    ctx.vars.site = before;
    moves
}

/// The moves of a rule once those of another have been made. They start with what those did.
fn after(first: &Moves, next: &Moves, ctx: &mut Context<'_>) -> Vec<Move> {
    let first = first.generate(ctx);
    let (made, mut moves) = ctx.ahead(|ahead| {
        let made: Vec<_> = first.iter().map(|m| ahead.make(m, false)).collect();
        (made, next.generate(ahead))
    });
    for m in &mut moves {
        put_in(&mut m.actions, &made, m.copies, ctx.budget);
    }
    if moves.is_empty() && !ctx.game.dice.containers.is_empty() {
        let mut pass = Move::forced_pass(ctx.mover());
        for part in made {
            pass.actions.splice(0..0, part.actions.iter().cloned());
        }
        moves.push(pass);
    }
    moves
}

/// Puts the actions of each part into a move, as many times as the move has copies. Java puts a
/// part after as many actions as the part before it has, not after that part.
fn put_in(actions: &mut Vec<Action>, parts: &[Arc<Move>], copies: u8, budget: &Budget) {
    // The actions before the place where the next part goes, and the others from last to first, so
    // that nothing has to be moved out of the way.
    let mut before = vec![];
    let mut after: Vec<Action> = std::mem::take(actions).into_iter().rev().collect();
    let mut at = 0;
    for part in parts {
        if !budget.spend(1) {
            break;
        }
        while before.len() > at {
            after.extend(before.pop());
        }
        while before.len() < at {
            let Some(action) = after.pop() else { break };
            before.push(action);
        }
        for _ in 0..copies {
            before.extend_from_slice(&part.actions);
        }
        at = part.actions.len();
    }
    before.extend(after.into_iter().rev());
    *actions = before;
}

/// Whether a condition holds once a move has been made.
fn holds_after(test: &Bool, m: &Move, ctx: &mut Context<'_>) -> bool {
    tested(test, m, ctx).0
}

/// Whether a condition holds once a move has been made, and the move with what followed from it.
fn tested(test: &Bool, m: &Move, ctx: &mut Context<'_>) -> (bool, Arc<Move>) {
    ctx.ahead(|ahead| {
        let made = ahead.make(m, true);
        let turn = &mut ahead.play.state.turn;
        // A move that gives the mover another turn must not lead round in circles.
        if turn.mover == turn.next {
            turn.next = turn.prev;
        }
        (test.eval(ahead), made)
    })
}

/// What a captured piece counts for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Worth {
    /// Every piece counts the same.
    One,
    /// The value of the piece on top of the stack.
    Top,
    /// The value of the piece itself, or of the lowest one if the move does not say.
    Itself,
}

/// A move with everything that follows from it.
fn tried(m: &Move, ctx: &mut Context<'_>) -> Arc<Move> {
    let game = ctx.game;
    ctx.ahead(|ahead| game.carry_out(m, ahead))
}

/// What a move captured.
fn captured(done: &Move, worth: Worth, ctx: &Context<'_>) -> i32 {
    let board = ctx.play.state.container(0);
    let captured = done.actions.iter().filter_map(|action| match action.effect {
        Effect::Remove(at) => Some((Some(at.kind), at.site, at.level)),
        Effect::RemoveLater { kind, site } => Some((kind, site, 0)),
        _ => None,
    });
    let value = |(kind, site, level): (Option<SiteType>, i32, i32)| match worth {
        Worth::One => 1,
        Worth::Top => board.map_or(0, |board| board.value(kind, site)),
        Worth::Itself => {
            let level = usize::try_from(level).unwrap_or(0);
            board.map_or(0, |board| board.value_at(kind, site, level))
        }
    };
    captured.map(value).sum()
}

/// The most that the mover can still do in a turn.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Rest {
    /// Nothing, because the turn is over.
    Over,
    Most(i32),
}

impl Rest {
    /// What the turn comes to for someone who has done `count` before.
    fn after(self, count: i32) -> i32 {
        match self {
            Self::Over => count,
            Self::Most(rest) => count.saturating_add(rest),
        }
    }

    /// The same for the whole turn. One that goes on never counts for less than 0.
    fn whole(self, count: i32) -> i32 {
        if self == Self::Over { count } else { self.after(count).max(0) }
    }
}

/// What is left of a turn after each of some moves.
#[derive(Debug, PartialEq)]
pub(crate) struct Rests {
    /// Whether the value of the pieces that can be captured counts, and not the number of moves.
    by_value: bool,
    /// What enclosing rules were looking at. The rules that follow a move can ask for it.
    vars: Vars,
    rests: Vec<(Arc<Move>, Rest)>,
}

/// What the mover can still do in this turn.
fn rest_of_turn(by_value: bool, ctx: &mut Context<'_>) -> Rest {
    let turn = &ctx.play.state.turn;
    let is_over = ctx.play.standing.outcome.is_some() || ctx.budget.is_spent();
    if turn.prev != turn.mover || is_over {
        return Rest::Over;
    }
    let game = ctx.game;
    ctx.vars.rests = None;
    let moves = game.legal(ctx);
    // The rule that allows only the longest turns has just worked out how long they are.
    let vars = ctx.vars.without_what_is_known();
    let known = ctx
        .vars
        .rests
        .take()
        .filter(|known| (known.by_value, &known.vars) == (by_value, &vars) && !game.random);
    let counts = moves.iter().map(|m| {
        let count = if by_value { captured(&tried(m, ctx), Worth::Top, ctx) } else { 1 };
        let work_out = |ctx: &mut Context<'_>| {
            ctx.ahead(|ahead| {
                game.advance(m, ahead);
                rest_of_turn(by_value, ahead)
            })
        };
        let wanted = ctx.rehearse(work_out);
        let mut known = known.iter().flat_map(|known| &known.rests);
        let rest = known.find(|(done, _)| **done == *m).map(|&(_, rest)| rest);
        let rest = rest.unwrap_or_else(|| work_out(ctx));
        debug_assert!(ctx.is_as_rehearsed(wanted, &rest), "the turn is not as long as before");
        rest.after(count)
    });
    Rest::Most(counts.max().unwrap_or(i32::MIN))
}

/// The moves with the highest count, which is at least 0.
fn most(moves: Vec<Move>, counts: Vec<i32>) -> Vec<Move> {
    let highest = counts.iter().copied().max().unwrap_or(0).max(0);
    let counted = moves.into_iter().zip(counts);
    counted.filter(|&(_, count)| count == highest).map(|(m, _)| m).collect()
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Need> {
    let args = b.args(call);
    let by_value = || args.unprepared_or("withValue", Bool::Const(false));
    let track = || -> Result<Named> {
        Ok(Named { name: args.get("trackName")?, owner: args.get("owner")? })
    };
    Ok(match (call.name(), call.word()) {
        ("Do", _) => Need::Do {
            first: args.get("prior")?,
            next: args.get("next")?,
            test: args.get("ifAfterwards")?,
        },
        ("Priority", _) if args.has("list") => Need::First(args.get("list")?),
        ("Priority", _) => Need::First(vec![args.get("list1")?, args.get("list2")?]),
        ("While", _) => Need::While(args.get("condition")?, args.get("moves")?),
        ("AvoidStoredState", _) => Need::NotAsStored(args.get("moves")?),
        ("Max", "Captures") => {
            Need::MostCaptures { by_value: by_value()?, rule: args.get("moves")? }
        }
        ("Max", "Moves") => Need::LongestTurn { by_value: by_value()?, rule: args.get("moves")? },
        ("Max", "Distance") => Need::Farthest(track()?, args.get("moves")?),
        ("FirstMoveOnTrack", _) => Need::FirstOnTrack(track()?, args.get("moves")?),
        _ => return Err(b.unsupported(call)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::Place;

    #[test]
    fn parts_go_in_where_inserting_one_at_a_time_puts_them() {
        let part = |sites: std::ops::Range<i32>| {
            let remove = |site| Effect::Remove(Place::new(SiteType::Cell, site)).follows();
            Arc::new(Move { actions: sites.map(remove).collect(), ..Move::default() })
        };
        let parts =
            [part(0..2), part(10..13), part(20..20), part(30..31), part(40..44), part(50..51)];
        for copies in 1..4 {
            for length in 0..parts.len() {
                let mut wanted = part(100..103).actions.clone();
                let mut found = wanted.clone();
                let mut at = 0;
                for part in &parts[..length] {
                    for _ in 0..copies {
                        wanted.splice(at..at, part.actions.iter().cloned());
                    }
                    at = part.actions.len();
                }
                put_in(&mut found, &parts[..length], copies, &Budget::unlimited());
                assert_eq!(found, wanted, "{length} parts, {copies} copies");
            }
        }
    }
}
