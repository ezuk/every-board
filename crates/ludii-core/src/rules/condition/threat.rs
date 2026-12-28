//! Whether a site can be reached, is close to something, or makes a shape.

mod pattern;

use crate::board::{Relation, Topology};
use crate::language::Call;
use crate::rules::{Builder, Context, Int, Moves, Result, Sites};
use crate::site::{OFF, SiteType};
use crate::state::Change;

pub(in crate::rules) use pattern::Pattern;
pub(in crate::rules) use pattern::build_sites;

/// Whether a site is under attack or close to something.
#[derive(Clone, Debug)]
pub enum Threat {
    /// Whether a player could move to a piece.
    Threatened(Box<Threatened>),
    /// Whether a component is on one of some sites.
    Within(Int, Where),
    /// Whether some site of a set has a relation to a site.
    Related(Relation, SiteType, Int, Where),
    /// Whether two edges cross each other.
    Crossing(Int, Int),
    /// Whether pieces are placed as listed.
    Target(Target),
    /// Whether everything under a vertex is filled.
    Flat(Int),
    /// Whether pieces make a shape that a walk describes.
    Pattern(Box<Pattern>),
}

/// One site, or a set of sites.
#[derive(Clone, Debug)]
pub enum Where {
    /// Nothing if the number is negative.
    Site(Int),
    /// All sites of the set.
    Sites(Sites),
}

impl Where {
    fn eval(&self, ctx: &mut Context<'_>) -> Vec<i32> {
        match self {
            Self::Site(site) => {
                let site = site.eval(ctx);
                if site < 0 { vec![] } else { vec![site] }
            }
            Self::Sites(sites) => sites.eval(ctx).iter().collect(),
        }
    }
}

/// Who could be moved to.
#[derive(Clone, Debug)]
pub struct Threatened {
    /// The component to imagine on the sites. Without it, the pieces there are looked at.
    what: Option<Int>,
    sites: Where,
    kind: SiteType,
    /// The moves to try instead of the opponents' own.
    moves: Option<Moves>,
}

impl Threatened {
    fn eval(&self, ctx: &mut Context<'_>) -> bool {
        // Java answers no to every threat asked about while it looks for one.
        if ctx.vars.testing_threats {
            return false;
        }
        match &self.what {
            Some(what) => self.would_be_taken(what, ctx),
            None => self.any_taken(ctx),
        }
    }

    /// Whether a component could be taken on one of the sites, if it stood there.
    fn would_be_taken(&self, what: &Int, ctx: &mut Context<'_>) -> bool {
        let what = what.eval(ctx);
        if what < 1 || ctx.game.equipment.component(what).is_none() {
            return false;
        }
        let owner = ctx.play.state.layout().owner(what);
        let next = ctx.play.state.turn.next as i32;
        self.sites
            .eval(ctx)
            .into_iter()
            .any(|site| site != OFF && self.reachable(site, what, owner, next, ctx))
    }

    /// Whether any piece on the sites could be taken.
    fn any_taken(&self, ctx: &mut Context<'_>) -> bool {
        let sites = self.sites.eval(ctx);
        let Some(&first) = sites.first() else { return false };
        // Java reads every site from the container of the first one.
        let container = ctx.play.state.layout().container_of(first);
        for site in sites {
            let held = ctx.play.state.container(container);
            let what = held.map_or(0, |held| held.what(self.kind, site));
            if what <= 0 || site == OFF {
                continue;
            }
            if !(1..=ctx.players()).contains(&(ctx.play.state.turn.next as i32)) {
                return false;
            }
            let owner = ctx.play.state.layout().owner(what);
            if self.reachable(site, what, owner, owner, ctx) {
                return true;
            }
        }
        false
    }

    /// Puts the piece on the site while looking ahead and lets each opponent of its owner try to
    /// move there.
    fn reachable(
        &self,
        site: i32,
        what: i32,
        owner: i32,
        next: i32,
        ctx: &mut Context<'_>,
    ) -> bool {
        let players = ctx.players();
        // Nobody is the opponent of a piece without a player. Java crashes here.
        if !(1..=players).contains(&owner) || !ctx.budget.spend(1) {
            return false;
        }
        ctx.ahead(|ahead| {
            ahead.play.state.turn.prev = owner as usize;
            // Java works the component out again, now that its owner was the last to move.
            let what = self.what.as_ref().map_or(what, |what| what.eval(ahead));
            ahead.vars.testing_threats = true;
            let state = &mut ahead.play.state;
            // Java writes to the other kind of site than the rules play on.
            let kind = if self.kind == SiteType::Cell { SiteType::Vertex } else { SiteType::Cell };
            let container = state.layout().container_of(site);
            let change = Change { who: owner, what, ..Change::KEEP };
            // The piece is often there already.
            let is_there = state
                .container(container)
                .is_none_or(|held| held.is_as_written(kind, site, change));
            if !is_there && let Some(held) = state.container_mut(container) {
                held.set_site(kind, site, change);
            }
            let game = ahead.game;
            (1..=players).filter(|&enemy| enemy != owner).any(|enemy| {
                let turn = &mut ahead.play.state.turn;
                (turn.mover, turn.next) = (enemy as usize, next as usize);
                let moves = self.moves.as_ref().unwrap_or_else(|| game.moves_of(enemy, ahead.play));
                moves.can_move_to(site, ahead)
            })
        })
    }
}

/// Whether an opponent of its owner could move to where a component stands.
pub(crate) fn is_attacked(what: i32, kind: SiteType, site: i32, ctx: &mut Context<'_>) -> bool {
    let sites = Where::Site(Int::Const(site));
    Threatened { what: Some(Int::Const(what)), sites, kind, moves: None }.eval(ctx)
}

/// Pieces expected on sites.
#[derive(Clone, Debug)]
pub struct Target {
    container: Int,
    /// The components, in order of the sites or from the bottom of a stack.
    pieces: Vec<i32>,
    /// The sites. Without them, the whole board is compared.
    sites: Option<Vec<i32>>,
}

impl Target {
    fn eval(&self, ctx: &mut Context<'_>) -> bool {
        let container = usize::try_from(self.container.eval(ctx)).unwrap_or(usize::MAX);
        let kind = ctx.game.default_site;
        let cells = ctx.board().cells.len();
        let count = ctx.board().elements(kind).len();
        let state = &ctx.play.state;
        let Some(held) = state.container(container) else { return false };
        if state.layout().is_stacking() {
            let matches = |site: i32| {
                let levels = self.pieces.iter().enumerate();
                held.stack_size(SiteType::Cell, site) == self.pieces.len()
                    && levels
                        .into_iter()
                        .all(|(level, &piece)| held.what_at(SiteType::Cell, site, level) == piece)
            };
            return match &self.sites {
                Some(sites) => sites.iter().any(|&site| matches(site)),
                None => {
                    // Java stops at the first cell whose stack has another height.
                    (0..cells as i32)
                        .take_while(|&site| {
                            held.stack_size(SiteType::Cell, site) == self.pieces.len()
                        })
                        .any(matches)
                }
            };
        }
        match &self.sites {
            Some(sites) => {
                sites.len() == self.pieces.len()
                    && sites
                        .iter()
                        .zip(&self.pieces)
                        .all(|(&site, &piece)| held.what(kind, site) == piece)
            }
            None => {
                cells == self.pieces.len()
                    && ctx.budget.spend(count as u32)
                    && (0..count)
                        .all(|site| self.pieces.get(site) == Some(&held.what(kind, site as i32)))
            }
        }
    }
}

/// Whether some site of a set has this relation to `site`.
fn related(
    board: &Topology,
    kind: SiteType,
    relation: Relation,
    site: i32,
    others: &[i32],
) -> bool {
    let Some(element) = board.element(kind, site) else { return false };
    match kind {
        SiteType::Cell => {
            others.iter().any(|&other| board.neighbours(kind, other, relation).contains(&site))
        }
        SiteType::Vertex => {
            let near = board.neighbours(kind, site, relation);
            others.iter().any(|other| near.contains(other))
        }
        SiteType::Edge => {
            let by_side =
                matches!(relation, Relation::Adjacent | Relation::All | Relation::Orthogonal);
            let mut at_ends = element.vertices.iter().filter_map(|&end| board.vertices.get(end));
            by_side
                && at_ends.any(|end| end.edges.iter().any(|&edge| others.contains(&(edge as i32))))
        }
    }
}

/// Whether every vertex under one is occupied, or it is on the ground.
fn flat(site: i32, ctx: &mut Context<'_>) -> bool {
    let board = ctx.board();
    let kind = SiteType::Vertex;
    let Some(element) = board.element(kind, site) else { return false };
    element.layer == 0
        || board
            .step(kind, site, kind, crate::direction::Direction::Downward)
            .all(|below| ctx.play.state.what(kind, below) != 0)
}

impl Threat {
    pub(super) fn eval(&self, ctx: &mut Context<'_>) -> bool {
        match self {
            Self::Threatened(threatened) => threatened.eval(ctx),
            Self::Within(what, sites) => {
                let what = what.eval(ctx);
                let sites = sites.eval(ctx);
                if what < 1 || ctx.game.equipment.component(what).is_none() {
                    return false;
                }
                let owner = ctx.play.state.layout().owner(what);
                let Ok(owner) = usize::try_from(owner) else { return false };
                let owned = ctx.play.state.owned.component_sites(owner, what);
                owned.iter().any(|site| sites.contains(site))
            }
            Self::Related(relation, kind, site, others) => {
                let others = others.eval(ctx);
                let site = site.eval(ctx);
                related(ctx.board(), *kind, *relation, site, &others)
            }
            Self::Crossing(first, second) => {
                let (first, second) = (first.eval(ctx), second.eval(ctx));
                let edge = ctx.board().element(SiteType::Edge, first);
                edge.is_some_and(|edge| edge.crosses.iter().any(|&other| other as i32 == second))
            }
            Self::Target(target) => target.eval(ctx),
            Self::Flat(site) => {
                let site = site.eval(ctx);
                flat(site, ctx)
            }
            Self::Pattern(pattern) => pattern.holds(ctx),
        }
    }

    /// Whether Java does not work the condition out now, and just calls it false.
    pub(super) fn fails_anyway(&self, ctx: &Context<'_>) -> bool {
        matches!(self, Self::Threatened(_)) && ctx.vars.testing_threats
    }
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Option<Threat>> {
    if call.path() != "functions.booleans.is.Is" {
        return Ok(None);
    }
    let args = b.args(call);
    Ok(Some(match call.word() {
        "Threatened" => Threat::Threatened(Box::new(threatened(call, b)?)),
        "Within" => {
            args.pass_over(&["type", "specificMoves"]);
            let sites = match args.get("in")? {
                Some(sites) => Where::Sites(sites),
                None => Where::Site(args.or("at", Int::last_to())?),
            };
            Threat::Within(args.get("what")?, sites)
        }
        "Related" => {
            let others = match args.get("region")? {
                Some(sites) => Where::Sites(sites),
                None => Where::Site(args.get("siteB")?),
            };
            let kind = args.kind("type")?;
            Threat::Related(args.get("relationType")?, kind, args.get("siteA")?, others)
        }
        "Crossing" => Threat::Crossing(args.get("edge1")?, args.get("edge2")?),
        "Target" => {
            let container = match args.get::<Option<std::sync::Arc<str>>>("containerName")? {
                Some(name) => {
                    let found = b.equipment.container_named(&name);
                    Int::Const(found.map_or(OFF, |(index, _)| index as i32))
                }
                None => args.or("containerIdFn", Int::Const(0))?,
            };
            let sites = match args.get::<Option<i32>>("specificSite")? {
                Some(site) => Some(vec![site]),
                None => args.get::<Option<Vec<i32>>>("specificSites")?,
            };
            let pieces = args.get("configuration")?;
            Threat::Target(Target { container, pieces, sites })
        }
        "Flat" => Threat::Flat(args.or("value", Int::to())?),
        "Pattern" => {
            // Java takes a region here and looks from the last site all the same.
            args.pass_over(&["froms"]);
            Threat::Pattern(Box::new(pattern::build(call, b)?))
        }
        _ => return Ok(None),
    }))
}

fn threatened(call: &Call, b: &Builder<'_>) -> Result<Threatened> {
    let args = b.args(call);
    let kind = args.kind("type")?;
    let what: Option<Int> = args.get("what")?;
    let sites = match (args.get("at")?, args.get("in")?, &what) {
        (Some(site), _, _) => Where::Site(site),
        (None, Some(sites), _) => Where::Sites(sites),
        // The kind of site is only that of the attack. Java looks for the piece on the usual one.
        (None, None, Some(what)) => Where::Site(Int::where_is(what.clone(), b.default_site)),
        (None, None, None) => Where::Sites(Sites::occupied(b.default_site)),
    };
    Ok(Threatened { what, sites, kind, moves: args.get("specificMoves")? })
}
