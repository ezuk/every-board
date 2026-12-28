//! Moves that put pieces down, take them away or turn them into others.

use std::sync::Arc;

use super::Then;
use super::parts::{At, Pieces, To, holds, or_usual};
use crate::equipment::{Component, ContainerKind, Equipment};
use crate::language::Call;
use crate::play::{Action, Effect, Move, Place};
use crate::rules::{Bool, Builder, Context, Int, Result, Role, When};
use crate::site::{OFF, SiteType};

/// A rule for putting pieces down, taking them away or changing them.
#[derive(Clone, Debug)]
pub(super) enum Placing {
    Add(Add),
    Claim(Claim),
    Remove(Remove),
    Promote(Promote),
    Flip(SiteType, Int),
    TakeControl(TakeControl),
    TakeDomino,
}

/// Puts components on sites.
#[derive(Clone, Debug)]
pub(super) struct Add {
    pieces: Pieces,
    to: To,
    count: Int,
    /// What follows. Java forgets it for large pieces.
    then: Option<Arc<Then>>,
}

/// Puts a component on a site to show who owns it.
#[derive(Clone, Debug)]
pub(super) struct Claim {
    pieces: Pieces,
    kind: SiteType,
    at: At,
    test: Option<Bool>,
    /// What follows. For a single site it becomes part of the move.
    then: Option<Arc<Then>>,
}

/// Takes pieces away.
#[derive(Clone, Debug)]
pub(super) struct Remove {
    kind: SiteType,
    at: At,
    level: Option<Int>,
    /// Leaves the pieces on the board until the turn ends.
    later: bool,
    count: Int,
}

/// Turns the piece on a site into another component.
#[derive(Clone, Debug)]
pub(super) struct Promote {
    kind: SiteType,
    at: Int,
    into: Into,
    /// Who owns the new component, when that is not clear from its name.
    owner: Option<Int>,
}

/// Gives pieces a new owner.
#[derive(Clone, Debug)]
pub(super) struct TakeControl {
    kind: SiteType,
    /// Whose pieces.
    of: Role,
    /// The new owner.
    by: Int,
    /// Only the pieces here.
    at: Option<At>,
}

/// What a piece can become.
#[derive(Clone, Debug)]
enum Into {
    /// Components by name.
    Named(Vec<Named>),
    /// The component with the same name as this one.
    Like(Int),
    /// Exactly these components.
    Components(Vec<Int>),
}

/// The components that a name can stand for.
#[derive(Clone, Debug)]
struct Named {
    /// The one with exactly this name.
    exact: Option<i32>,
    /// Those with a name that contains it.
    similar: Vec<i32>,
}

impl Placing {
    /// The site of a promotion, which counts as where it goes when Java looks for threats.
    pub(super) fn promoted(&self, ctx: &mut Context<'_>) -> Option<i32> {
        match self {
            Self::Promote(promote) => Some(promote.at.eval(ctx)),
            _ => None,
        }
    }

    pub(super) fn generate(&self, chosen: bool, ctx: &mut Context<'_>) -> Vec<Move> {
        match self {
            Self::Add(add) => add.generate(chosen, ctx),
            Self::Claim(claim) => claim.generate(chosen, ctx),
            Self::Remove(remove) => remove.generate(chosen, ctx),
            Self::Promote(promote) => promote.generate(chosen, ctx),
            Self::Flip(kind, site) => flip(*kind, site.eval(ctx), ctx).into_iter().collect(),
            Self::TakeControl(take) => take.generate(ctx),
            Self::TakeDomino => take_domino(ctx).into_iter().collect(),
        }
    }
}

/// A move at one site. Edges have no direction.
fn at_site(kind: SiteType, site: i32, m: Move) -> Move {
    let edge = if kind == SiteType::Edge { site } else { OFF };
    Move { from: site, to: site, edge, oriented: edge == OFF, ..m }
}

impl Add {
    fn generate(&self, chosen: bool, ctx: &mut Context<'_>) -> Vec<Move> {
        let before = (ctx.vars.from, ctx.vars.to);
        let count = self.count.eval(ctx);
        let mut moves = vec![];
        if count < 1 {
            return moves;
        }
        for piece in &self.pieces.components {
            let what = piece.eval(ctx);
            if what == OFF {
                continue;
            }
            let component = usize::try_from(what).ok();
            let component = component.and_then(|what| ctx.game.equipment.components.get(what));
            if component.is_some_and(Component::is_large) {
                self.add_large(what, chosen, ctx, &mut moves);
                continue;
            }
            match &self.to.at {
                At::Site(site) => {
                    let site = site.eval(ctx);
                    ctx.vars.to = site;
                    // Java looks no further than the first small component, and forgets to put `to`
                    // back when the condition does not hold.
                    if holds(self.to.test.as_ref(), ctx) {
                        moves.push(self.at(site, what, count, chosen, ctx).0);
                        // Large pieces that came before it get what follows after all.
                        moves.iter_mut().for_each(|m| m.then.extend(self.then.clone()));
                        (ctx.vars.from, ctx.vars.to) = before;
                    }
                    return moves;
                }
                At::Sites(sites) => {
                    for site in sites.eval(ctx).iter() {
                        ctx.vars.to = site;
                        if !ctx.budget.spend(1) || !holds(self.to.test.as_ref(), ctx) {
                            continue;
                        }
                        let (mut m, applied) = self.at(site, what, count, chosen, ctx);
                        m.then.extend(self.then.clone());
                        if applied {
                            // Java lists the same move twice.
                            moves.push(Move { copies: 2, ..m.clone() });
                            moves.push(Move { copies: 2, ..m });
                        } else {
                            moves.push(m);
                        }
                    }
                }
            }
        }
        (ctx.vars.from, ctx.vars.to) = before;
        moves
    }

    /// A move for every way that a large piece fits on empty sites with its root on one of the
    /// named sites. Java looks at no condition and adds only one of them.
    fn add_large(&self, what: i32, chosen: bool, ctx: &mut Context<'_>, moves: &mut Vec<Move>) {
        let wanted = self.pieces.state.as_ref().map_or(OFF, |state| state.eval(ctx));
        let roots: Vec<i32> = match &self.to.at {
            At::Site(site) => vec![site.eval(ctx)],
            At::Sites(sites) => sites.eval(ctx).iter().collect(),
        };
        let kind = self.to.kind;
        let large = ctx.play.state.layout().features().large.clone();
        let turns = ctx.game.equipment.components[what as usize].walks.as_ref();
        let states = turns.map_or(0, |walks| walks.len() as i32 * 4);
        let mover = ctx.mover();
        for root in roots.into_iter().filter(|&root| root >= 0) {
            for state in (0..states).filter(|&state| wanted == OFF || wanted == state) {
                if !ctx.budget.spend(1) {
                    return;
                }
                let cells = large.covers(what, root, state).unwrap_or_default();
                let held = &ctx.play.state;
                let holder = held.layout().container_of(root);
                let free = held
                    .container(holder)
                    .is_some_and(|holder| cells.iter().all(|&cell| holder.is_empty(kind, cell)));
                if cells.is_empty() || !free {
                    continue;
                }
                let add = Effect::Add {
                    at: Place::new(kind, root),
                    what,
                    count: 1,
                    state,
                    rotation: OFF,
                    value: OFF,
                    stack: false,
                };
                let m = Move::new(Action { effect: add, decision: chosen });
                moves.push(Move { mover, state, ..at_site(kind, root, m) });
            }
        }
    }

    /// The move for one site, and whether something else happens too.
    fn at(
        &self,
        site: i32,
        what: i32,
        count: i32,
        chosen: bool,
        ctx: &mut Context<'_>,
    ) -> (Move, bool) {
        let kind = self.to.kind;
        let state = self.pieces.state.as_ref().map_or(OFF, |state| state.eval(ctx));
        let place = |ctx: &mut Context<'_>| match &self.to.level {
            Some(level) => {
                let at = Place::at_level(kind, site, level.eval(ctx));
                Effect::Insert { at, what, state }
            }
            None => Effect::Add {
                at: Place::new(kind, site),
                what,
                count: 1,
                state,
                rotation: OFF,
                value: OFF,
                stack: false,
            },
        };
        let mut first = place(ctx);
        if let Effect::Add { at, .. } = &mut first
            && ctx.play.state.layout().is_stacking()
        {
            // Java asks the container that has this number, which can be a hand.
            let state = &ctx.play.state;
            at.level = state.stack_size(state.layout().kind_at(kind, site), site) as i32;
        }
        let mut m = Move::new(Action { effect: first, decision: chosen });
        for _ in 1..count {
            if !ctx.budget.keep(1) {
                break;
            }
            m.actions.push(place(ctx).follows());
        }
        let mut applied = false;
        if let Some(apply) = &self.to.apply
            && holds(apply.test.as_ref(), ctx)
        {
            (ctx.vars.from, ctx.vars.to) = (site, site);
            m = apply.lead(m, ctx);
            applied = true;
        }
        (Move { mover: ctx.mover(), ..at_site(kind, site, m) }, applied)
    }
}

impl Claim {
    fn generate(&self, chosen: bool, ctx: &mut Context<'_>) -> Vec<Move> {
        let before = (ctx.vars.from, ctx.vars.to);
        let mut moves = vec![];
        for piece in &self.pieces.components {
            let what = piece.eval(ctx);
            match &self.at {
                // Java looks no further than the first piece here, nor at whether there is a site.
                At::Site(site) => {
                    let site = site.eval(ctx);
                    ctx.vars.to = site;
                    if holds(self.test.as_ref(), ctx) {
                        let mut m = self.at(site, what, chosen, ctx);
                        (ctx.vars.from, ctx.vars.to) = (site, site);
                        let follows = self.then.as_ref().map(|then| then.moves.generate(ctx));
                        m.actions.extend(follows.into_iter().flatten().flat_map(|m| m.actions));
                        moves.push(m);
                    }
                    break;
                }
                At::Sites(sites) => {
                    for site in sites.eval(ctx).iter() {
                        ctx.vars.to = site;
                        if ctx.budget.spend(1) && holds(self.test.as_ref(), ctx) {
                            let mut m = self.at(site, what, chosen, ctx);
                            m.mover = ctx.mover();
                            m.then.extend(self.then.clone());
                            moves.push(m);
                        }
                    }
                }
            }
        }
        (ctx.vars.from, ctx.vars.to) = before;
        moves
    }

    /// The move that claims one site.
    fn at(&self, site: i32, what: i32, chosen: bool, ctx: &mut Context<'_>) -> Move {
        let state = self.pieces.state.as_ref().map_or(OFF, |state| state.eval(ctx));
        let effect = Effect::Add {
            at: Place::new(self.kind, site),
            what,
            count: 1,
            state,
            rotation: OFF,
            value: OFF,
            stack: false,
        };
        at_site(self.kind, site, Move::new(Action { effect, decision: chosen }))
    }
}

impl Remove {
    /// `(remove (site))`, which captures use when the author names no effect.
    pub(super) fn one(kind: SiteType, site: Int) -> Self {
        Self { kind, at: At::Site(site), level: None, later: false, count: Int::Const(1) }
    }

    fn generate(&self, chosen: bool, ctx: &mut Context<'_>) -> Vec<Move> {
        let sites = self.at.sites(ctx);
        let count = self.count.eval(ctx);
        let mover = ctx.mover();
        let mut moves = vec![];
        for site in sites {
            let kind = ctx.play.state.layout().kind_at(self.kind, site);
            if ctx.play.state.what(kind, site) <= 0 {
                continue;
            }
            let height = ctx.play.state.stack_size(kind, site) as i32;
            let level = match &self.level {
                Some(level) => level.eval(ctx).max(0),
                None => height - 1,
            };
            let top = !ctx.play.state.layout().is_stacking() || level == height - 1;
            let effect = if self.later {
                Effect::RemoveLater { kind: Some(kind), site }
            } else {
                Effect::Remove(Place::at_level(kind, site, if top { OFF } else { level }))
            };
            let mut m = Move::new(Action { effect: effect.clone(), decision: chosen });
            for _ in 1..count {
                if !ctx.budget.spend(1) {
                    break;
                }
                m.actions.push(effect.clone().follows());
            }
            moves.push(Move { mover, ..m });
        }
        moves
    }
}

impl Promote {
    fn generate(&self, chosen: bool, ctx: &mut Context<'_>) -> Vec<Move> {
        let site = self.at.eval(ctx);
        if site < 0 {
            return vec![];
        }
        let into: Vec<i32> = match &self.into {
            Into::Components(components) => components.iter().map(|c| c.eval(ctx)).collect(),
            Into::Named(names) => names.iter().map(|name| self.find(name, ctx)).collect(),
            Into::Like(component) => {
                let component = usize::try_from(component.eval(ctx)).unwrap_or(0);
                match ctx.game.equipment.components.get(component) {
                    Some(like) if component > 0 => {
                        vec![self.find(&Named::new(&like.name, &ctx.game.equipment), ctx)]
                    }
                    _ => vec![],
                }
            }
        };
        let mover = ctx.mover();
        let promote = |what| Effect::Promote { at: Place::new(self.kind, site), what };
        let one = |what| Move::new(Action { effect: promote(what), decision: chosen });
        into.into_iter().map(|what| Move { mover, ..one(what) }).collect()
    }

    /// The component with a name, for the right owner. 0 if the owner has none.
    fn find(&self, name: &Named, ctx: &mut Context<'_>) -> i32 {
        let Some(owner) = &self.owner else {
            return name.exact.unwrap_or_else(|| {
                ctx.budget.fail("The rules turn a piece into one that this game does not have");
                0
            });
        };
        let owner = owner.eval(ctx);
        let layout = ctx.play.state.layout();
        name.similar.iter().copied().find(|&what| layout.owner(what) == owner).unwrap_or(0)
    }
}

/// Turns the pieces on a site over. A stack ends up in reverse order.
fn flip(kind: SiteType, site: i32, ctx: &mut Context<'_>) -> Option<Move> {
    if site == OFF {
        return None;
    }
    let state = &ctx.play.state;
    let kind = state.layout().kind_at(kind, site);
    let flipped = |what: i32, side: i32| {
        let component = ctx.game.equipment.components.get(usize::try_from(what).ok()?)?;
        let (first, second) = component.flips?;
        Some(if side == first {
            second
        } else if side == second {
            first
        } else {
            side
        })
    };
    let height = state.stack_size(kind, site);
    if height <= 1 {
        let state = flipped(state.what(kind, site), state.state(kind, site))?;
        return Some(Move::new(Effect::SetState { at: Place::new(kind, site), state }.follows()));
    }
    let layer = |level| Effect::Remove(Place::at_level(kind, site, level as i32));
    let added = (0..height).rev().map(|level| {
        let what = state.what_at(kind, site, level);
        let side = state.state_at(kind, site, level);
        Effect::Add {
            at: Place::new(kind, site),
            what,
            count: 1,
            state: flipped(what, side).unwrap_or(side),
            rotation: state.rotation_at(kind, site, level),
            value: state.value_at(kind, site, level),
            stack: true,
        }
    });
    let actions = (0..height).map(layer).chain(added).map(Effect::follows).collect();
    Some(Move { actions, ..Move::default() })
}

impl TakeControl {
    fn generate(&self, ctx: &mut Context<'_>) -> Vec<Move> {
        let by = self.by.eval(ctx);
        let owners = match self.of {
            Role::All => (0..=ctx.players() + 1).collect(),
            of => vec![of.number(ctx)],
        };
        let owned = &ctx.play.state.owned;
        let mut sites: Vec<i32> =
            owners.into_iter().flat_map(|p| owned.sites(p as usize)).collect();
        if let Some(at) = &self.at {
            let wanted = at.sites(ctx);
            sites.retain(|site| wanted.contains(site));
        }
        let (state, components) = (&ctx.play.state, &ctx.game.equipment.components);
        let take = |site: i32| {
            let at = Place::new(self.kind, site);
            let kind = state.layout().kind_at(self.kind, site);
            let old = components.get(state.what(kind, site) as usize)?;
            let twin = |new: &Component| new.owner == by && new.short_name == old.short_name;
            let (what, _) = (0..).zip(components).skip(1).find(|(_, new)| twin(new))?;
            let add = Effect::Add {
                at,
                what,
                count: state.count(kind, site),
                state: state.state(kind, site),
                rotation: state.rotation(kind, site),
                value: state.value(kind, site),
                stack: false,
            };
            let actions = vec![Effect::Remove(at).follows(), add.follows()];
            Some(Move { actions, from: site, to: site, ..Move::default() })
        };
        sites.into_iter().filter_map(take).collect()
    }
}

/// Puts a random domino from the pile into the mover's hand.
fn take_domino(ctx: &mut Context<'_>) -> Option<Move> {
    let pile = ctx.play.state.memory.dominoes.clone();
    if pile.is_empty() {
        return None;
    }
    let mover = ctx.mover();
    let containers = ctx.game.equipment.containers.iter().zip(0..);
    let mut hands = containers.filter(|(hand, _)| hand.kind == ContainerKind::Hand);
    let (hand, index) = hands.find(|(hand, _)| hand.owner == mover)?;
    let site = ctx.play.state.container(index)?.empty_sites(SiteType::Cell).next()?;
    let what = pile[ctx.chance.below(pile.len() as u32) as usize];
    let add = Effect::Add {
        at: Place::new(SiteType::Cell, site + hand.first_site as i32),
        what,
        count: 1,
        state: 0,
        rotation: OFF,
        value: OFF,
        stack: false,
    };
    Some(Move::new(add.follows()))
}

impl Named {
    fn new(name: &str, equipment: &Equipment) -> Self {
        let exact = equipment.components_where(|component| component.name == name);
        let similar = equipment.components_where(|component| component.name.contains(name));
        Self { exact: exact.first().copied(), similar }
    }
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Option<Placing>> {
    let args = b.args(call);
    Ok(Some(match (call.name(), call.word()) {
        ("Add", _) | ("Move", "Add") => {
            // This only decides how the game stores its pieces.
            args.pass_over(&["stack"]);
            let pieces = or_usual(call, "what", b, |_| Pieces::usual())?;
            let mut to: To = args.get("to")?;
            to.level = args.call("to")?.unprepared("level")?;
            let count = args.or("count", Int::Const(1))?;
            Placing::Add(Add { pieces, to, count, then: args.get("then")? })
        }
        ("Claim", _) | ("Move", "Claim") => {
            let To { kind, at, test, .. } = args.get("to")?;
            let pieces = or_usual(call, "what", b, |_| Pieces::usual())?;
            Placing::Claim(Claim { pieces, kind, at, test, then: args.get("then")? })
        }
        ("Remove", _) | ("Move", "Remove") => Placing::Remove(Remove {
            kind: args.kind("type")?,
            at: match args.get("regionFunction")? {
                Some(sites) => At::Sites(sites),
                None => At::Site(args.get("locationFunction")?),
            },
            level: args.unprepared("level")?,
            later: args.get::<Option<When>>("at")? == Some(When::EndOfTurn),
            count: args.or("count", Int::Const(1))?,
        }),
        ("Promote", _) | ("Move", "Promote") => {
            let what = args.call("what")?;
            what.pass_over(&["state"]);
            let names: Vec<Arc<str>> = what.list("nameComponent", "nameComponents")?;
            let into = if !names.is_empty() {
                Into::Named(names.iter().map(|name| Named::new(name, b.equipment)).collect())
            } else if what.has("components") {
                Into::Components(what.unprepared("components")?)
            } else {
                Into::Like(what.get("component")?)
            };
            // Java never looks at the state.
            what.pass_over(&["state"]);
            let owner = match args.has("who") {
                true => args.unprepared("who")?,
                false => args.get("role")?,
            };
            let (kind, at) = (args.kind("type")?, args.or("locationFn", Int::to())?);
            Placing::Promote(Promote { kind, at, into, owner })
        }
        ("Flip", _) => Placing::Flip(args.kind("type")?, args.or("loc", Int::to())?),
        ("Take", "Control") => Placing::TakeControl(TakeControl {
            kind: args.kind("type")?,
            of: args.get("of")?,
            by: args.get("by")?,
            at: match args.get("to")? {
                Some(sites) => Some(At::Sites(sites)),
                None => args.get::<Option<Int>>("at")?.map(At::Site),
            },
        }),
        ("Take", "Domino") => Placing::TakeDomino,
        _ => return Ok(None),
    }))
}
