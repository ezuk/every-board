//! Sets of sites that depend on the game in progress.

use std::ops::Range;
use std::sync::Arc;

use super::Sites;
use crate::equipment::{Container, ContainerKind};
use crate::game::Flags;
use crate::language::{Arg, Call};
use crate::play::Move;
use crate::region::Region;
use crate::rules::{Builder, Context, Int, Moves, Result, Role, Who};
use crate::site::{OFF, SiteType};
use crate::state::{self, Location, Secret, State};

/// How often rules can look for winning moves, one inside the other.
const DEEPEST: u32 = 10;

/// A set of sites that depends on the game in progress.
#[derive(Clone, Debug)]
pub enum Played {
    /// Sites without a piece, on the board or in another container.
    Empty(SiteType, Option<Int>),
    /// Sites with a player's pieces.
    Occupied(Occupied),
    /// The sites that an enclosing rule works with.
    Context,
    /// Sites that the last move marked for the next one.
    Pending,
    /// Captured pieces that stay on the board until the turn ends.
    ToClear,
    /// Every site that the last move went to.
    LastTo,
    /// The sites that the last move passed over.
    LastBetween,
    /// Where the moves of a rule go to or come from.
    Moves(End, Moves),
    /// What the moves of a rule pass over.
    Passed(Moves),
    /// Where a player would win at once with a move of the rule. Nowhere if no player is named.
    Winning(Option<Who>, Moves),
    /// Sites with this local state. Java looks at as many as the board has of its usual kind.
    State(SiteType, Int),
    /// Some sites picked by chance, out of the empty cells if nothing else is said.
    Random(Option<Sites>, Int),
    /// Sites where something is hidden from some players.
    Hidden(Secret, SiteType, Who),
}

/// One end of a move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    From,
    To,
}

/// Sites with certain pieces.
#[derive(Clone, Debug)]
pub struct Occupied {
    /// Without a kind, all sites count and stacks are read from cells.
    kind: Option<SiteType>,
    owner: Who,
    container: Option<Holder>,
    pieces: Pieces,
    /// Looks only at the top of each stack.
    top: bool,
}

/// The container that the sites have to be in.
#[derive(Clone, Debug)]
enum Holder {
    Numbered(Int),
    /// The hand of a role, out of the hands as (owner, container).
    HandOf(Role, Vec<(i32, i32)>),
}

impl Holder {
    fn eval(&self, ctx: &mut Context<'_>) -> i32 {
        match self {
            Self::Numbered(number) => number.eval(ctx),
            Self::HandOf(role, hands) => {
                let owner = role.number(ctx);
                let hand = hands.iter().find(|hand| hand.0 == owner);
                hand.map_or_else(
                    || {
                        ctx.budget.fail("A rule asks for the hand of a player who has none");
                        0
                    },
                    |hand| hand.1,
                )
            }
        }
    }
}

/// Which pieces count.
#[derive(Clone, Debug)]
enum Pieces {
    All,
    /// Any of these components.
    Some(Vec<i32>),
    One(Int),
}

impl Occupied {
    /// Sites with any piece on top.
    pub(super) fn by_anyone(kind: SiteType) -> Self {
        let owner = Who::Role(Role::All);
        Self { kind: Some(kind), owner, container: None, pieces: Pieces::All, top: true }
    }

    fn eval(&self, ctx: &mut Context<'_>) -> Region {
        let wanted = self.wanted(ctx);
        self.sites(&wanted, ctx)
    }

    /// The sites with the pieces that are wanted.
    fn sites(&self, wanted: &Wanted, ctx: &Context<'_>) -> Region {
        let state = &ctx.play.state;
        let mut sites: Region = wanted.places(state).map(|at| at.site).collect();
        if let Some(holder) = wanted.holder {
            let inside = sites_in(holder, ctx);
            sites = sites.iter().filter(|site| inside.contains(site)).collect();
        }
        // In games with large pieces, Java adds the other cells they cover when the container is the
        // board, and then keeps covered pieces of stacks too.
        let kind = wanted.only.unwrap_or(SiteType::Cell);
        if wanted.covers(ctx)
            && let Some(board) = state.container(0)
        {
            let large = &state.layout().features().large;
            let covered =
                |site| large.covers(board.what(kind, site), site, board.state(kind, site));
            let more: Vec<i32> = sites.iter().filter_map(covered).flatten().collect();
            sites.extend(more);
            return sites;
        }
        if self.top && state.layout().is_stacking() {
            let on_top = |&site: &i32| wanted.owners.contains(&state.who(kind, site));
            sites = sites.iter().filter(on_top).collect();
        }
        sites
    }

    /// Whether a site is one of them, without a list of the others.
    fn contains(&self, site: i32, ctx: &mut Context<'_>) -> bool {
        let wanted = self.wanted(ctx);
        if wanted.covers(ctx) {
            return self.sites(&wanted, ctx).contains(site);
        }
        let state = &ctx.play.state;
        let kind = wanted.only.unwrap_or(SiteType::Cell);
        let on_top = || wanted.owners.contains(&state.who(kind, site));
        wanted.holder.is_none_or(|holder| sites_in(holder, ctx).contains(&site))
            && wanted.places(state).any(|at| at.site == site)
            && (!self.top || !state.layout().is_stacking() || on_top())
    }

    /// What to look for now.
    fn wanted(&self, ctx: &mut Context<'_>) -> Wanted {
        // Java takes a container of -1 to mean any.
        let holder = self.container.as_ref().map(|container| container.eval(ctx));
        let holder = holder.filter(|&holder| holder != OFF);
        let in_hand = holder.is_some_and(|holder| holder > 0);
        let only = if in_hand { Some(SiteType::Cell) } else { self.kind };
        let (owners, player) = self.owner.owners(ctx);
        let mut pieces = match &self.pieces {
            Pieces::All => None,
            Pieces::Some(pieces) => {
                let mixed =
                    matches!(self.owner, Who::Role(Role::All | Role::Enemy | Role::NonMover));
                let layout = ctx.play.state.layout();
                let mut pieces = pieces.clone();
                pieces.retain(|&piece| mixed || layout.owner(piece) == player);
                Some(pieces)
            }
            Pieces::One(piece) => Some(vec![piece.eval(ctx)]),
        };
        if let Some(pieces) = &mut pieces {
            let layout = ctx.play.state.layout();
            pieces.retain(|&piece| owners.contains(&layout.owner(piece)));
        }
        Wanted { only, holder, owners, pieces }
    }
}

/// The pieces that [`Occupied`] looks for at the moment.
struct Wanted {
    /// The only kind of site that counts.
    only: Option<SiteType>,
    /// The only container that counts.
    holder: Option<i32>,
    owners: Vec<i32>,
    /// The only components that count.
    pieces: Option<Vec<i32>>,
}

impl Wanted {
    /// Whether the cells that a large piece covers count too.
    fn covers(&self, ctx: &Context<'_>) -> bool {
        self.holder == Some(0) && ctx.game.flags.has(Flags::LARGE_PIECE)
    }

    /// Where these pieces are, whatever the container.
    fn places<'a>(&'a self, state: &'a State) -> impl Iterator<Item = &'a Location> {
        let owned = &state.owned;
        let player = |owner: i32| usize::try_from(owner).ok();
        let chosen = self.pieces.iter().flatten().filter_map(move |&piece| {
            Some(owned.locations(player(state.layout().owner(piece))?, piece))
        });
        let owners = if self.pieces.is_none() { &self.owners[..] } else { &[] };
        let all = owners.iter().filter_map(move |&owner| player(owner));
        let here = chosen.flatten().chain(all.flat_map(|player| owned.everywhere(player)));
        here.filter(|at| self.only.is_none_or(|kind| at.kind == kind))
    }
}

impl Played {
    /// Whether a site is one of them, without listing the others where that can be helped.
    pub(super) fn contains(&self, site: i32, ctx: &mut Context<'_>) -> bool {
        match self {
            Self::Empty(kind, container) => {
                let holder = container.as_ref().map_or(0, |container| container.eval(ctx));
                empty_in(holder, *kind, ctx).is_some_and(|(held, kind, first)| {
                    site >= first && held.lists_as_empty(kind, site - first)
                })
            }
            Self::Occupied(occupied) => occupied.contains(site, ctx),
            Self::Moves(End::To, moves) if ctx.can_skip() => moves.leads_to(site, ctx),
            _ => self.eval(ctx).contains(site),
        }
    }

    pub(super) fn eval(&self, ctx: &mut Context<'_>) -> Region {
        match self {
            Self::Empty(kind, container) => {
                let holder = container.as_ref().map_or(0, |container| container.eval(ctx));
                match empty_in(holder, *kind, ctx) {
                    // The board counts its sites from 0, so its set can be copied whole.
                    Some((held, kind, 0)) => held.empty_region(kind),
                    Some((held, kind, first)) => {
                        held.empty_sites(kind).map(|place| first + place).collect()
                    }
                    None => Region::new(),
                }
            }
            Self::Occupied(occupied) => occupied.eval(ctx),
            Self::Context => ctx.vars.region.as_deref().cloned().unwrap_or_default(),
            Self::Pending => ctx.play.state.pending.values().iter().copied().collect(),
            Self::ToClear => ctx.play.state.memory.to_remove().iter().copied().collect(),
            Self::LastTo => last_to(ctx),
            Self::LastBetween => ctx
                .play
                .moves
                .last()
                .map_or_else(Region::new, |m| m.between.iter().copied().collect()),
            Self::Moves(end, moves) => {
                let site = |m: Move| match end {
                    End::From => m.from,
                    End::To => m.to,
                };
                ctx.budget.passing(|| moves.generate(ctx).into_iter().map(site).collect())
            }
            Self::Passed(moves) => {
                moves.generate(ctx).into_iter().flat_map(|m| m.between).collect()
            }
            Self::Winning(player, moves) => {
                player.as_ref().map_or_else(Region::new, |player| winning(player, moves, ctx))
            }
            Self::State(kind, value) => {
                let value = value.eval(ctx);
                let state = &ctx.play.state;
                let cells = state.layout().features().containers.first().map_or(0, |c| c.sites);
                let Some(board) = state.container(0) else { return Region::new() };
                (0..cells as i32).filter(|&site| board.state(*kind, site) == value).collect()
            }
            Self::Random(from, count) => {
                let from = match from {
                    Some(from) => from.eval(ctx),
                    None => Self::Empty(SiteType::Cell, None).eval(ctx),
                };
                let from: Vec<i32> = from.iter().collect();
                let wanted = usize::try_from(count.eval(ctx)).unwrap_or(0).min(from.len());
                let mut picked = Region::new();
                // Picking the same site again uses up a random number too.
                while picked.len() < wanted && ctx.budget.spend(1) {
                    picked.insert(from[ctx.chance.below(from.len() as u32) as usize]);
                }
                picked
            }
            Self::Hidden(secret, kind, player) => {
                let players = player.players(ctx);
                let state = &ctx.play.state;
                let Some(board) = state.container(0) else { return Region::new() };
                let hidden = |site: &i32| {
                    players
                        .iter()
                        .filter_map(|&player| usize::try_from(player).ok())
                        .any(|player| board.is_hidden(*kind, *site, 0, player, *secret))
                };
                (0..state.board_sites(*kind) as i32).filter(hidden).collect()
            }
        }
    }
}

/// The numbers of the sites in a container.
fn sites_in(container: i32, ctx: &Context<'_>) -> Range<i32> {
    let containers = &ctx.game.equipment.containers;
    let container = usize::try_from(container).ok().and_then(|number| containers.get(number));
    container.map_or(0..0, Container::numbers)
}

/// A container whose empty sites are asked for, the kind of site that counts there and its first
/// site. Every container but the board has only cells.
fn empty_in<'a>(
    container: i32,
    kind: SiteType,
    ctx: &'a Context<'_>,
) -> Option<(&'a state::Container, SiteType, i32)> {
    let kind = if container > 0 { SiteType::Cell } else { kind };
    let held = ctx.play.state.container(usize::try_from(container).ok()?)?;
    Some((held, kind, sites_in(container, ctx).start))
}

/// The sites where one of a player's moves of the rule wins at once.
fn winning(player: &Who, moves: &Moves, ctx: &mut Context<'_>) -> Region {
    let player = player.number(ctx);
    if ctx.vars.inside_wins == DEEPEST {
        ctx.budget.fail("The end rules look for winning moves again and again");
        return Region::new();
    }
    ctx.vars.inside_wins += 1;
    let sites = if player == ctx.mover() {
        wins_of_mover(moves, ctx)
    } else {
        // Others move as if it were their turn.
        let standing = &ctx.play.standing;
        let (previous, next) = (standing.previous_active(player), standing.next_active(player));
        ctx.ahead(|ahead| {
            ahead.as_player(player, previous, next, |ahead| wins_of_mover(moves, ahead))
        })
    };
    ctx.vars.inside_wins -= 1;
    sites
}

/// The sites where one of the mover's moves of the rule wins at once.
fn wins_of_mover(moves: &Moves, ctx: &mut Context<'_>) -> Region {
    let mover = ctx.mover();
    let mut sites = Region::new();
    for m in ctx.budget.passing(|| moves.generate(ctx)) {
        if ctx.budget.is_spent() {
            break;
        }
        if m.to < 0 || sites.contains(m.to) {
            continue;
        }
        let wins = ctx.ahead(|ahead| {
            ahead.game.advance(&m, ahead);
            ahead.play.standing.winners.contains(&mover)
        });
        if wins {
            sites.insert(m.to);
        }
    }
    sites
}

/// Every site that the last move went to. While its consequences are being worked out, Java works
/// them out once more, which only matters for the random numbers that they draw.
fn last_to(ctx: &mut Context<'_>) -> Region {
    let Some(last) = ctx.play.moves.last().cloned() else { return Region::new() };
    let cells = ctx.play.state.layout().features().containers.first().map_or(0, |c| c.sites);
    let mut sites = Region::from_iter([last.to]);
    // A move inside another goes where its chosen change goes.
    let counted = last.actions.iter().filter(|action| action.decision || !last.led);
    let ends = counted.map(|action| action.effect.to());
    sites.extend(ends.filter(|&to| to < cells as i32));
    if !last.then.is_empty() && !std::mem::replace(&mut ctx.vars.replaying, true) {
        for then in &last.then {
            then.moves.generate(ctx);
        }
        ctx.vars.replaying = false;
    }
    sites
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Option<Played>> {
    let args = b.args(call);
    Ok(Some(match (call.path(), call.word()) {
        ("functions.region.sites.Sites", "")
            if call.args.iter().all(|arg| *arg == Arg::Missing) =>
        {
            Played::Context
        }
        ("functions.region.sites.Sites", "Empty") => {
            Played::Empty(args.kind("elementType")?, args.get("index")?)
        }
        ("functions.region.sites.Sites", "State") => {
            Played::State(args.kind_to_read("elementType")?, args.or("index", Int::Const(OFF))?)
        }
        ("functions.region.sites.Sites", "Pending") => Played::Pending,
        ("functions.region.sites.Sites", "ToClear") => Played::ToClear,
        ("functions.region.sites.Sites", "LastTo") => Played::LastTo,
        ("functions.region.sites.Sites", "From") => Played::Moves(End::From, args.get("moves")?),
        ("functions.region.sites.Sites", "To") => Played::Moves(End::To, args.get("moves")?),
        ("functions.region.sites.Sites", "Between") => Played::Passed(args.get("moves")?),
        ("functions.region.sites.Sites", "Random") => {
            Played::Random(args.get("region")?, args.or("num", Int::Const(1))?)
        }
        ("functions.region.sites.Sites", "Winning") => {
            args.pass_over(&["elementType", "name"]);
            Played::Winning(args.any(&["pid", "role"])?, args.get("moves")?)
        }
        ("functions.region.sites.Sites", "Hidden") => {
            let secret = args.or("dataType", Secret::All)?;
            Played::Hidden(secret, args.kind("type")?, args.get("to")?)
        }
        ("functions.region.sites.Sites", "Occupied") => {
            let names: Vec<Arc<str>> = args.get("components")?;
            // Java looks the names up when it prepares the rule.
            let called = |names: &[Arc<str>]| {
                b.components_where(|piece| names.iter().any(|name| piece.is_called(name)))
            };
            let pieces = match args.get::<Option<Int>>("component") {
                Ok(Some(piece)) => Pieces::One(piece),
                Ok(None) if names.is_empty() => Pieces::All,
                Ok(None) => Pieces::Some(called(&names)),
                Err(_) => Pieces::Some(called(&[args.get("component")?])),
            };
            let owner: Who = args.get("by")?;
            let container = match call.peek("container") {
                Arg::Text(_) => Some(holder(call, b, args.get("container")?, &owner)?),
                _ => args.get::<Option<Int>>("container")?.map(Holder::Numbered),
            };
            Played::Occupied(Occupied {
                kind: args.kind_if_known("on")?,
                owner,
                container,
                pieces,
                top: args.or("top", true)?,
            })
        }
        ("functions.region.last.Last", "Between") => Played::LastBetween,
        _ => return Ok(None),
    }))
}

/// A container by its name. A name with "Hand" in it, asked for by a role, means that role's hand.
fn holder(call: &Call, b: &Builder<'_>, name: Arc<str>, owner: &Who) -> Result<Holder> {
    if let Who::Role(role) = owner
        && name.contains("Hand")
    {
        let containers = b.equipment.containers.iter().zip(0..);
        let hands: Vec<_> = containers
            .filter(|(c, _)| c.kind == ContainerKind::Hand && c.name.contains(&*name))
            .map(|(c, number)| (c.owner, number))
            .collect();
        return match hands.is_empty() {
            true => Err(b.no_container(&name, call)),
            false => Ok(Holder::HandOf(*role, hands)),
        };
    }
    Ok(Holder::Numbered(Int::Const(b.container(&name, call)?.0 as i32)))
}
