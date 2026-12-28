//! Numbers that belong to the game as a whole, or to a player.

use std::sync::Arc;

use super::{Int, Var};
use crate::language::{Arg, Call};
use crate::rules::{Bool, Build, Builder, Context, NextPhase, Range, Result, Role};
use crate::site::OFF;

/// A number about how the game is going.
#[derive(Clone, Debug)]
pub enum Progress {
    Counter,
    Pot,
    Moves,
    MovesThisTurn,
    Turns,
    Players,
    Active,
    MoveLimit,
    TurnLimit,
    /// The only value waiting to be used, or 0 if there are none or several.
    Pending,
    /// The player who moved in the turn before this one.
    MoverLastTurn,
    /// Where the first move of this turn began.
    TurnFrom,
    /// A value set by name, or the one without a name.
    Var(Option<Arc<str>>),
    Score(Int),
    Amount(Int),
    /// The score in the match that this game is a round of.
    MatchScore(Int),
    /// How many rounds of the match are over.
    Rounds,
    PlayerValue(Int),
    Random(Range),
    /// The phase that a way out of one leads to now.
    NextPhase(NextPhase),
    /// Where the last move went. With a condition that holds, where everything it led to ended.
    Last(End, Option<Bool>),
}

/// One end of a move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    From,
    To,
    LevelTo,
}

impl Progress {
    /// One end of the last move.
    pub(super) fn last(end: End) -> Self {
        Self::Last(end, None)
    }

    pub(super) fn eval(&self, ctx: &mut Context<'_>) -> i32 {
        let (play, turn) = (&ctx.play, &ctx.play.state.turn);
        match self {
            Self::Counter => turn.counter,
            Self::Pot => play.state.pot,
            Self::Moves => play.move_number() as i32,
            Self::MovesThisTurn => turn.same_player_turns as i32,
            Self::Turns => turn.number as i32,
            Self::Players => ctx.players(),
            Self::Active => play.standing.active_count(),
            Self::MoveLimit => ctx.game.move_limit,
            Self::TurnLimit => ctx.game.turn_limit,
            Self::Pending => match play.state.pending.values() {
                &[value] => value,
                _ => 0,
            },
            Self::MoverLastTurn => {
                let mover = ctx.mover();
                play.moves.iter().rev().map(|m| m.mover).find(|&m| m != mover).unwrap_or(OFF)
            }
            Self::TurnFrom => {
                let mover = ctx.mover();
                let this_turn = play.moves.iter().rev().take_while(|m| m.mover == mover);
                this_turn.last().map_or(OFF, |m| m.from)
            }
            Self::Var(None) => play.state.temp(),
            Self::Var(Some(name)) => play.state.memory.named_value(name),
            Self::Score(player) => {
                let player = usize::try_from(player.eval(ctx)).ok();
                let score = player.and_then(|player| ctx.play.standing.scores.get(player));
                score.copied().unwrap_or(0)
            }
            Self::Amount(player) => match player.eval(ctx) {
                player if player > 0 && player <= ctx.players() => {
                    ctx.play.state.players.amount(player as usize)
                }
                _ => OFF,
            },
            Self::MatchScore(player) => {
                let player = usize::try_from(player.eval(ctx)).ok();
                let tally = ctx.play.tally.as_ref();
                let score = tally.zip(player).and_then(|(tally, player)| tally.scores.get(player));
                score.copied().unwrap_or(OFF)
            }
            Self::Rounds => play.tally.as_ref().map_or(0, |tally| tally.rounds as i32),
            Self::PlayerValue(player) => {
                let player = usize::try_from(player.eval(ctx));
                player.map_or(OFF, |player| ctx.play.state.players.value(player))
            }
            Self::Random(range) => {
                let (min, max) = range.eval(ctx);
                // Java uses up a random number even when there is only one choice.
                match u32::try_from(i64::from(max) - i64::from(min) + 1) {
                    Ok(choices) if choices > 0 => min + ctx.chance.below(choices) as i32,
                    _ => OFF,
                }
            }
            Self::NextPhase(next) => next.target(ctx).map_or(OFF, |phase| phase as i32),
            Self::Last(end, after) => {
                let after = after.as_ref().is_some_and(|after| after.eval(ctx));
                ctx.play.moves.last().map_or(OFF, |m| match (end, after) {
                    (End::From, false) => m.from,
                    (End::To, false) => m.to,
                    (End::From, true) => m.final_from(),
                    (End::To, true) => m.final_to(),
                    (End::LevelTo, _) => m.chosen_levels().1,
                })
            }
        }
    }
}

/// What a word of `(count ...)` means, if it is about how the game is going.
fn counted(word: &str) -> Option<Progress> {
    Some(match word {
        "Trials" => Progress::Rounds,
        "Moves" => Progress::Moves,
        "MovesThisTurn" => Progress::MovesThisTurn,
        "Turns" => Progress::Turns,
        "Players" => Progress::Players,
        "Active" => Progress::Active,
        _ => return None,
    })
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Option<Int>> {
    let args = b.args(call);
    let progress = match (call.path(), call.word()) {
        ("functions.ints.state.Counter", _) => Progress::Counter,
        ("functions.ints.state.Pot", _) => Progress::Pot,
        ("functions.ints.state.Prev", _) => match call.arg("type") {
            Arg::Word(word) if word.name == "MoverLastTurn" => Progress::MoverLastTurn,
            _ => return Ok(Some(Int::Role(Role::Prev))),
        },
        ("functions.ints.iterator.From", _) => match call.arg("at") {
            Arg::Word(word) if word.name == "StartOfTurn" => Progress::TurnFrom,
            _ => return Ok(Some(Int::Var(Var::From))),
        },
        ("functions.ints.state.Var", _) => Progress::Var(args.get("key")?),
        ("functions.ints.state.Score", _) => Progress::Score(args.one_of(&["player", "role"])?),
        ("functions.ints.state.Amount", _) => Progress::Amount(args.one_of(&["role", "player"])?),
        ("functions.ints.match.MatchScore", _) => Progress::MatchScore(args.get("role")?),
        ("functions.ints.count.Count", word) => {
            let Some(counted) = counted(word) else { return Ok(None) };
            // Java takes no notice of a kind of site here.
            args.pass_over(&["type"]);
            counted
        }
        ("functions.ints.value.Value", "MoveLimit") => Progress::MoveLimit,
        ("functions.ints.value.Value", "TurnLimit") => Progress::TurnLimit,
        ("functions.ints.value.Value", "Pending") => Progress::Pending,
        ("functions.ints.value.Value", "Random") => Progress::Random(args.get("range")?),
        ("functions.ints.value.Value", "Player") => {
            Progress::PlayerValue(args.one_of(&["indexPlayer", "role"])?)
        }
        ("rules.phase.NextPhase", _) => {
            Progress::NextPhase(NextPhase::build(&Arg::Call(call.clone()), b)?)
        }
        ("functions.ints.last.Last", word) => {
            let end = match word {
                "From" => End::From,
                "To" => End::To,
                "LevelTo" => End::LevelTo,
                _ => return Ok(None),
            };
            Progress::Last(end, args.get("afterConsequence")?)
        }
        _ => return Ok(None),
    };
    Ok(Some(Int::Progress(progress.into())))
}
