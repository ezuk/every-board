//! The rules that change or remove legal moves after they have been generated.

use std::collections::HashMap;
use std::sync::Arc;

use super::Game;
use crate::direction::Direction;
use crate::play::{Effect, Move, Notes, Place, Shift};
use crate::rules::{Context, Moves, Then};
use crate::site::{OFF, SiteType};

/// The kind of site on which pieces are stacked in pyramids.
const PYRAMID: SiteType = SiteType::Vertex;

/// How often forced moves can lead to other ones, beyond once for each site. Each of them fills a
/// site as a rule. Java never stops when a game goes on.
const MORE_ROUNDS: usize = 100;

impl Game {
    /// Applies `(pin ...)`, `(noStackOn ...)`, `(automove)` and `(gravity ...)`, in Java's order.
    /// Returns what is noted about each move that has been tried.
    pub(super) fn apply_meta(&self, moves: &mut Vec<Move>, ctx: &mut Context<'_>) -> Vec<Notes> {
        if self.meta.pin {
            moves.retain(|m| !takes_a_support(m, ctx));
        }
        if self.meta.no_stack_on {
            moves.retain(|m| !stacks_on_itself(m, ctx));
        }
        if !self.meta.automove && !self.meta.gravity {
            return vec![];
        }
        let mut apply = |m: &mut Move| {
            let mut notes = Notes::default();
            // What Java adds to a move that it lists twice counts for both.
            for _ in 0..m.copies {
                if self.meta.automove {
                    self.add_forced_moves(m, &mut notes, ctx);
                }
                if self.meta.gravity {
                    self.add_drops(m, ctx);
                }
            }
            notes
        };
        moves.iter_mut().map(&mut apply).collect()
    }

    /// Adds to a move the moves that are then the only ones to their site, until there are none.
    fn add_forced_moves(&self, m: &mut Move, notes: &mut Notes, ctx: &mut Context<'_>) {
        let mover = ctx.mover();
        let sites = ctx.play.state.board_sites(self.default_site);
        for _ in 0..sites + MORE_ROUNDS {
            let (made, forced) = ctx.try_out(m, notes, |ahead, made| {
                let next = self.moves_of(mover, ahead.play).generate(ahead);
                let mut at_site: HashMap<i32, usize> = HashMap::new();
                next.iter().for_each(|next| *at_site.entry(next.to).or_default() += 1);
                let alone = next.into_iter().filter(|next| at_site[&next.to] == 1);
                (made, alone.collect::<Vec<_>>())
            });
            m.keep_level(&made);
            if forced.is_empty() || !ctx.budget.spend(1) {
                return;
            }
            m.then.push(follow(forced));
        }
        ctx.budget.fail("Forced moves lead to more forced moves without end");
    }

    /// Adds to a move the falls of the pieces that it leaves without support.
    fn add_drops(&self, m: &mut Move, ctx: &mut Context<'_>) {
        let drops = ctx.ahead(|ahead| {
            self.advance(m, ahead);
            let mut drops = vec![];
            while ahead.budget.spend(1) {
                let Some((from, to)) = falling(ahead) else { break };
                let at = |site| Place { kind: PYRAMID, site, level: 0 };
                let shift = Effect::Shift(Shift::new(at(from), at(to)));
                ahead.play.change(&shift, &self.dice);
                drops.push(shift.follows());
            }
            drops
        });
        let drops = Move { actions: drops, from: OFF, to: OFF, ..Move::default() };
        m.then.push(follow(vec![drops]));
    }
}

/// Moves that are all made after another.
fn follow(moves: Vec<Move>) -> Arc<Then> {
    Arc::new(Then { moves: Moves::made(moves), after_everyone: false })
}

/// The first piece with nothing under it, and the first empty site under it.
fn falling(ctx: &Context<'_>) -> Option<(i32, i32)> {
    let board = ctx.board();
    let state = &ctx.play.state;
    let empty = |site: i32| state.what(PYRAMID, site) == 0;
    (0..board.vertices.len() as i32).filter(|&site| !empty(site)).find_map(|site| {
        let mut below = board.step(PYRAMID, site, PYRAMID, Direction::Downward);
        below.find(|&to| empty(to)).map(|to| (site, to))
    })
}

/// Whether a site of the board, and not of a hand, has a piece on the vertex with this number.
fn holds_a_piece(container_of: i32, piece_on: i32, ctx: &Context<'_>) -> bool {
    let state = &ctx.play.state;
    let container = state.layout().container_of(container_of);
    let held = state.container(container);
    container == 0 && held.is_some_and(|held| held.what(PYRAMID, piece_on) != 0)
}

/// The changes of a move that take a piece away, with the site it leaves.
fn left_sites(m: &Move) -> impl Iterator<Item = i32> {
    m.actions.iter().filter_map(|action| match &action.effect {
        Effect::Remove(at) => Some(at.site),
        Effect::RemoveLater { site, .. } => Some(*site),
        Effect::Shift(shift) => Some(shift.from.site),
        Effect::Moves(inner) => match &inner.decision()?.effect {
            Effect::Remove(at) => Some(at.site),
            Effect::RemoveLater { site, .. } => Some(*site),
            Effect::Shift(shift) => Some(shift.from.site),
            _ => None,
        },
        _ => None,
    })
}

/// Whether a move takes away a piece that two or more pieces rest on.
fn takes_a_support(m: &Move, ctx: &Context<'_>) -> bool {
    let board = ctx.board();
    left_sites(m).any(|site| {
        let above = board.step(PYRAMID, site, PYRAMID, Direction::Upward);
        holds_a_piece(site, site, ctx)
            && above.filter(|&up| ctx.play.state.what(PYRAMID, up) != 0).count() > 1
    })
}

/// Whether a move takes a piece to a site above the one that it leaves.
fn stacks_on_itself(m: &Move, ctx: &Context<'_>) -> bool {
    let board = ctx.board();
    let shifts = m.actions.iter().filter_map(|action| match &action.effect {
        Effect::Shift(shift) => Some(shift),
        Effect::Moves(inner) => match &inner.decision()?.effect {
            Effect::Shift(shift) => Some(shift),
            _ => None,
        },
        _ => None,
    });
    shifts.into_iter().any(|shift| {
        let (from, to) = (shift.from.site, shift.to.site);
        holds_a_piece(to, from, ctx)
            && board.distinct_radials(PYRAMID, from, Direction::Upward).any(|radial| {
                let above = |sites: &[i32]| sites.iter().skip(1).any(|&site| site == to);
                above(radial.sites())
                    || radial.opposite().is_some_and(|opposite| above(opposite.sites()))
            })
    })
}
