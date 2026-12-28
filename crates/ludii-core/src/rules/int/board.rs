//! Numbers that depend on the board and the other equipment.

use std::sync::Arc;

use super::Int;
use crate::board::{Line, property};
use crate::language::Call;
use crate::region::Region;
use crate::rules::census::{self, Census};
use crate::rules::{Builder, Context, Numbers, Result, Role, Sites};
use crate::site::{OFF, SiteType};

/// A number that depends on the equipment.
#[derive(Clone, Debug)]
pub enum Lookup {
    /// The row, column, layer or phase of a site.
    Of(Line, SiteType, Int),
    /// The first site in a row and column.
    At(SiteType, Int, Int),
    /// What it costs to be on some sites.
    Cost(SiteType, Sites),
    /// One number of a list, by its place in the list.
    Pick(Numbers, Int),
    /// A site of a player's hand.
    Hand(Int, Int),
    /// The number that a map leads to.
    Map(Option<Arc<str>>, Int),
    /// The first component of a player with this in its name.
    Component(Named, Int),
    /// How many sites there are.
    Size(Sites),
    /// How many sites there are in the container with this number.
    Container(Int),
    /// How long a list is.
    Length(Numbers),
    /// How often a number is in a list.
    Repeats(Int, Numbers),
    /// How many pieces there are.
    Pieces(Census),
    /// The dominoes that are left.
    Dominoes,
    /// What a player's dice add up to.
    Dice(Int),
}

impl Lookup {
    pub(super) fn eval(&self, ctx: &mut Context<'_>) -> i32 {
        match self {
            Self::Of(line, kind, site) => {
                let number = site.eval(ctx);
                let site = usize::try_from(number).ok();
                let site = site.and_then(|site| ctx.game.equipment.sites(*kind).get(site));
                let given = ctx.play.phase(*kind, number).filter(|_| *line == Line::Phases);
                site.map_or(OFF, |site| given.unwrap_or_else(|| site.line(*line)))
            }
            Self::At(kind, row, column) => {
                let at = (row.eval(ctx), column.eval(ctx));
                let sites = ctx.game.equipment.sites(*kind);
                let found = sites.iter().position(|site| (site.row, site.column) == at);
                found.map_or(OFF, |site| site as i32)
            }
            Self::Cost(kind, sites) => {
                let sites = sites.eval(ctx);
                sites.iter().fold(0, |sum, site| sum.wrapping_add(ctx.play.cost(*kind, site)))
            }
            Self::Pick(numbers, index) => {
                let numbers = numbers.eval(ctx);
                let index = usize::try_from(index.eval(ctx)).ok();
                index.and_then(|index| numbers.get(index)).copied().unwrap_or(OFF)
            }
            Self::Hand(player, index) => {
                let (player, index) = (player.eval(ctx), index.eval(ctx));
                ctx.hand_site(player, index)
            }
            Self::Map(name, key) => {
                let key = key.eval(ctx);
                ctx.look_up(name.as_deref(), key)
            }
            Self::Component(named, owner) => {
                let owner = owner.eval(ctx);
                named.owned_by(owner)
            }
            Self::Container(number) => {
                let number = usize::try_from(number.eval(ctx)).ok();
                let held = number.and_then(|number| ctx.game.equipment.containers.get(number));
                held.map_or(0, |held| held.sites as i32)
            }
            Self::Size(sites) => sites.eval(ctx).len() as i32,
            Self::Length(numbers) => numbers.eval(ctx).len() as i32,
            Self::Repeats(number, numbers) => {
                let number = number.eval(ctx);
                numbers.eval(ctx).into_iter().filter(|&other| other == number).count() as i32
            }
            Self::Pieces(census) => census.count(ctx),
            Self::Dominoes => ctx.play.state.memory.dominoes.len() as i32,
            Self::Dice(player) => {
                let player = player.eval(ctx);
                let game = ctx.game;
                let owned = |&hand: &usize| game.equipment.containers[hand].owner == player;
                let hand = game.dice.containers.iter().position(owned);
                hand.and_then(|hand| ctx.play.state.dice.sum.get(hand)).copied().unwrap_or(0)
            }
        }
    }
}

impl Lookup {
    /// Whether it asks only about the board or a map, and for a fixed place.
    pub(super) fn is_fixed(&self) -> bool {
        match self {
            Self::Of(_, _, at) | Self::Map(_, at) => at.is_fixed(),
            Self::At(_, row, column) => row.is_fixed() && column.is_fixed(),
            _ => false,
        }
    }
}

/// For each owner, the first of their components that has some text in its name.
#[derive(Clone, Debug)]
pub struct Named(Arc<[i32]>);

impl Named {
    pub(super) fn new(name: &str, b: &Builder<'_>) -> Self {
        Self::among(1, name, b)
    }

    /// The same, but it can also be the component that stands for an empty site.
    pub(super) fn or_nothing(name: &str, b: &Builder<'_>) -> Self {
        Self::among(0, name, b)
    }

    fn among(lowest: usize, name: &str, b: &Builder<'_>) -> Self {
        let mut first = vec![OFF; b.players as usize + 2];
        for (component, number) in b.equipment.components.iter().zip(0..).skip(lowest) {
            let owner = usize::try_from(component.owner).ok();
            if let Some(slot) = owner.and_then(|owner| first.get_mut(owner))
                && *slot == OFF
                && component.name.contains(name)
            {
                *slot = number;
            }
        }
        Self(first.into())
    }

    /// The number of the component, or [`OFF`] if that owner has none.
    pub(super) fn owned_by(&self, owner: i32) -> i32 {
        usize::try_from(owner).ok().and_then(|owner| self.0.get(owner)).copied().unwrap_or(OFF)
    }
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Option<Int>> {
    let args = b.args(call);
    let of =
        |line| Ok::<_, crate::error::Error>(Lookup::Of(line, args.kind("type")?, args.get("of")?));
    let sites = |kind: SiteType| b.equipment.sites(kind);
    let first = |sites: Region| Int::Const(sites.iter().next().unwrap_or(OFF));
    // Java counts the lines, which on a board with layers can be fewer than the highest number.
    let lines = |line: Line, kind: SiteType| {
        Int::Const(b.equipment.board.topology.lines(kind, line).len() as i32)
    };
    let lookup = match (call.path(), call.word()) {
        ("functions.ints.board.Row", _) => of(Line::Rows)?,
        ("functions.ints.board.Column", _) => of(Line::Columns)?,
        ("functions.ints.board.Layer", _) => of(Line::Layers)?,
        ("functions.ints.board.Phase", _) => of(Line::Phases)?,
        ("functions.ints.board.CentrePoint", _) => {
            let middle = |site: &crate::board::Element| site.properties & property::CENTRE != 0;
            return Ok(Some(first(b.equipment.sites_where(args.kind("type")?, middle))));
        }
        ("functions.ints.board.Coord", _) => match args.get::<Option<Arc<str>>>("coordinate") {
            Ok(Some(name)) => {
                let site = b.equipment.site_called(args.kind("type")?, &name);
                return Ok(Some(Int::Const(site.unwrap_or(OFF))));
            }
            _ => Lookup::At(args.kind("type")?, args.get("row")?, args.get("column")?),
        },
        ("functions.ints.board.Cost", _) => {
            let sites = if args.has("in") { args.get("in")? } else { Sites::one(args.get("at")?) };
            Lookup::Cost(args.or("type", SiteType::Cell)?, sites)
        }
        ("functions.ints.board.ArrayValue", _) => {
            Lookup::Pick(args.get("array")?, args.get("index")?)
        }
        ("functions.ints.board.RegionSite", _) => {
            Lookup::Pick(Numbers::Sites(args.get("region")?), args.get("index")?)
        }
        ("functions.ints.board.HandSite", _) => {
            let player = args.one_of(&["indexPlayer", "role"])?;
            Lookup::Hand(player, args.or("site", Int::Const(0))?)
        }
        ("functions.ints.board.MapEntry", _) => {
            Lookup::Map(args.get("name")?, args.one_of(&["key", "keyRole"])?)
        }
        ("functions.ints.board.Id", _) => return identity(call, b).map(Some),
        ("functions.ints.count.Count", "Rows") => {
            return Ok(Some(lines(Line::Rows, args.kind("type")?)));
        }
        ("functions.ints.count.Count", "Columns") => {
            return Ok(Some(lines(Line::Columns, args.kind("type")?)));
        }
        // Java takes no notice of a kind of site in the next two.
        ("functions.ints.count.Count", "Cells") => {
            args.pass_over(&["type"]);
            return Ok(Some(Int::Const(sites(SiteType::Cell).len() as i32)));
        }
        ("functions.ints.count.Count", "Vertices") => {
            args.pass_over(&["type"]);
            return Ok(Some(Int::Const(sites(SiteType::Vertex).len() as i32)));
        }
        ("functions.ints.count.Count", "Sites") => {
            // Java takes no notice of these here.
            args.pass_over(&["type", "who", "what", "whats"]);
            if let Some(name) = args.get::<Option<Arc<str>>>("name")? {
                let (_, container) = b.container(&name, call)?;
                return Ok(Some(Int::Const(container.sites as i32)));
            }
            match (args.get("in")?, args.get("at")?) {
                (Some(sites), _) => Lookup::Size(sites),
                // Java takes the site for the number of a container.
                (None, Some(number)) => Lookup::Container(number),
                (None, None) => Lookup::Size(Sites::one(Int::last_to())),
            }
        }
        ("functions.ints.size.Size", "Array") => Lookup::Length(args.get("array")?),
        ("functions.ints.count.Count", "Value") => {
            Lookup::Repeats(args.get("of")?, args.get("in")?)
        }
        ("functions.ints.count.Count", "Pips") => {
            args.pass_over(&["type", "name", "in", "if"]);
            Lookup::Dice(args.any(&["role", "of"])?.unwrap_or(Int::Role(Role::Shared)))
        }
        ("functions.ints.count.Count", "Pieces") if call.has_parameter("of") => {
            match args.get::<Option<Arc<str>>>("name")? {
                Some(name) if *name == *"Bag" => Lookup::Dominoes,
                _ => Lookup::Pieces(census::build(call, b)?),
            }
        }
        _ => return Ok(None),
    };
    Ok(Some(Int::Lookup(lookup.into())))
}

/// `(id ...)`: the number of a player, a container or a component.
fn identity(call: &Call, b: &Builder<'_>) -> Result<Int> {
    let args = b.args(call);
    let role = if call.has_parameter("who") { args.get("who")? } else { None };
    let name: Option<Arc<str>> = args.get("name")?;
    Ok(match (name, role) {
        // Java answers with the player being gone through, whatever the name.
        (_, Some(Role::Player)) => Int::Role(Role::Player),
        (None, role) => Int::Role(role.unwrap_or(Role::Mover)),
        (Some(name), None) => Int::Const(b.equipment.index_of(&name).unwrap_or(OFF)),
        // Java knows no more than eight players here.
        (Some(_), Some(Role::Number(9..))) => Int::Const(OFF),
        (
            Some(name),
            Some(
                role @ (Role::Neutral
                | Role::Number(_)
                | Role::Shared
                | Role::Mover
                | Role::Next
                | Role::Prev),
            ),
        ) => Int::Lookup(Lookup::Component(Named::new(&name, b), Int::Role(role)).into()),
        (Some(_), Some(_)) => Int::Const(OFF),
    })
}
