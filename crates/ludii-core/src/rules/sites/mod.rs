//! Rules that give a set of sites.

mod board;
mod group;
mod large;
mod near;
mod played;
mod set;
pub(super) mod track;

use std::sync::Arc;

use board::Table;
use group::Groups;
use large::Large;
use near::Near;
use played::Played;
use set::Set;
use track::OnTrack;

use super::condition::{self, Pattern};
use super::kept::Kept;
use super::traces::leaves_traces;
use super::walk::Walk;
#[cfg(feature = "watch")]
use super::watch::{Watch, Watched};
use super::{Build, Builder, Context, Int, Numbers, Result};
use crate::language::{Arg, Call};
use crate::region::Region;
use crate::site::SiteType;

/// A rule that gives a set of sites. Sets have no order: rules go through them from low to high.
#[derive(Clone, Debug)]
pub enum Sites {
    /// Always the same sites.
    Const(Arc<Region>),
    /// Put together from other sets and from single sites.
    Set(Box<Set>),
    /// Looked up on the board or among the rest of the equipment.
    Table(Box<Table>),
    /// Found by looking at the game in progress.
    Played(Box<Played>),
    /// On a track.
    OnTrack(Box<OnTrack>),
    /// Groups of connected pieces.
    Groups(Box<Groups>),
    /// Around other sites or in line with them.
    Near(Box<Near>),
    /// Covered by a large piece.
    Large(Box<Large>),
    /// Making a shape that a walk describes.
    Pattern(Box<Pattern>),
    /// At the ends of walks.
    Walk(Box<Walk>),
    /// What they were when the game was compiled.
    Kept(Box<Kept<Sites, Region>>),
    /// Sites that are counted.
    #[cfg(feature = "watch")]
    Watched(Box<(Watch, Sites)>),
    /// Always worked out whole, because rules inside leave traces.
    Whole(Box<Sites>),
}

impl Sites {
    /// A single site, or none if the number is negative.
    pub(super) fn one(site: Int) -> Self {
        Self::listed(vec![site])
    }

    /// The sites that the last move went to.
    pub(super) fn last_to() -> Self {
        Self::Played(Played::LastTo.into())
    }

    /// Sites with any piece on top.
    pub(super) fn occupied(kind: SiteType) -> Self {
        Self::Played(Played::Occupied(played::Occupied::by_anyone(kind)).into())
    }

    /// Sites matching a walk of pieces.
    pub(super) fn pattern(pattern: Pattern) -> Self {
        Self::Pattern(pattern.into())
    }

    /// Sites given one by one. Negative numbers are left out.
    pub(super) fn listed(sites: Vec<Int>) -> Self {
        match sites.iter().map(Int::constant).collect::<Option<Vec<_>>>() {
            Some(sites) => Self::Const(Arc::new(sites.into_iter().collect())),
            None => Self::Set(Set::Listed(Numbers::List(sites)).into()),
        }
    }

    /// Works out the sites.
    pub fn eval(&self, ctx: &mut Context<'_>) -> Region {
        match self {
            Self::Const(region) => (**region).clone(),
            Self::Set(set) => set.eval(ctx),
            Self::Table(table) => table.eval(ctx),
            Self::Played(played) => played.eval(ctx),
            Self::OnTrack(track) => track.eval(ctx),
            Self::Groups(groups) => groups.eval(ctx),
            Self::Near(near) => near.eval(ctx),
            Self::Large(large) => large.eval(ctx),
            Self::Pattern(pattern) => pattern.sites(ctx),
            Self::Walk(walk) => walk.eval(ctx),
            Self::Kept(kept) => kept.eval(ctx, Self::eval),
            #[cfg(feature = "watch")]
            Self::Watched(watched) => {
                let sites = watched.1.eval(ctx);
                watched.0.note(!sites.is_empty());
                sites
            }
            Self::Whole(sites) => sites.eval(ctx),
        }
    }

    /// Whether a site is one of them. Java sees named regions in another way for this.
    pub fn contains(&self, site: i32, ctx: &mut Context<'_>) -> bool {
        match self {
            Self::Table(table) => table.contains(site, ctx),
            #[cfg(feature = "watch")]
            Self::Watched(watched) => {
                let found = watched.1.contains(site, ctx);
                if found {
                    watched.0.note(true);
                }
                found
            }
            _ => self.lists(site, ctx),
        }
    }

    /// Whether a site is in the list of them. Leaves out the other sites where nobody can tell.
    pub(super) fn lists(&self, site: i32, ctx: &mut Context<'_>) -> bool {
        let listed = ctx.rehearse(|ctx| self.eval(ctx).contains(site));
        let found = match self {
            Self::Const(region) => region.contains(site),
            Self::Played(played) => played.contains(site, ctx),
            Self::Set(set) if ctx.can_skip() => set.lists(site, ctx),
            Self::Near(near) if ctx.can_skip() => near.contains(site, ctx),
            Self::Groups(groups) if ctx.can_skip() => groups.contains(site, ctx),
            _ => self.eval(ctx).contains(site),
        };
        debug_assert!(ctx.is_as_rehearsed(listed, &found), "the list differs for site {site}");
        found
    }
}

impl Sites {
    /// The same sites, counted if someone wants to know. Sites that are always the same are not
    /// wrapped, because some rules look for them.
    #[cfg(feature = "watch")]
    fn watched(self, call: &Call, b: &Builder<'_>) -> Self {
        let watch = b.probes.watch(call.span, Watched::Sites);
        if let Self::Const(sites) = &self {
            watch.note(!sites.is_empty());
            return self;
        }
        Self::Watched(Box::new((watch, self)))
    }

    #[cfg(not(feature = "watch"))]
    fn watched(self, _: &Call, _: &Builder<'_>) -> Self {
        self
    }
}

impl Build for Sites {
    fn build(arg: &Arg, b: &Builder<'_>) -> Result<Self> {
        match arg {
            Arg::Call(call) => {
                let sites = match Kept::new(build(call, b)?, call, b) {
                    Ok(kept) => Self::Kept(kept.into()),
                    // Named regions have a way of their own to look for one site.
                    Err(sites @ Self::Table(_)) => sites,
                    Err(sites) if leaves_traces(call, b.traces) => Self::Whole(sites.into()),
                    Err(sites) => sites,
                };
                Ok(sites.watched(call, b))
            }
            arg => Err(b.unexpected(arg, "a set of sites")),
        }
    }
}

fn build(call: &Call, b: &Builder<'_>) -> Result<Sites> {
    if let Some(pattern) = condition::build_pattern_sites(call, b)? {
        return Ok(Sites::pattern(pattern));
    }
    if let Some(track) = track::build(call, b)? {
        return Ok(Sites::OnTrack(track.into()));
    }
    if let Some(groups) = group::build(call, b)? {
        return Ok(Sites::Groups(groups.into()));
    }
    if let Some(near) = near::build(call, b)? {
        return Ok(Sites::Near(near.into()));
    }
    if let Some(large) = large::build(call, b)? {
        return Ok(Sites::Large(large.into()));
    }
    if let Some(walk) = Walk::build(call, b)? {
        return Ok(Sites::Walk(walk.into()));
    }
    if let Some(set) = set::build(call, b)? {
        return Ok(Sites::Set(set.into()));
    }
    if let Some(sites) = board::build(call, b)? {
        return Ok(sites);
    }
    if let Some(played) = played::build(call, b)? {
        return Ok(Sites::Played(played.into()));
    }
    Err(b.unsupported(call))
}
