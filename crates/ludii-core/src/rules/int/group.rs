//! Numbers about groups of connected pieces, and about territory.

use super::Int;
use crate::board::Relation;
use crate::direction::Direction;
use crate::language::Call;
use crate::region::Region;
use crate::rules::groups::{Group, exists, is_bridged, is_covered, piece_group};
use crate::rules::{Bool, Builder, Context, Directions, Result, Sites, Who};
use crate::site::SiteType;

/// Something to count about groups of pieces.
#[derive(Clone, Debug)]
pub enum Groups {
    /// How many sites the group at a site has.
    Size(Box<AtSite>),
    /// How many empty sites are next to the group at a site.
    Liberties(Box<AtSite>),
    /// How many groups there are with at least so many sites.
    Count(Box<All>, Option<Int>),
    /// The size of the biggest group.
    Biggest(Box<All>),
    /// How many empty sites only some players surround.
    Territory {
        /// The kind of site.
        kind: SiteType,
        /// The players.
        who: Who,
        /// How sites are next to each other.
        directions: Directions,
    },
}

/// The group at one site.
#[derive(Clone, Debug)]
pub struct AtSite {
    kind: SiteType,
    at: Int,
    directions: Directions,
    test: Option<Bool>,
}

/// All groups on the board.
#[derive(Clone, Debug)]
pub struct All {
    kind: SiteType,
    directions: Directions,
    /// Which sites belong to groups. Without it, the occupied ones.
    test: Option<Bool>,
    /// Only groups that pass through one of these sites.
    through: Option<Sites>,
    /// Whether to leave out hidden pieces and bridged links in a pyramid.
    visible: Option<Bool>,
}

impl Groups {
    pub(super) fn eval(&self, ctx: &mut Context<'_>) -> i32 {
        match self {
            Self::Size(group) => {
                let start = group.at.eval(ctx);
                let test = group.test.as_ref();
                let found =
                    piece_group(ctx, group.kind, &group.directions, start, test, |_, _, _| true);
                found.sites.len() as i32
            }
            Self::Liberties(group) => group.liberties(ctx),
            Self::Count(all, min) => {
                let min = min.as_ref().map_or(0, |min| min.eval(ctx));
                let mut count = 0;
                all.visit(ctx, |size| count += i32::from(size >= min));
                count
            }
            Self::Biggest(all) => {
                let mut biggest = 0;
                all.visit(ctx, |size| biggest = biggest.max(size));
                biggest
            }
            Self::Territory { kind, who, directions } => territory(*kind, who, directions, ctx),
        }
    }
}

impl AtSite {
    fn liberties(&self, ctx: &mut Context<'_>) -> i32 {
        let before = (ctx.vars.from, ctx.vars.to);
        let (kind, start) = (self.kind, self.at.eval(ctx));
        ctx.vars.to = start;
        let mut group = Group::default();
        if exists(ctx, kind, start) && self.test.as_ref().is_none_or(|test| test.eval(ctx)) {
            let what = ctx.play.state.what(kind, start);
            ctx.vars.from = start;
            group.add(start);
            group.grow(ctx, kind, &self.directions, |ctx, _, to| {
                ctx.vars.to = to;
                ctx.play.state.what(kind, to) == what
                    && self.test.as_ref().is_none_or(|test| test.eval(ctx))
            });
        }
        (ctx.vars.from, ctx.vars.to) = before;

        let mut liberties = Region::new();
        group.border(ctx, kind, &self.directions, |ctx, to| {
            if ctx.play.state.what(kind, to) == 0 {
                liberties.insert(to);
            }
        });
        liberties.len() as i32
    }
}

impl All {
    /// Shows the size of every group.
    fn visit(&self, ctx: &mut Context<'_>, mut look: impl FnMut(i32)) {
        let before = ctx.vars.to;
        let kind = self.kind;
        let count = ctx.board().elements(kind).len() as i32;
        let pivots: Vec<i32> = match &self.through {
            Some(sites) => sites.eval(ctx).iter().filter(|&site| site < count).collect(),
            None => (0..count).collect(),
        };
        let belongs = |ctx: &mut Context<'_>, site: i32| {
            ctx.vars.to = site;
            match &self.test {
                Some(test) => test.eval(ctx),
                None => ctx.play.state.what(kind, site) != 0,
            }
        };
        let starts: Vec<i32> = if ctx.play.state.layout().features().flags.puzzle {
            // Java takes as many of the first sites as there are pivots.
            let first = 0..pivots.len() as i32;
            first.filter(|&site| ctx.play.state.what(kind, site) != 0).collect()
        } else {
            let mut starts = pivots;
            starts.retain(|&site| ctx.budget.spend(1) && belongs(ctx, site));
            starts
        };
        let mut checked = Region::new();
        for start in starts {
            if checked.contains(start) {
                continue;
            }
            ctx.vars.to = start;
            let visible = self.visible.as_ref().is_some_and(|visible| visible.eval(ctx));
            if visible && is_covered(ctx, kind, start) || !belongs(ctx, start) {
                continue;
            }
            let mut group = Group::of(start);
            group.grow(ctx, kind, &self.directions, |ctx, site, to| {
                belongs(ctx, to)
                    && !(visible && (is_bridged(ctx, kind, site, to) || is_covered(ctx, kind, to)))
            });
            look(group.sites.len() as i32);
            checked.add_all(group.members());
        }
        ctx.vars.to = before;
    }
}

/// The empty regions whose every neighbour belongs to one of some players.
fn territory(kind: SiteType, who: &Who, directions: &Directions, ctx: &mut Context<'_>) -> i32 {
    let (owners, _) = who.owners(ctx);
    let Some(board) = ctx.play.state.container(0) else { return 0 };
    let empty: Vec<i32> = board.empty_sites(kind).collect();
    let mut explored = Region::new();
    let mut size = 0;
    for start in empty {
        if explored.contains(start) || !exists(ctx, kind, start) {
            continue;
        }
        let mut region = Group::of(start);
        // Java forgets to put `to` back.
        region.grow(ctx, kind, directions, |ctx, _, to| {
            ctx.vars.to = to;
            ctx.play.state.container(0).is_some_and(|board| board.is_empty(kind, to))
        });
        explored.add_all(region.members());
        let mut owned = true;
        let mut look = |ctx: &mut Context<'_>, to: i32| {
            owned &= owners.contains(&ctx.play.state.who(kind, to));
        };
        match (kind, directions) {
            // Java takes every edge that touches, whichever directions were asked for.
            (SiteType::Edge, _) => {
                let board = ctx.board();
                let beside = region.sites.iter().flat_map(|&site| {
                    board.neighbours(kind, site, Relation::Adjacent).iter().copied()
                });
                beside.filter(|&to| !region.contains(to)).for_each(|to| look(ctx, to));
            }
            _ => region.border(ctx, kind, directions, look),
        }
        if owned {
            size += region.sites.len() as i32;
        }
    }
    size
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Option<Groups>> {
    let args = b.args(call);
    let at_site = |at: Int| {
        Ok::<_, crate::error::Error>(Box::new(AtSite {
            kind: args.kind("type")?,
            at,
            directions: args.or("directions", Directions::only(Direction::Adjacent))?,
            test: args.get("if")?,
        }))
    };
    let all = || {
        Ok::<_, crate::error::Error>(Box::new(All {
            kind: args.kind("type")?,
            directions: args.or("directions", Directions::only(Direction::Adjacent))?,
            test: args.get("if")?,
            through: None,
            visible: None,
        }))
    };
    Ok(Some(match (call.path(), call.word()) {
        ("functions.ints.size.Size", "Group") => Groups::Size(at_site(args.get("at")?)?),
        ("functions.ints.size.Size", "Territory") => {
            let direction = args.or("direction", Direction::Adjacent)?;
            Groups::Territory {
                kind: args.kind("type")?,
                who: args.one_of(&["role", "player"])?,
                directions: Directions::only(direction),
            }
        }
        ("functions.ints.count.Count", "Liberties") => {
            Groups::Liberties(at_site(args.or("at", Int::last_to())?)?)
        }
        ("functions.ints.count.Count", "Groups") => {
            args.pass_over(&["throughAny", "isVisible"]);
            Groups::Count(all()?, args.get("min")?)
        }
        ("functions.ints.count.Count", "SizeBiggestGroup")
        | ("functions.ints.count.sizeBiggestGroup.CountSizeBiggestGroup", _) => {
            args.pass_over(&["min"]);
            // Java reads the wrong pivot for this pair, which no game asks for.
            if args.has("throughAny") && args.has("isVisible") {
                return Err(b.unsupported(call));
            }
            let mut all = all()?;
            all.through = args.get("throughAny")?;
            all.visible = args.get("isVisible")?;
            Groups::Biggest(all)
        }
        _ => return Ok(None),
    }))
}
