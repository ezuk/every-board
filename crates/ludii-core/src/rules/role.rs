//! Words for players, and whom they stand for.

use std::fmt;

use super::{Build, Builder, Context, Int, Result};
use crate::language::Arg;
use crate::site::OFF;

/// Who a rule is about.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Role {
    /// Nobody.
    #[default]
    Neutral,
    /// The player with this number.
    Number(i32),
    /// The team with this number.
    Team(i32),
    /// The mover's team.
    TeamMover,
    /// Every player, each with their own.
    Each,
    /// All players together.
    Shared,
    /// All players.
    All,
    /// Whoever moves now.
    Mover,
    /// Whoever moves next.
    Next,
    /// Whoever moved last.
    Prev,
    /// Everyone except the mover.
    NonMover,
    /// The mover's opponents.
    Enemy,
    /// The mover and the mover's allies.
    Friend,
    /// The mover's allies.
    Ally,
    /// The player that an enclosing rule goes through.
    Player,
}

impl Role {
    /// Finds a role by its name in the language.
    pub fn from_name(name: &str) -> Option<Self> {
        let number = |prefix| name.strip_prefix(prefix)?.parse().ok();
        Some(match name {
            "Neutral" => Self::Neutral,
            "TeamMover" => Self::TeamMover,
            "Each" => Self::Each,
            "Shared" => Self::Shared,
            "All" => Self::All,
            "Mover" => Self::Mover,
            "Next" => Self::Next,
            "Prev" => Self::Prev,
            "NonMover" => Self::NonMover,
            "Enemy" => Self::Enemy,
            "Friend" => Self::Friend,
            "Ally" => Self::Ally,
            "Player" => Self::Player,
            _ => number("P").map(Self::Number).or_else(|| number("Team").map(Self::Team))?,
        })
    }

    /// The player who owns things with this role, or 0 when that is not fixed.
    pub fn owner(self) -> i32 {
        match self {
            Self::Number(player) | Self::Team(player) => player,
            _ => 0,
        }
    }
}

/// The name in the language.
impl fmt::Display for Role {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Number(player) => write!(f, "P{player}"),
            Self::Team(team) => write!(f, "Team{team}"),
            other => write!(f, "{other:?}"),
        }
    }
}

impl Build for Role {
    fn build(arg: &Arg, b: &Builder<'_>) -> Result<Self> {
        let role = match arg {
            Arg::Word(word) => Self::from_name(word.name),
            _ => None,
        };
        role.ok_or_else(|| b.unexpected(arg, "a player such as Mover or P1"))
    }
}

impl Role {
    /// The number of the player or team with this role. One more than the number of players stands
    /// for all of them, and [`OFF`] for a role that several can have.
    pub fn number(self, ctx: &Context<'_>) -> i32 {
        let turn = &ctx.play.state.turn;
        match self {
            Self::Neutral => 0,
            Self::Number(player) | Self::Team(player) => player,
            Self::TeamMover => {
                ctx.play.state.players.team(turn.mover).map_or(OFF, |team| team as i32)
            }
            Self::Each | Self::Shared | Self::All => ctx.players() + 1,
            Self::Mover => turn.mover as i32,
            Self::Next => turn.next as i32,
            Self::Prev => turn.prev as i32,
            Self::Player => ctx.vars.player,
            Self::NonMover | Self::Enemy | Self::Friend | Self::Ally => OFF,
        }
    }

    /// Whether the role is that of a team.
    pub fn is_team(self) -> bool {
        matches!(self, Self::Team(_) | Self::TeamMover)
    }

    /// Whether the role can stand for several players.
    pub fn is_many(self) -> bool {
        matches!(
            self,
            Self::Team(_)
                | Self::TeamMover
                | Self::Ally
                | Self::Enemy
                | Self::NonMover
                | Self::All
                | Self::Friend
        )
    }

    /// The players with this role, in order.
    pub fn players(self, ctx: &Context<'_>) -> Vec<i32> {
        match self {
            // Java mistakes the tenth player for nobody.
            Self::Number(10) => vec![0],
            Self::Number(player) => vec![player],
            Self::Player | Self::Mover | Self::Next | Self::Prev => vec![self.number(ctx)],
            Self::Neutral | Self::Shared | Self::Each => vec![],
            _ => self.several(ctx).unwrap_or_default(),
        }
    }

    /// The owners that pieces with this role can have, in order. Unlike [`players`](Self::players),
    /// this includes 0 for nobody and one more than the number of players for everyone.
    pub fn owners(self, ctx: &Context<'_>) -> Vec<i32> {
        match self {
            Self::All => (0..=ctx.players() + 1).collect(),
            Self::NonMover => (0..=ctx.players()).filter(|&p| p != ctx.mover()).collect(),
            _ => self.several(ctx).unwrap_or_else(|| vec![self.number(ctx)]),
        }
    }

    /// The players with a role that can stand for several.
    fn several(self, ctx: &Context<'_>) -> Option<Vec<i32>> {
        let mover = ctx.mover();
        let team_of = |player: i32| ctx.play.state.players.team(player as usize);
        let teams = team_of(mover).is_some();
        let friend = |&player: &i32| team_of(player) == team_of(mover);
        let players = 1..=ctx.players();
        Some(match self {
            Self::All => players.collect(),
            Self::NonMover => players.filter(|&player| player != mover).collect(),
            Self::Enemy if teams => players.filter(|p| *p != mover && !friend(p)).collect(),
            Self::Enemy => players.filter(|&player| player != mover).collect(),
            Self::Ally if teams => players.filter(|p| *p != mover && friend(p)).collect(),
            Self::Ally => vec![],
            Self::Friend | Self::TeamMover if teams => players.filter(friend).collect(),
            Self::Friend | Self::TeamMover => vec![mover],
            Self::Team(team) if teams => {
                players.filter(|&player| team_of(player) == usize::try_from(team).ok()).collect()
            }
            Self::Team(team) => vec![team],
            _ => return None,
        })
    }
}

/// One player, or every player with a role.
#[derive(Clone, Debug)]
pub enum Who {
    /// The player with this number.
    Number(Int),
    /// Players with this role.
    Role(Role),
}

impl Who {
    /// The number of the player, as [`Role::number`] gives it.
    pub fn number(&self, ctx: &mut Context<'_>) -> i32 {
        match self {
            Self::Number(player) => player.eval(ctx),
            Self::Role(role) => role.number(ctx),
        }
    }

    /// The players, in order.
    pub fn players(&self, ctx: &mut Context<'_>) -> Vec<i32> {
        match self {
            Self::Number(player) => vec![player.eval(ctx)],
            Self::Role(role) => role.players(ctx),
        }
    }

    /// The owners that their pieces can have, and the number of the player.
    pub fn owners(&self, ctx: &mut Context<'_>) -> (Vec<i32>, i32) {
        let player = self.number(ctx);
        match self {
            Self::Number(_) => (vec![player], player),
            Self::Role(role) => (role.owners(ctx), player),
        }
    }
}

impl Build for Who {
    fn build(arg: &Arg, b: &Builder<'_>) -> Result<Self> {
        match arg {
            Arg::Word(_) => Role::build(arg, b).map(Self::Role),
            arg => Int::build(arg, b).map(Self::Number),
        }
    }
}
