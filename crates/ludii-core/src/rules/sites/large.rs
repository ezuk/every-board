//! `(sites LargePiece ...)`.

use crate::language::Call;
use crate::region::Region;
use crate::rules::{Builder, Context, Int, Result};
use crate::site::SiteType;

/// The sites covered by the piece whose root is on a site of the board. A piece of one site covers
/// that site.
#[derive(Clone, Debug)]
pub struct Large {
    kind: SiteType,
    at: Int,
}

impl Large {
    pub(super) fn eval(&self, ctx: &mut Context<'_>) -> Region {
        let site = self.at.eval(ctx);
        covered(self.kind, site, ctx).into_iter().collect()
    }
}

fn covered(kind: SiteType, site: i32, ctx: &Context<'_>) -> Vec<i32> {
    let on_board = ctx.board().element(kind, site).is_some();
    let Some(board) = ctx.play.state.container(0).filter(|_| on_board) else { return vec![] };
    let what = board.what(kind, site);
    if what == 0 {
        return vec![];
    }
    let large = &ctx.play.state.layout().features().large;
    large.covers(what, site, board.state(kind, site)).unwrap_or_else(|| vec![site])
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Option<Large>> {
    if (call.path(), call.word()) != ("functions.region.sites.Sites", "LargePiece") {
        return Ok(None);
    }
    let args = b.args(call);
    Ok(Some(Large { kind: args.kind("type")?, at: args.get("at")? }))
}
