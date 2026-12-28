//! The phases of a game.

use std::sync::Arc;

use super::{Args, Bool, Build, Builder, Context, End, Int, Mode, Moves, Result, Role};
use crate::game::{ModeOf, PlayRule};
use crate::language::Arg;

/// A part of a game with its own rules. Each player is in one phase at a time.
#[derive(Clone, Debug)]
pub struct Phase {
    /// The author's name for it.
    pub name: Arc<str>,
    /// Who starts in it.
    pub owner: Role,
    /// How players take turns, if this differs from the rest of the game.
    pub mode: Option<Mode>,
    /// The moves allowed in it. Those that all phases share come after its own.
    pub moves: Moves,
    /// How the game can end in it.
    pub end: Option<End>,
    /// The ways out of it. The first that applies counts.
    pub next: Vec<NextPhase>,
}

/// A way out of a phase.
#[derive(Clone, Debug)]
pub struct NextPhase {
    /// Whom it applies to. Everyone, if left out.
    who: Option<Int>,
    test: Bool,
    /// The name of the phase it leads to, or the one after this if left out.
    to: Option<Arc<str>>,
}

impl Phase {
    /// The phases of a game. A game without any has one for all of it.
    pub(crate) fn all(rules: Args<'_>) -> Result<Vec<Self>> {
        let phases = rules.each("phases")?;
        if !phases.is_empty() {
            return phases.into_iter().map(|phase| Self::one(phase, rules)).collect();
        }
        Ok(vec![Self {
            name: "Default Phase".into(),
            owner: Role::Shared,
            mode: None,
            moves: rules.get::<PlayRule>("play")?.0,
            end: None,
            next: vec![],
        }])
    }

    /// Builds a phase in the order in which Java numbers votes and proposals: its moves, the ways
    /// out of it and its end.
    fn one(args: Args<'_>, rules: Args<'_>) -> Result<Self> {
        let own = args.get::<PlayRule>("play")?.0;
        let moves = match rules.get::<Option<PlayRule>>("play")? {
            Some(shared) => own.or(shared.0),
            None => own,
        };
        let one = args.get::<Option<NextPhase>>("nextPhase")?;
        let next = one.map_or_else(|| args.get("nextPhases"), |next| Ok(vec![next]))?;
        Ok(Self {
            name: args.get("name")?,
            owner: args.or("role", Role::Shared)?,
            mode: args.get::<Option<ModeOf>>("mode")?.map(|mode| mode.0),
            moves,
            end: args.get("end")?,
            next,
        })
    }
}

impl NextPhase {
    /// The number of the player to whom this applies, or one more than there are for everyone.
    fn who(&self, ctx: &mut Context<'_>) -> i32 {
        let everyone = ctx.players() + 1;
        self.who.as_ref().map_or(everyone, |who| who.eval(ctx))
    }

    /// The phase that `player` goes to now, if any.
    pub fn eval(&self, player: i32, ctx: &mut Context<'_>) -> Option<usize> {
        let who = self.who(ctx);
        (who == player || who == ctx.players() + 1).then(|| self.target(ctx))?
    }

    /// The phase that this leads to if its condition holds, whoever it is about.
    pub(super) fn target(&self, ctx: &mut Context<'_>) -> Option<usize> {
        if !self.test.eval(ctx) {
            return None;
        }
        let phases = &ctx.game.phases;
        if let Some(name) = &self.to {
            let found = phases.iter().position(|phase| phase.name == *name);
            if found.is_none() {
                ctx.budget.fail("The rules of this game name a phase that does not exist");
            }
            return found;
        }
        // Java works out again whom it applies to. For everyone it starts from the mover's phase,
        // even as that changes.
        let who = self.who(ctx);
        let from = if who == ctx.players() + 1 { ctx.mover() } else { who };
        let from = usize::try_from(from).map_or(0, |from| ctx.play.state.players.phase(from));
        Some((from + 1) % phases.len())
    }
}

impl Build for NextPhase {
    fn build(arg: &Arg, b: &Builder<'_>) -> Result<Self> {
        let Arg::Call(call) = arg else { return Err(b.unexpected(arg, "the next phase")) };
        let args = b.args(call);
        let who = match args.get::<Option<Role>>("role")? {
            Some(role) => Some(Int::Role(role)),
            None => args.get("indexPlayer")?,
        };
        let test = args.or("cond", Bool::Const(true))?;
        Ok(Self { who, test, to: args.get("phaseName")? })
    }
}
