//! Putting pieces down before the game begins.

use std::sync::Arc;

use super::{Needs, optional};
use crate::equipment::ContainerKind;
use crate::game::Flags;
use crate::language::Call;
use crate::play::{Effect, Place};
use crate::rules::{Args, Builder, Context, Int, Result, Sites};
use crate::site::{OFF, SiteType};
use crate::spelling::nearest;

/// `(place ...)`: pieces of one component to put down.
#[derive(Clone, Debug)]
pub(super) struct Placement {
    pieces: Pieces,
    look: Look,
    /// On how many sites Java expects them. None is for every site of the board.
    places: Option<usize>,
}

/// How pieces are when they are put down.
#[derive(Clone, Debug)]
struct Look {
    kind: SiteType,
    count: Int,
    state: Int,
    rotation: Int,
    value: Int,
}

/// What a [`Look`] says at one moment.
#[derive(Clone, Copy, Debug)]
struct Seen {
    kind: SiteType,
    count: i32,
    state: i32,
    rotation: i32,
    value: i32,
}

/// What to put down, and where.
#[derive(Clone, Debug)]
enum Pieces {
    /// A component on all of these sites.
    On(i32, Vec<Int>),
    /// A component on all sites of a set.
    Fill(i32, Sites),
    /// A component on the first empty site of a container.
    FirstEmpty(i32, usize),
    /// A component on a site of a container, counted from its first one.
    Within(i32, usize, Int),
    /// A component on the first empty site of a container, for every player.
    PerPlayer(Vec<(i32, usize)>),
}

impl Look {
    fn build(call: &Call, count: Int, b: &Builder<'_>) -> Result<Self> {
        Ok(Self {
            kind: b.args(call).kind("type")?,
            count,
            state: optional(call, "state", b)?,
            rotation: optional(call, "rotation", b)?,
            value: optional(call, "value", b)?,
        })
    }

    /// Notes the number of pieces on `sites` sites, and what a site has to keep about them. As in Java, a
    /// site keeps the state of a piece, for example, only if there is one before the game begins.
    fn needs(&self, needs: &mut Needs, sites: usize, ctx: &mut Context<'_>) {
        let seen = self.eval(ctx);
        needs.pieces(seen.count, sites);
        needs.state(seen.state);
        let kept = [
            (seen.state, Flags::SITE_STATE),
            (seen.rotation, Flags::ROTATION),
            (seen.value, Flags::VALUE),
        ];
        let kept = kept.into_iter().filter(|&(number, _)| number != OFF);
        kept.for_each(|(_, flag)| needs.flags |= flag);
    }

    fn eval(&self, ctx: &mut Context<'_>) -> Seen {
        Seen {
            kind: self.kind,
            count: self.count.eval(ctx),
            state: self.state.eval(ctx),
            rotation: self.rotation.eval(ctx),
            value: self.value.eval(ctx),
        }
    }
}

impl Seen {
    fn put(self, what: i32, site: i32, stack: bool, ctx: &mut Context<'_>) {
        let Self { kind, count, state, rotation, value } = self;
        let count = if stack { 1 } else { count };
        let at = Place::new(kind, site);
        ctx.set_up(Effect::Add { at, what, count, state, rotation, value, stack });
    }
}

impl Placement {
    pub(super) fn apply(&self, ctx: &mut Context<'_>) {
        let seen = self.look.eval(ctx);
        match &self.pieces {
            Pieces::On(what, sites) => {
                for site in sites {
                    let site = site.eval(ctx);
                    seen.put(*what, site, false, ctx);
                }
            }
            Pieces::Fill(what, sites) => {
                for site in sites.eval(ctx).iter() {
                    seen.put(*what, site, false, ctx);
                }
            }
            Pieces::FirstEmpty(what, container) => {
                if let Some(site) = first_empty(*container, ctx) {
                    seen.put(*what, site, false, ctx);
                }
            }
            Pieces::Within(what, container, site) => {
                let site = first_site(*container, ctx) + site.eval(ctx);
                seen.put(*what, site, false, ctx);
            }
            Pieces::PerPlayer(pieces) => {
                for &(what, container) in pieces {
                    if let Some(site) = first_empty(container, ctx) {
                        seen.put(what, site, false, ctx);
                    }
                }
            }
        }
    }

    pub(super) fn needs(&self, needs: &mut Needs, ctx: &mut Context<'_>) {
        let board = ctx.game.equipment.containers.first();
        let places = self.places.unwrap_or_else(|| board.map_or(0, |board| board.sites));
        self.look.needs(needs, places, ctx);
        needs.several(self.look.count.eval(ctx));
    }

    pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Self> {
        let args = b.args(call);
        let item: Arc<str> = args.get("item")?;
        // One form takes many places, and the other takes one place or a container.
        if call.has_parameter("counts") {
            let count = args.get::<Vec<Int>>("counts")?.into_iter().next();
            let what = component(&item, call, b)?;
            let pieces = if args.has("coords") {
                Pieces::On(what, known_sites(args, b)?)
            } else if args.has("region") {
                Pieces::Fill(what, args.get("region")?)
            } else {
                Pieces::On(what, args.get("locs")?)
            };
            // Java takes the first of these three that is there.
            args.pass_over(&["coords", "region", "locs"]);
            let look = Look::build(call, count.unwrap_or(Int::Const(1)), b)?;
            let locs = call.peek("locs").items().len();
            // Java counts a list of coordinates as one place.
            let places = if args.has("locs") { locs } else { 1 };
            let places = (!args.has("region")).then_some(places);
            return Ok(Self { pieces, look, places });
        }
        let look = Look::build(call, args.or("count", Int::Const(1))?, b)?;
        let container: Option<Arc<str>> = args.get("container")?;
        let pieces = match container {
            Some(name) if *name == *"Hand" && !item.contains(|c: char| c.is_ascii_digit()) => {
                per_player(&item, call, b)?
            }
            Some(name) => {
                let what = component(&item, call, b)?;
                let container = container_index(&name, call, b)?;
                if b.equipment.components[what as usize].is_die() {
                    Pieces::FirstEmpty(what, container)
                } else if name.contains("Hand") {
                    // Java mistakes the number of the hand for that of the component.
                    Pieces::Within(container as i32, container, Int::Const(0))
                } else {
                    Pieces::Within(what, container, args.get("loc")?)
                }
            }
            None => {
                let what = component(&item, call, b)?;
                Pieces::On(what, one_site(args, call, b)?.into_iter().collect())
            }
        };
        Ok(Self { pieces, look, places: Some(1) })
    }
}

/// `(place "Pawn" "Hand")` gives every player their own pieces.
fn per_player(item: &str, call: &Call, b: &Builder<'_>) -> Result<Pieces> {
    let shared = b.equipment.components_where(|piece| piece.name == item);
    if let Some(&what) = shared.last()
        && b.equipment.components[what as usize].owner == b.players + 1
    {
        return container_index("Hand", call, b)
            .map(|hand| Pieces::Within(hand as i32, hand, Int::Const(0)));
    }
    let piece = |player: i32| -> Result<_> {
        let what = component(&format!("{item}{player}"), call, b)?;
        Ok((what, container_index(&format!("Hand{player}"), call, b)?))
    };
    (1..=b.players).map(piece).collect::<Result<_>>().map(Pieces::PerPlayer)
}

/// The component with this name.
fn component(name: &str, call: &Call, b: &Builder<'_>) -> Result<i32> {
    let found = b.equipment.components_where(|piece| piece.name == name);
    found.last().copied().ok_or_else(|| {
        let names = b.equipment.components.iter().skip(1).map(|piece| &*piece.name);
        let mut message = format!("There is no piece called \"{name}\"");
        message.push_str(&match nearest(name, names.clone()) {
            Some(meant) => format!(". Did you mean \"{meant}\"?"),
            None => ".".to_owned(),
        });
        let names: Vec<&str> = names.take(12).collect();
        message.push_str(&format!(" The pieces are {}", names.join(", ")));
        b.invalid(call, message)
    })
}

fn container_index(name: &str, call: &Call, b: &Builder<'_>) -> Result<usize> {
    b.container(name, call).map(|(index, _)| index)
}

/// The sites with the coordinates that exist.
pub(super) fn known_sites(args: Args<'_>, b: &Builder<'_>) -> Result<Vec<Int>> {
    let kind = args.kind("type")?;
    let names: Vec<Arc<str>> = args.get("coords")?;
    let sites = names.iter().filter_map(|name| b.equipment.site_called(kind, name));
    Ok(sites.map(Int::Const).collect())
}

/// The one site that a rule names by number or by coordinate, if it names any.
pub(super) fn one_site(args: Args<'_>, call: &Call, b: &Builder<'_>) -> Result<Option<Int>> {
    let Some(name) = args.get::<Option<Arc<str>>>("coord")? else { return args.get("loc") };
    let site = b.equipment.site_called(args.kind("type")?, &name);
    let unknown = || b.invalid(call, format!("There is no site \"{name}\" on this board"));
    site.map(|site| Some(Int::Const(site))).ok_or_else(unknown)
}

fn first_site(container: usize, ctx: &Context<'_>) -> i32 {
    let container = ctx.game.equipment.containers.get(container);
    container.map_or(OFF, |container| container.first_site as i32)
}

fn first_empty(container: usize, ctx: &Context<'_>) -> Option<i32> {
    let mut sites = ctx.play.state.container(container)?.empty_sites(SiteType::Cell);
    sites.next().map(|site| site + first_site(container, ctx))
}

/// `(place Stack ...)`: pieces to put on top of each other.
#[derive(Clone, Debug)]
pub(super) struct Stack {
    pieces: StackOf,
    look: Look,
}

/// What to stack, and where.
#[derive(Clone, Debug)]
enum StackOf {
    /// Several of one component on every site of a set. The counts are for one site each, or left
    /// out if they are all the same.
    Same(i32, Sites, Vec<Int>),
    /// Several of each component on one site.
    Mixed(Vec<i32>, Int),
    /// One of each component on a site of a container, counted from its first one.
    Within(Vec<i32>, usize, Int),
    /// One of each component on every site of a container.
    Everywhere(Vec<i32>, usize),
    /// A die on the first empty site of a container. It is thrown at once.
    Die(i32, usize),
}

impl Stack {
    pub(super) fn apply(&self, ctx: &mut Context<'_>) {
        let seen = self.look.eval(ctx);
        let within = |container: usize, ctx: &Context<'_>| {
            ctx.game.equipment.containers.get(container).map_or(0..0, |held| held.numbers())
        };
        match &self.pieces {
            StackOf::Same(what, sites, counts) => {
                for (place, site) in sites.eval(ctx).iter().enumerate() {
                    let count = counts.get(place).unwrap_or(&self.look.count);
                    let mut done = 0;
                    // A count left to chance is drawn again for every piece.
                    while done < count.eval(ctx) && !ctx.budget.is_spent() {
                        seen.put(*what, site, true, ctx);
                        done += 1;
                    }
                }
            }
            StackOf::Mixed(pieces, site) => {
                for &what in pieces {
                    let site = site.eval(ctx);
                    for _ in 0..seen.count {
                        if ctx.budget.is_spent() {
                            return;
                        }
                        seen.put(what, site, true, ctx);
                    }
                }
            }
            StackOf::Within(pieces, container, site) => {
                for &what in pieces {
                    let site = site.eval(ctx) + first_site(*container, ctx);
                    seen.put(what, site, true, ctx);
                }
            }
            StackOf::Everywhere(pieces, container) => {
                for &what in pieces {
                    within(*container, ctx).for_each(|site| seen.put(what, site, true, ctx));
                }
            }
            StackOf::Die(what, container) => {
                let Some(site) = first_empty(*container, ctx) else { return };
                seen.put(*what, site, true, ctx);
                let faces = ctx.game.equipment.components[*what as usize].faces().len() as u32;
                let state = ctx.chance.below(faces) as i32;
                ctx.set_up(Effect::RollDie { site, state });
            }
        }
    }

    pub(super) fn needs(&self, needs: &mut Needs, ctx: &mut Context<'_>) {
        let sites = match &self.pieces {
            StackOf::Same(_, sites, _) => sites.eval(ctx).len(),
            _ => 1,
        };
        self.look.needs(needs, sites, ctx);
        if let StackOf::Same(_, _, counts) = &self.pieces {
            needs.several(counts.first().unwrap_or(&self.look.count).eval(ctx));
        }
    }

    pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Self> {
        let args = b.args(call);
        let mut counts: Vec<Int> = vec![];
        if args.has("items") {
            // Java takes one of each piece then.
            args.pass_over(&["counts"]);
        } else if args.has("counts") {
            counts = args.get("counts")?;
        }
        // Java works out the first of several counts once more than it needs to.
        let count = args.or("count", Int::Const(1))?;
        let look = Look::build(call, counts.first().cloned().unwrap_or(count), b)?;
        let names: Vec<Arc<str>> = args.list("item", "items")?;
        let pieces: Vec<i32> =
            names.iter().map(|name| component(name, call, b)).collect::<Result<_>>()?;
        let container = args.get::<Option<Arc<str>>>("container")?;
        let container = container.map(|name| container_index(&name, call, b)).transpose()?;
        let many = args.has("locs") || args.has("region") || args.has("coords");
        let pieces = match (container, &pieces[..]) {
            (Some(container), &[what]) if b.equipment.components[what as usize].is_die() => {
                StackOf::Die(what, container)
            }
            (Some(container), _) => match args.get("loc")? {
                Some(site) => StackOf::Within(pieces, container, site),
                None => StackOf::Everywhere(pieces, container),
            },
            (None, &[what]) if many => {
                let sites = if args.has("region") {
                    args.get("region")?
                } else if args.has("locs") {
                    Sites::listed(args.get("locs")?)
                } else {
                    Sites::listed(known_sites(args, b)?)
                };
                if let Sites::Const(sites) = &sites
                    && !counts.is_empty()
                    && counts.len() != sites.len()
                {
                    return Err(b.invalid(call, "There must be as many counts as sites"));
                }
                StackOf::Same(what, sites, counts)
            }
            (None, _) => match one_site(args, call, b)? {
                Some(site) => StackOf::Mixed(pieces, site),
                None => return Err(b.invalid(call, "This does not say where to put the stack")),
            },
        };
        Ok(Self { pieces, look })
    }
}

/// `(place Random ...)`: components to put on empty sites picked by chance.
#[derive(Clone, Debug)]
pub(super) struct Scatter {
    pieces: Vec<i32>,
    sites: Sites,
    look: Look,
    /// Picks the components by chance too. Java then leaves half of them out.
    any_order: bool,
}

impl Scatter {
    pub(super) fn apply(&self, ctx: &mut Context<'_>) {
        if !self.any_order {
            for &what in &self.pieces {
                let mut sites: Vec<i32> = self.sites.eval(ctx).iter().collect();
                self.scatter(what, &mut sites, ctx);
            }
            return;
        }
        let mut sites: Vec<i32> = self.sites.eval(ctx).iter().collect();
        let mut pieces = self.pieces.clone();
        let mut done = 0;
        while done + 1 < pieces.len() {
            let pick = ctx.chance.below(pieces.len() as u32) as usize;
            let what = pieces.remove(pick);
            self.scatter(what, &mut sites, ctx);
            done += 1;
        }
    }

    /// Puts pieces of one component on some of the sites, and takes those out of the list.
    fn scatter(&self, what: i32, sites: &mut Vec<i32>, ctx: &mut Context<'_>) {
        let kind = self.look.kind;
        sites.retain(|&site| ctx.play.state.what(kind, site) == 0);
        let (state, value) = (self.look.state.eval(ctx), self.look.value.eval(ctx));
        let seen = Seen { kind, count: 1, state, rotation: OFF, value };
        let mut done = 0;
        while done < self.look.count.eval(ctx) && !sites.is_empty() && !ctx.budget.is_spent() {
            let pick = ctx.chance.below(sites.len() as u32) as usize;
            seen.put(what, sites.remove(pick), false, ctx);
            done += 1;
        }
    }

    pub(super) fn needs(&self, needs: &mut Needs, ctx: &mut Context<'_>) {
        let one = Look { count: Int::Const(1), ..self.look.clone() };
        one.needs(needs, 1, ctx);
    }

    pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Self> {
        let args = b.args(call);
        let look = Look::build(call, args.or("count", Int::Const(1))?, b)?;
        let names: Vec<Arc<str>> = args.get("item")?;
        let everywhere = || Sites::Const(Arc::new(b.equipment.sites_where(look.kind, |_| true)));
        Ok(Self {
            pieces: names.iter().map(|n| component(n, call, b)).collect::<Result<_>>()?,
            sites: args.get::<Option<Sites>>("region")?.unwrap_or_else(everywhere),
            any_order: args.or("randPiecOrder", false)?,
            look,
        })
    }
}

/// `(place Random ... where)`: pieces to stack on one site in an order picked by chance.
#[derive(Clone, Debug)]
pub(super) struct Shuffle {
    pieces: Vec<(i32, Int)>,
    site: Int,
    look: Look,
}

impl Shuffle {
    pub(super) fn apply(&self, ctx: &mut Context<'_>) {
        let site = self.site.eval(ctx);
        let mut pieces = vec![];
        for (what, count) in &self.pieces {
            let count = usize::try_from(count.eval(ctx)).unwrap_or(0);
            if !ctx.budget.keep(count) {
                return;
            }
            pieces.extend(std::iter::repeat_n(*what, count));
        }
        let seen = self.look.eval(ctx);
        while !pieces.is_empty() && ctx.budget.spend(1 + pieces.len() as u32 / 1024) {
            let pick = ctx.chance.below(pieces.len() as u32) as usize;
            seen.put(pieces.remove(pick), site, true, ctx);
        }
    }

    pub(super) fn needs(&self, needs: &mut Needs, ctx: &mut Context<'_>) {
        self.look.needs(needs, 0, ctx);
    }

    pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Self> {
        let args = b.args(call);
        let named: Vec<(Arc<str>, Int)> = if args.has("items") {
            let item =
                |item| -> Result<_> { Ok((b.args(item).get("item")?, b.args(item).get("count")?)) };
            call.arg("items").calls().map(item).collect::<Result<_>>()?
        } else {
            let names: Vec<Arc<str>> = args.get("pieces")?;
            let mut counts = args.get::<Vec<Int>>("count")?.into_iter();
            names.into_iter().map(|n| (n, counts.next().unwrap_or(Int::Const(1)))).collect()
        };
        // Names that no component has are left out.
        let known = |(name, count): (Arc<str>, Int)| {
            let found = b.equipment.components_where(|piece| *piece.name == *name);
            Some((*found.first()?, count))
        };
        Ok(Self {
            pieces: named.into_iter().filter_map(known).collect(),
            site: args.get("where")?,
            look: Look::build(call, Int::Const(1), b)?,
        })
    }
}

/// Gives the players dominoes picked by chance, one after the other.
pub(super) fn deal(count: i32, ctx: &mut Context<'_>) {
    let hands = ctx.game.equipment.containers.iter();
    let hands = hands.filter(|container| container.kind == ContainerKind::Hand);
    let hands: Vec<i32> = hands.map(|hand| hand.first_site as i32).collect();
    let components = ctx.game.equipment.components.len();
    let mut dominoes: Vec<i32> = (1..components as i32).collect();
    if hands.is_empty() || hands.len() as i32 != ctx.players() {
        return;
    }
    let count = usize::try_from(count).unwrap_or(0);
    if components < count.saturating_mul(hands.len()) || dominoes.len() < count.saturating_mul(2) {
        return ctx.budget.fail("There are fewer dominoes than the players have to get");
    }
    // Java deals for two, whatever the number of players.
    for dealt in 0..count * 2 {
        let pick = ctx.chance.below(dominoes.len() as u32) as usize;
        let site = hands[dealt % hands.len()] + (dealt / hands.len()) as i32;
        let seen = Seen { kind: SiteType::Cell, count: 1, state: OFF, rotation: OFF, value: OFF };
        seen.put(dominoes.remove(pick), site, false, ctx);
    }
}
