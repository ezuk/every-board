//! Moves of deduction puzzles.

use crate::language::Call;
use crate::play::{Effect, Move, Place};
use crate::rules::{Bool, Builder, Context, Result};

/// Gives an open variable a value that breaks none of the constraints, or rules one in or out.
#[derive(Clone, Debug)]
pub(crate) struct Satisfy {
    constraints: Vec<Bool>,
}

impl Satisfy {
    /// For every variable and value: the move that settles it, if the constraints allow that, and
    /// the move that toggles it.
    pub(super) fn generate(&self, ctx: &mut Context<'_>) -> Vec<Move> {
        let kind = ctx.game.default_site;
        let (lowest, highest) = ctx.play.state.layout().features().ranges.of(kind);
        let mut open = ctx.play.variables.to_vec();
        let mut given = vec![false; ctx.board().elements(kind).len()];
        ctx.game.start.given().for_each(|site| {
            if let Some(given) = usize::try_from(site).ok().and_then(|at| given.get_mut(at)) {
                *given = true;
            }
        });
        open.retain(|&site| !usize::try_from(site).is_ok_and(|at| given.get(at) == Some(&true)));
        let mut moves = vec![];
        // If all holds now, a new value can only break what the constraints say about its variable.
        let sound = ctx.ahead(|ahead| self.holds(ahead));
        for site in open {
            for value in lowest..=highest {
                if !ctx.budget.spend(1) {
                    return moves;
                }
                let at = Place::new(kind, site);
                let settle = Effect::Solve { at, value };
                let settle = solver(settle, site);
                // The constraints see the game after the whole turn.
                let fits = ctx.ahead(|ahead| {
                    ahead.game.advance(&settle, ahead);
                    if sound { self.still_holds(site, ahead) } else { self.holds(ahead) }
                });
                if fits {
                    moves.push(settle);
                }
                let board = ctx.play.state.container(0);
                let only = board.is_some_and(|board| {
                    board.is_resolved(kind, site) && board.allows(kind, site, value)
                });
                if !only {
                    moves.push(solver(Effect::Toggle { at, value }, site));
                }
            }
        }
        moves
    }

    /// Whether every constraint holds now. Stops at the first that does not.
    pub(crate) fn holds(&self, ctx: &mut Context<'_>) -> bool {
        self.constraints.iter().all(|constraint| constraint.eval(ctx))
    }

    /// Whether every constraint holds, if all did before one variable got its value.
    fn still_holds(&self, changed: i32, ctx: &mut Context<'_>) -> bool {
        self.constraints.iter().all(|constraint| match constraint {
            Bool::Puzzle(puzzle) => puzzle.still_holds(changed, ctx),
            _ => constraint.eval(ctx),
        })
    }

    /// The sites that the constraints are about, each once, in the order they are first named.
    pub(crate) fn variables(&self, ctx: &mut Context<'_>) -> Vec<i32> {
        let mut named = vec![];
        for constraint in &self.constraints {
            if let Bool::Puzzle(puzzle) = constraint.inner()
                && puzzle.variables(ctx, &mut named)
            {
                break;
            }
        }
        let sites = ctx.board().elements(ctx.game.default_site).len();
        let mut seen = vec![false; sites];
        named.retain(|&site| {
            let seen = usize::try_from(site).ok().and_then(|at| seen.get_mut(at));
            seen.is_some_and(|seen| !std::mem::replace(seen, true))
        });
        named
    }
}

/// A choice of the one player of a puzzle, about one variable.
fn solver(effect: Effect, site: i32) -> Move {
    Move { from: site, to: site, mover: 1, ..Move::new(effect.chosen()) }
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Satisfy> {
    let args = b.args(call);
    Ok(Satisfy { constraints: args.list("constraint", "constraints")? })
}
