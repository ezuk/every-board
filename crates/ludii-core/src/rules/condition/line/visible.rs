//! Whether a line can be seen from above, on boards with layers.

use crate::direction::Direction;
use crate::rules::Context;
use crate::site::SiteType;

/// The sites one step above some sites, and those of them that hold a piece.
#[derive(Clone, Debug, Default)]
pub(super) struct Above {
    sites: Vec<i32>,
    held: Vec<i32>,
}

impl Above {
    /// Adds what is above a site.
    pub(super) fn add(&mut self, kind: SiteType, site: i32, ctx: &mut Context<'_>) {
        for above in ctx.board().step(kind, site, kind, Direction::Upward) {
            if !ctx.budget.spend(1) {
                return;
            }
            self.sites.push(above);
            if ctx.play.state.what(kind, above) != 0 {
                self.held.push(above);
            }
        }
    }

    /// Keeps only the sites with a piece.
    pub(super) fn forget_sites(&mut self) {
        self.sites.clear();
    }

    /// Whether pieces lie over the whole join between two places: they share sites above, and
    /// every shared one holds a piece.
    pub(super) fn covers_join(&self, other: &Self) -> bool {
        let shared = |ours: &[i32], theirs: &[i32]| {
            let mut both: Vec<i32> =
                ours.iter().copied().filter(|site| theirs.contains(site)).collect();
            both.sort_unstable();
            both.dedup();
            both.len()
        };
        let held = shared(&self.held, &other.held);
        held != 0 && held == shared(&self.sites, &other.sites)
    }
}

/// Whether a piece sits on a later site at the same spot, seen from above.
pub(super) fn is_covered(kind: SiteType, site: i32, ctx: &mut Context<'_>) -> bool {
    let board = ctx.board();
    let Some(spot) = board.element(kind, site).map(|element| (element.centre.x, element.centre.y))
    else {
        return false;
    };
    let later = (0..).zip(board.elements(kind)).skip(usize::try_from(site + 1).unwrap_or(0));
    for (other, element) in later {
        if !ctx.budget.spend(1) {
            break;
        }
        if (element.centre.x, element.centre.y) == spot && ctx.play.state.what(kind, other) != 0 {
            return true;
        }
    }
    false
}
