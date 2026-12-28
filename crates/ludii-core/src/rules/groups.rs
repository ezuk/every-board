//! Groups: sites that hang together, one step from one to the next.

use std::ops::ControlFlow;
use std::sync::Arc;

use super::{Bool, Context, Directions, Int, Role, View, Who};
use crate::board::Point;
use crate::direction::Direction;
use crate::region::Region;
use crate::site::SiteType;

/// Sites that hang together, in the order in which they were found.
#[derive(Default)]
pub(super) struct Group {
    pub(super) sites: Vec<i32>,
    members: Region,
}

impl Group {
    /// A group of one site.
    pub(super) fn of(site: i32) -> Self {
        let mut group = Self::default();
        group.add(site);
        group
    }

    /// Adds a site, unless it is there already or is no site.
    pub(super) fn add(&mut self, site: i32) {
        if site >= 0 && !self.members.contains(site) {
            self.members.insert(site);
            self.sites.push(site);
        }
    }

    pub(super) fn contains(&self, site: i32) -> bool {
        self.members.contains(site)
    }

    /// The members as a set.
    pub(super) fn members(&self) -> &Region {
        &self.members
    }

    /// Shows each step that leads from a member to a site outside the group, member by member.
    pub(super) fn border(
        &self,
        ctx: &mut Context<'_>,
        kind: SiteType,
        directions: &Directions,
        mut look: impl FnMut(&mut Context<'_>, i32),
    ) {
        let board = ctx.board();
        for &site in &self.sites {
            if !ctx.budget.spend(1) {
                return;
            }
            for &way in directions.eval(View::from(kind, site), ctx).iter() {
                for to in board.step(kind, site, kind, way) {
                    if !self.contains(to) {
                        look(ctx, to);
                    }
                }
            }
        }
    }

    /// Takes in every neighbour that joins, then theirs, and so on. `joins` is asked about a
    /// member and a neighbour of it that is not yet a member, and can end the search.
    pub(super) fn grow_until(
        &mut self,
        ctx: &mut Context<'_>,
        kind: SiteType,
        directions: &Directions,
        mut joins: impl FnMut(&mut Context<'_>, i32, i32) -> ControlFlow<(), bool>,
    ) -> ControlFlow<()> {
        let board = ctx.board();
        let mut next = 0;
        while let Some(&site) = self.sites.get(next) {
            next += 1;
            if !ctx.budget.spend(1) {
                break;
            }
            for &way in directions.eval(View::from(kind, site), ctx).iter() {
                for to in board.step(kind, site, kind, way) {
                    if !self.contains(to) && joins(ctx, site, to)? {
                        self.add(to);
                    }
                }
            }
        }
        ControlFlow::Continue(())
    }

    /// [`grow_until`](Self::grow_until) without an early end.
    pub(super) fn grow(
        &mut self,
        ctx: &mut Context<'_>,
        kind: SiteType,
        directions: &Directions,
        mut joins: impl FnMut(&mut Context<'_>, i32, i32) -> bool,
    ) {
        // Nothing breaks off the search.
        let _ = self.grow_until(ctx, kind, directions, |ctx, site, to| {
            ControlFlow::Continue(joins(ctx, site, to))
        });
    }
}

/// Whether there is a site of this kind with this number.
pub(super) fn exists(ctx: &Context<'_>, kind: SiteType, site: i32) -> bool {
    ctx.board().element(kind, site).is_some()
}

/// Whether a condition holds when `to` is a site. `to` stays set.
pub(super) fn holds_at(test: &Bool, site: i32, ctx: &mut Context<'_>) -> bool {
    ctx.vars.to = site;
    test.eval(ctx)
}

/// The group of the piece at a site: its neighbours with the same component, or those that pass a
/// test, which then also decides about the site itself. `seen` can leave neighbours out.
pub(super) fn piece_group(
    ctx: &mut Context<'_>,
    kind: SiteType,
    directions: &Directions,
    start: i32,
    test: Option<&Bool>,
    seen: impl Fn(&Context<'_>, i32, i32) -> bool,
) -> Group {
    let before = (ctx.vars.from, ctx.vars.to);
    let mut group = Group::default();
    ctx.vars.to = start;
    if exists(ctx, kind, start) && test.is_none_or(|test| test.eval(ctx)) {
        let what = ctx.play.state.what(kind, start);
        ctx.vars.from = start;
        group.add(start);
        group.grow(ctx, kind, directions, |ctx, site, to| {
            seen(ctx, site, to)
                && match test {
                    Some(test) => holds_at(test, to, ctx),
                    None => ctx.play.state.what(kind, to) == what,
                }
        });
    }
    (ctx.vars.from, ctx.vars.to) = before;
    group
}

/// Goes through the groups of the mover's pieces, or with a test, of all pieces that pass it.
/// While `look` sees a group, `region` holds its sites. Stops when `look` says so, and then Java
/// forgets to put `from`, `to` and `region` back.
pub(super) fn each_group(
    ctx: &mut Context<'_>,
    kind: SiteType,
    directions: &Directions,
    of: Option<&Bool>,
    mut look: impl FnMut(&mut Context<'_>) -> bool,
) -> bool {
    let before = (ctx.vars.from, ctx.vars.to, ctx.vars.region.clone());
    let mover = ctx.mover();
    let owners = match of {
        Some(_) => (0..=ctx.players() + 1).collect(),
        None => vec![mover],
    };
    let joins = |ctx: &mut Context<'_>, site: i32| match of {
        Some(test) => test.eval(ctx),
        None => ctx.play.state.who(kind, site) == mover,
    };
    let mut checked = Region::new();
    for start in owned_sites(ctx, kind, owners) {
        if checked.contains(start) {
            continue;
        }
        (ctx.vars.from, ctx.vars.to) = (start, start);
        if !joins(ctx, start) {
            continue;
        }
        ctx.vars.from = start;
        let mut group = Group::of(start);
        group.grow(ctx, kind, directions, |ctx, _, to| {
            ctx.vars.to = to;
            joins(ctx, to)
        });
        ctx.vars.region = Some(Arc::new(group.members().clone()));
        if !look(ctx) {
            return false;
        }
        checked.add_all(group.members());
    }
    (ctx.vars.from, ctx.vars.to, ctx.vars.region) = before;
    true
}

/// Where the pieces of some players are, player by player. Java keeps every number that could be a
/// site of this kind, wherever the piece really is.
fn owned_sites(ctx: &Context<'_>, kind: SiteType, players: Vec<i32>) -> Vec<i32> {
    let owned = &ctx.play.state.owned;
    let count = ctx.board().elements(kind).len() as i32;
    let sites = players.into_iter().filter_map(|player| usize::try_from(player).ok());
    let mut sites: Vec<i32> = sites.flat_map(|player| owned.sites(player)).collect();
    sites.retain(|&site| site < count);
    sites
}

/// Whether a piece is hidden by one that lies on top of its site.
pub(super) fn is_covered(ctx: &Context<'_>, kind: SiteType, site: i32) -> bool {
    let elements = ctx.board().elements(kind);
    let in_hand = ctx.play.state.layout().container_of(site) > 0;
    let (Ok(index), false) = (usize::try_from(site), in_hand) else { return false };
    let Some(Point { x, y, .. }) = elements.get(index).map(|element| element.centre) else {
        return false;
    };
    let mut above = elements.iter().enumerate().skip(index + 1);
    ctx.budget.spend(1)
        && above.any(|(higher, element)| {
            (element.centre.x, element.centre.y) == (x, y)
                && ctx.play.state.what(kind, higher as i32) != 0
        })
}

/// Whether the link between two sites of a pyramid passes under one that joins two pieces higher
/// up: both rest under the same two or more pieces.
pub(super) fn is_bridged(ctx: &Context<'_>, kind: SiteType, site: i32, to: i32) -> bool {
    let board = ctx.board();
    let above = |from: i32, asked: SiteType| {
        let up = board.step(SiteType::Vertex, from, SiteType::Vertex, Direction::Upward);
        up.filter(move |&higher| ctx.play.state.what(asked, higher) != 0)
    };
    let here: Region = above(site, SiteType::Vertex).collect();
    let mut shared: Region = above(to, kind).collect();
    shared.keep_all(&here);
    shared.len() >= 2
}

/// `(sizes Group ...)`: how many sites each group of some pieces has.
#[derive(Clone, Debug)]
pub struct GroupSizes {
    pub(super) kind: SiteType,
    pub(super) directions: Directions,
    /// Whose pieces. Without this and without a test, the pieces of all players together.
    pub(super) of: Option<Who>,
    pub(super) test: Option<Bool>,
    pub(super) min: Option<Int>,
    pub(super) visible: Option<Bool>,
}

impl GroupSizes {
    pub(super) fn eval(&self, ctx: &mut Context<'_>) -> Vec<i32> {
        let before = (ctx.vars.from, ctx.vars.to);
        let kind = self.kind;
        let players = ctx.players();
        let (owner, together) = match (&self.of, &self.test) {
            (Some(of), _) => (of.number(ctx), matches!(of, Who::Role(Role::All | Role::Shared))),
            (None, test) => (players + 1, test.is_none()),
        };
        let min = self.min.as_ref().map_or(0, |min| min.eval(ctx));
        let owners = if together { (1..=players).collect() } else { vec![owner] };
        let mut checked = Region::new();
        let mut sizes = vec![];
        for start in owned_sites(ctx, kind, owners) {
            if checked.contains(start) {
                continue;
            }
            let visible = self.visible.as_ref().is_some_and(|visible| visible.eval(ctx));
            let covered = visible && is_covered(ctx, kind, start);
            ctx.vars.from = start;
            let own = match &self.test {
                Some(test) => !covered && test.eval(ctx),
                None => !covered && ctx.play.state.who(kind, start) == owner,
            };
            if !own && (covered || !together || ctx.play.state.what(kind, start) == 0) {
                continue;
            }
            let mut group = Group::of(start);
            group.grow(ctx, kind, &self.directions, |ctx, site, to| {
                if visible && (is_covered(ctx, kind, to) || is_bridged(ctx, kind, site, to)) {
                    return false;
                }
                ctx.vars.to = to;
                let own = match &self.test {
                    Some(test) => test.eval(ctx),
                    None => ctx.play.state.who(kind, to) == owner,
                };
                own || together && ctx.play.state.what(kind, to) != 0
            });
            if group.sites.len() as i32 >= min {
                sizes.push(group.sites.len() as i32);
            }
            checked.add_all(group.members());
        }
        (ctx.vars.from, ctx.vars.to) = before;
        sizes
    }
}
