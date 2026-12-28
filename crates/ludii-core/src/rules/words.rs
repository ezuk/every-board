//! The fixed sets of words that rules use.

use super::{Build, Builder, Result};
use crate::board::Relation;
use crate::direction::{Direction, Relative};
use crate::language::Arg;
use crate::site::SiteType;
use crate::state::Secret;

/// Defines a set of words that has the same names as a set in the language.
macro_rules! words {
    ($($(#[$doc:meta])* $name:ident, $wanted:literal { $($word:ident),* $(,)? })*) => {$(
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[expect(missing_docs, reason = "the words are the author's own")]
        pub enum $name { $($word),* }

        impl $name {
            /// Finds a word by its name in the language.
            pub fn from_name(name: &str) -> Option<Self> {
                match name {
                    $(stringify!($word) => Some(Self::$word),)*
                    _ => None,
                }
            }
        }

        impl Build for $name {
            fn build(arg: &Arg, b: &Builder<'_>) -> Result<Self> {
                let word = match arg {
                    Arg::Word(word) => Self::from_name(word.name),
                    _ => None,
                };
                word.ok_or_else(|| b.unexpected(arg, $wanted))
            }
        }
    )*};
}

words! {
    /// How players take their turns.
    Mode, "a way of taking turns" { Alternating, Simultaneous, Simulation }

    /// What the rules say about a player or about the game.
    ResultType, "a result" { Win, Loss, Draw, Tie, Abandon, Crash }

    /// When a removal takes place.
    When, "a moment" { StartOfTurn, EndOfTurn }

    /// Which earlier positions count as a repetition.
    Repetition, "a kind of repetition" {
        Situational, Positional, SituationalInTurn, PositionalInTurn,
    }

    /// Sites that depend on the pieces on them.
    DynamicRegion, "a kind of region" { Empty, NotEmpty, Own, NotOwn, Enemy, NotEnemy }

    /// Sites that depend only on the board.
    StaticRegion, "a kind of region" {
        AllDirections, AllSites, Columns, Corners, Diagonals, HintRegions, Layers, Regions, Rows,
        Sides, SidesNoCorners, SubGrids, Touching, Vertices,
    }

    /// Which end of a stack to count from.
    StackEnd, "an end of a stack" { FromBottom, FromTop }

    /// What to look for along a line of sight.
    Sight, "what to look for" { Empty, Farthest, Piece }

    /// One step of a walk: ahead, or turning to a side.
    WalkStep, "a step" { F, L, R }
}

impl Build for Secret {
    fn build(arg: &Arg, b: &Builder<'_>) -> Result<Self> {
        let Arg::Word(word) = arg else { return Err(b.unexpected(arg, "what to hide")) };
        Ok(match word.name {
            "What" => Self::What,
            "Who" => Self::Who,
            "State" => Self::State,
            "Count" => Self::Count,
            "Rotation" => Self::Rotation,
            "Value" => Self::Value,
            _ => return Err(b.unexpected(arg, "what to hide")),
        })
    }
}

impl Build for Direction {
    fn build(arg: &Arg, b: &Builder<'_>) -> Result<Self> {
        let word = match arg {
            Arg::Word(word) => Self::from_name(word.name),
            _ => None,
        };
        word.ok_or_else(|| b.unexpected(arg, "a direction"))
    }
}

impl Build for Relative {
    fn build(arg: &Arg, b: &Builder<'_>) -> Result<Self> {
        let word = match arg {
            Arg::Word(word) => Self::from_name(word.name),
            _ => None,
        };
        word.ok_or_else(|| b.unexpected(arg, "a direction as a piece sees it"))
    }
}

impl Build for Relation {
    fn build(arg: &Arg, b: &Builder<'_>) -> Result<Self> {
        let word = match arg {
            Arg::Word(word) => Direction::from_name(word.name).and_then(Self::of),
            _ => None,
        };
        word.ok_or_else(|| b.unexpected(arg, "a relation between sites"))
    }
}

impl Build for SiteType {
    fn build(arg: &Arg, b: &Builder<'_>) -> Result<Self> {
        let word = match arg {
            Arg::Word(word) => Self::from_name(word.name),
            _ => None,
        };
        word.ok_or_else(|| b.unexpected(arg, "Cell, Vertex or Edge"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::language::table;
    use crate::rules::Role;

    /// Every word of the language's set has to be known here.
    fn covers(class: &str, known: impl Fn(&str) -> bool) {
        let words = table().words_of(class);
        assert!(!words.is_empty(), "{class}");
        for word in words {
            assert!(known(word), "{class}: {word}");
        }
    }

    #[test]
    fn knows_every_word_of_each_set() {
        covers("game.types.board.RelationType", |w| {
            Direction::from_name(w).and_then(Relation::of).is_some()
        });
        covers("game.types.play.ModeType", |w| Mode::from_name(w).is_some());
        covers("game.types.play.ResultType", |w| ResultType::from_name(w).is_some());
        covers("game.types.play.WhenType", |w| When::from_name(w).is_some());
        covers("game.types.play.RepetitionType", |w| Repetition::from_name(w).is_some());
        covers("game.types.board.RegionTypeDynamic", |w| DynamicRegion::from_name(w).is_some());
        covers("game.types.board.RegionTypeStatic", |w| StaticRegion::from_name(w).is_some());
        covers("game.util.directions.StackDirection", |w| StackEnd::from_name(w).is_some());
        covers("game.functions.region.sites.LineOfSightType", |w| Sight::from_name(w).is_some());
        covers("game.types.board.StepType", |w| WalkStep::from_name(w).is_some());
        covers("game.types.board.SiteType", |w| SiteType::from_name(w).is_some());
        covers("game.types.play.RoleType", |w| Role::from_name(w).is_some());
        assert_eq!(Role::from_name("P10"), Some(Role::Number(10)));
        assert_eq!(Role::from_name("Team3").map(Role::owner), Some(3));
    }
}
