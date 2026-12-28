//! Finding a piece on the board.

use std::sync::Arc;

use super::Int;
use super::board::Named;
use crate::language::Call;
use crate::rules::{Bool, Builder, Context, Result};
use crate::site::{OFF, SiteType};

/// `(where ...)`: the first site, or the first level of a stack, with a certain piece.
#[derive(Clone, Debug)]
pub struct Where {
    piece: Piece,
    state: Option<Int>,
    kind: SiteType,
    /// Looks at the levels of this site only, from the top if the condition holds.
    stack: Option<(Int, Bool)>,
}

#[derive(Clone, Debug)]
enum Piece {
    /// The first component with this in its name that this player owns. If that is the one that
    /// stands for an empty site, Java finds no site.
    Named(Named, Int),
    Component(Int),
}

impl Where {
    pub(super) fn component(what: Int, kind: SiteType) -> Self {
        Self { piece: Piece::Component(what), state: None, kind, stack: None }
    }

    pub(super) fn eval(&self, ctx: &mut Context<'_>) -> i32 {
        let sites = ctx.play.state.layout().features().containers.first().map_or(0, |c| c.sites);
        let sites = 0..sites as i32;
        let stack = match &self.stack {
            Some((site, from_top)) => {
                let site = site.eval(ctx);
                if !sites.contains(&site) {
                    return OFF;
                }
                Some((site, from_top.eval(ctx)))
            }
            None => None,
        };
        let (what, owner) = match &self.piece {
            Piece::Named(name, owner) => {
                let owner = owner.eval(ctx);
                (name.owned_by(owner), Some(owner))
            }
            Piece::Component(what) => (what.eval(ctx), None),
        };
        if what <= 0 {
            return OFF;
        }
        let local = self.state.as_ref().map_or(OFF, |state| state.eval(ctx));
        let state = &ctx.play.state;
        let Some(board) = state.container(0) else { return OFF };
        let here = |site: i32, level: usize| {
            board.what_at(self.kind, site, level) == what
                && (local == OFF || board.state_at(self.kind, site, level) == local)
        };
        if let Some((site, from_top)) = stack {
            let mut levels = 0..board.stack_size(self.kind, site);
            let found = if from_top {
                levels.rfind(|&level| here(site, level))
            } else {
                levels.find(|&level| here(site, level))
            };
            return found.map_or(OFF, |level| level as i32);
        }
        let found = |site: &i32| {
            if state.layout().is_stacking() {
                (0..board.stack_size(self.kind, *site)).any(|level| here(*site, level))
            } else {
                board.what(self.kind, *site) == what
                    && (local == OFF || board.state(self.kind, *site) == local)
            }
        };
        let site = match owner.map(usize::try_from) {
            Some(Ok(owner)) => {
                let owned = state.owned.component_sites(owner, what);
                owned.into_iter().filter(|site| sites.contains(site)).find(found)
            }
            Some(Err(_)) => None,
            // Flat sites with nothing else asked of them can be read straight through.
            None if local == OFF && !state.layout().is_stacking() => {
                board.first_with(self.kind, what, sites.end)
            }
            None => sites.clone().find(found),
        };
        site.unwrap_or(OFF)
    }
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Option<Int>> {
    if call.path() != "functions.ints.board.where.Where" {
        return Ok(None);
    }
    let args = b.args(call);
    let piece = if call.has_parameter("namePiece") {
        let name: Arc<str> = args.get("namePiece")?;
        let owner = args.one_of(&["indexPlayer", "role"])?;
        Piece::Named(Named::or_nothing(&name, b), owner)
    } else {
        Piece::Component(args.get("what")?)
    };
    let stack = if call.has_parameter("at") {
        Some((args.get("at")?, args.or("fromTop", Bool::Const(true))?))
    } else {
        None
    };
    let state = if call.has_parameter("state") { args.get("state")? } else { None };
    let kind = args.kind_to_read("type")?;
    if matches!(piece, Piece::Named(..)) && !b.prepared {
        // Java looks names up while it prepares the rule, so it finds nothing.
        return Ok(Some(Int::Const(OFF)));
    }
    Ok(Some(Int::Where(Where { piece, state, kind, stack }.into())))
}
