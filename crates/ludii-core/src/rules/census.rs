//! Pieces with a certain owner, name and place.

use crate::region::Region;
use std::sync::Arc;

use super::{Bool, Builder, Context, Result, Role, Sites, Who};
use crate::language::Call;
use crate::site::SiteType;

/// Which pieces to look for.
#[derive(Clone, Debug)]
pub struct Census {
    kind: Option<SiteType>,
    owner: Who,
    /// Components with the right name, unless any will do.
    pieces: Option<Vec<i32>>,
    within: Option<Sites>,
    test: Option<Bool>,
}

impl Census {
    /// How many there are. A stack with pieces of several of the owners is counted once for each of
    /// those owners, as Java does.
    pub(super) fn count(&self, ctx: &mut Context<'_>) -> i32 {
        let mut total = 0;
        self.visit(ctx, |count| {
            total += count;
            false
        });
        total
    }

    /// Whether there are none.
    pub(super) fn is_empty(&self, ctx: &mut Context<'_>) -> bool {
        !self.visit(ctx, |_| true)
    }

    /// Reports how many pieces there are in each place, until `enough` says to stop.
    fn visit(&self, ctx: &mut Context<'_>, mut enough: impl FnMut(i32) -> bool) -> bool {
        let before = (ctx.vars.site, ctx.vars.level);
        let (owners, _) = self.owner.owners(ctx);
        let within = self.within.as_ref().map(|sites| sites.eval(ctx));
        let stacking = ctx.play.state.layout().is_stacking();
        let mut stopped = false;
        'search: for site in self.places(&owners, within.as_ref(), ctx) {
            let kind = self.kind.unwrap_or_else(|| ctx.kind_of(site));
            let holder =
                if self.kind.is_some() { 0 } else { ctx.play.state.container_index(kind, site) };
            let height = ctx.play.state.container(holder).map_or(0, |c| c.stack_size(kind, site));
            for level in 0..if stacking { height } else { 1 } {
                let Some(held) = ctx.play.state.container(holder) else { continue };
                let (who, what, count) = if stacking {
                    (held.who_at(kind, site, level), held.what_at(kind, site, level), 1)
                } else {
                    (held.who(kind, site), held.what(kind, site), held.count(kind, site))
                };
                let named = self.pieces.as_ref().is_none_or(|pieces| pieces.contains(&what));
                if !named || !owners.contains(&who) {
                    continue;
                }
                ctx.vars.site = site;
                if stacking {
                    ctx.vars.level = level as i32;
                }
                if self.test.as_ref().is_none_or(|test| test.eval(ctx)) && enough(count) {
                    stopped = true;
                    break 'search;
                }
            }
        }
        (ctx.vars.site, ctx.vars.level) = before;
        stopped
    }

    /// The sites of `within` where the owners have pieces, once for each owner.
    fn places(&self, owners: &[i32], within: Option<&Region>, ctx: &Context<'_>) -> Vec<i32> {
        let owned = &ctx.play.state.owned;
        let mut places = vec![];
        for player in owners.iter().filter_map(|&player| usize::try_from(player).ok()) {
            let first = places.len();
            for &piece in owned.components(player) {
                for at in owned.locations(player, piece as i32) {
                    let wanted = self.kind.is_none_or(|kind| kind == at.kind);
                    let inside = within.is_none_or(|within| within.contains(at.site));
                    if wanted && inside && !places[first..].contains(&at.site) {
                        places.push(at.site);
                    }
                }
            }
        }
        places
    }
}

/// Builds the arguments that `(count Pieces ...)` and `(no Pieces ...)` share.
pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Census> {
    let args = b.args(call);
    let name: Option<Arc<str>> = args.get("name")?;
    let test = if call.has_parameter("if") { args.unprepared("if")? } else { None };
    Ok(Census {
        kind: args.get("type")?,
        owner: args.any(&["role", "of"])?.unwrap_or(Who::Role(Role::All)),
        pieces: name.map(|name| b.equipment.components_where(|piece| piece.name.contains(&*name))),
        within: args.get("in")?,
        test,
    })
}
