//! Shapes that a walk describes: `(is Pattern ...)` and `(sites Pattern ...)`.

use crate::language::Call;
use crate::region::Region;
use crate::rules::walk::Walker;
use crate::rules::{Builder, Context, Int, Result, WalkStep};
use crate::site::SiteType;

/// A walk from a site, and the pieces that it should find on the way.
#[derive(Clone, Debug)]
pub struct Pattern {
    kind: SiteType,
    from: Int,
    walk: Vec<WalkStep>,
    /// The components in the order they are met, over and over. Without them, the one at the start.
    whats: Vec<Int>,
}

/// What a walk starts with.
struct Start {
    from: i32,
    whats: Vec<i32>,
}

impl Pattern {
    /// Whether the walk succeeds in some direction.
    pub(super) fn holds(&self, ctx: &mut Context<'_>) -> bool {
        let Some(start) = self.start(ctx) else { return false };
        // Without pieces listed, an empty site makes no shape.
        if self.whats.is_empty() && start.whats.first() == Some(&0) {
            return false;
        }
        self.walkers(&start, ctx).any(|walker| self.follow(&start, walker, ctx).is_some())
    }

    /// The sites of every direction in which the walk succeeds.
    pub(in crate::rules) fn sites(&self, ctx: &mut Context<'_>) -> Region {
        let Some(start) = self.start(ctx) else { return Region::default() };
        let walkers = self.walkers(&start, ctx);
        walkers.filter_map(|walker| self.follow(&start, walker, ctx)).flatten().collect()
    }

    fn start(&self, ctx: &mut Context<'_>) -> Option<Start> {
        let from = self.from.eval(ctx);
        // Hands have no directions to walk in.
        if from < 0
            || ctx.play.state.layout().container_of(from) != 0
            || ctx.board().element(self.kind, from).is_none()
        {
            return None;
        }
        let whats = if self.whats.is_empty() {
            vec![ctx.play.state.what(self.kind, from)]
        } else {
            self.whats.iter().map(|what| what.eval(ctx)).collect()
        };
        Some(Start { from, whats })
    }

    fn walkers<'a>(
        &self,
        start: &Start,
        ctx: &Context<'a>,
    ) -> impl Iterator<Item = Walker<'a>> + use<'a> {
        Walker::every_way(ctx.board(), self.kind, start.from)
    }

    /// The sites that the walker passes, if every one has the expected piece.
    fn follow(
        &self,
        start: &Start,
        mut walker: Walker<'_>,
        ctx: &mut Context<'_>,
    ) -> Option<Vec<i32>> {
        let mut expected = start.whats.iter().cycle();
        let fits = |site: i32, what: Option<&i32>, ctx: &Context<'_>| {
            what == Some(&ctx.play.state.what(self.kind, site))
        };
        if !fits(start.from, expected.next(), ctx) {
            return None;
        }
        let mut sites = vec![start.from];
        for &step in &self.walk {
            if !ctx.budget.spend(1) {
                return None;
            }
            walker.take(step)?;
            if step == WalkStep::F {
                if !fits(walker.at, expected.next(), ctx) {
                    return None;
                }
                sites.push(walker.at);
            }
        }
        Some(sites)
    }
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Pattern> {
    let args = b.args(call);
    let whats = match args.get("what")? {
        Some(what) => vec![what],
        None => args.get("whats")?,
    };
    Ok(Pattern {
        kind: args.kind("type")?,
        from: args.or("from", Int::last_to())?,
        walk: args.get("walk")?,
        whats,
    })
}

/// Builds `(sites Pattern ...)`.
pub(in crate::rules) fn build_sites(call: &Call, b: &Builder<'_>) -> Result<Option<Pattern>> {
    let is_pattern = call.path() == "functions.region.sites.Sites" && call.word() == "Pattern";
    is_pattern.then(|| build(call, b)).transpose()
}
