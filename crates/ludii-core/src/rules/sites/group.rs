//! Groups of connected pieces.

use crate::language::Call;
use crate::region::Region;
use crate::rules::groups::{is_bridged, is_covered, piece_group};
use crate::rules::{Bool, Builder, Context, Directions, Numbers, Result, Sites};
use crate::{direction::Direction, site::SiteType};

/// The sites of groups of pieces.
#[derive(Clone, Debug)]
pub enum Groups {
    /// The groups at some sites.
    At {
        /// The kind of site.
        kind: SiteType,
        /// The sites whose groups are meant.
        starts: Numbers,
        /// How members are next to each other.
        directions: Directions,
        /// Which pieces belong. Without it, those with the component of the first site.
        test: Option<Bool>,
        /// Whether pieces that cannot be seen are left out.
        visible: Option<Bool>,
    },
}

impl Groups {
    /// Whether a site is in one of the groups. Groups without a test are all of one component.
    pub(super) fn contains(&self, site: i32, ctx: &mut Context<'_>) -> bool {
        let Self::At { kind, starts, test, .. } = self;
        if test.is_none() {
            let (what, starts) = (ctx.play.state.what(*kind, site), starts.eval(ctx));
            if starts.iter().all(|&start| ctx.play.state.what(*kind, start) != what) {
                return false;
            }
        }
        self.eval(ctx).contains(site)
    }

    pub(super) fn eval(&self, ctx: &mut Context<'_>) -> Region {
        let Self::At { kind, starts, directions, test, visible } = self;
        let kind = *kind;
        let mut all = Region::new();
        for start in starts.eval(ctx) {
            let visible = visible.as_ref().is_some_and(|visible| visible.eval(ctx));
            let group =
                piece_group(ctx, kind, directions, start, test.as_ref(), |ctx, site, to| {
                    !visible || !(is_covered(ctx, kind, to) || is_bridged(ctx, kind, site, to))
                });
            all.add_all(group.members());
        }
        all
    }
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Option<Groups>> {
    if (call.path(), call.word()) != ("functions.region.sites.Sites", "Group") {
        return Ok(None);
    }
    let args = b.args(call);
    let starts = match args.get::<Option<Sites>>("from")? {
        Some(sites) => Numbers::Sites(sites.into()),
        None => Numbers::List(vec![args.get("at")?]),
    };
    Ok(Some(Groups::At {
        kind: args.kind("type")?,
        starts,
        directions: args.or("directions", Directions::only(Direction::Adjacent))?,
        test: args.get("if")?,
        visible: args.get("isVisible")?,
    }))
}
