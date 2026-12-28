//! Sets of sites that depend on the board and the other equipment.

use std::sync::Arc;

use super::Sites;
use crate::board::{Line, property};
use crate::direction::Direction;
use crate::equipment::{Container, ContainerKind};
use crate::language::{Arg, Call};
use crate::region::Region;
use crate::rules::named::{Lookup, is_coordinate};
use crate::rules::{Args, Builder, Context, Int, Result, Role};
use crate::site::{OFF, SiteType};

/// A set of sites that depends on the equipment and on a number or player.
#[derive(Clone, Debug)]
pub enum Table {
    /// The row, column, layer or phase with this number. If a rule asks for layers, rows and columns
    /// go by the ground, and sites above that fall between them are in none.
    Line(Line, SiteType, Int),
    /// The side of the board that a player faces from.
    Side(SiteType, Int),
    /// All sites of a player's hand.
    Hand(Option<Int>),
    /// Regions that the equipment names.
    Named(Lookup),
}

impl Table {
    pub(super) fn eval(&self, ctx: &mut Context<'_>) -> Region {
        match self {
            Self::Line(line, kind, index) => {
                let lines = ctx.board().lines(*kind, *line);
                let index = usize::try_from(index.eval(ctx)).ok();
                index.map_or_else(Region::new, |index| lines.get(index).iter().copied().collect())
            }
            Self::Side(kind, player) => {
                let player = usize::try_from(player.eval(ctx)).ok();
                let facing = player.and_then(|player| *ctx.game.facing.get(player)?);
                facing.map_or_else(Region::new, |facing| side(facing, *kind, ctx))
            }
            Self::Hand(player) => {
                let player = player.as_ref().map(|player| player.eval(ctx).max(OFF));
                let player = player.map(|player| if player == 0 { OFF } else { player });
                hand(player, ctx).map_or_else(Region::new, |hand| hand.numbers().collect())
            }
            Self::Named(lookup) => lookup.eval(ctx),
        }
    }

    pub(super) fn contains(&self, site: i32, ctx: &mut Context<'_>) -> bool {
        match self {
            Self::Named(lookup) => lookup.contains(site, ctx),
            _ => self.eval(ctx).contains(site),
        }
    }
}

fn side(facing: Direction, kind: SiteType, ctx: &Context<'_>) -> Region {
    let flag = side_flag(facing);
    ctx.game.equipment.sites_where(kind, |site| site.properties & flag != 0)
}

/// Boards have eight sides. For Java the directions in between have none.
fn side_flag(direction: Direction) -> u64 {
    match direction {
        Direction::N => property::SIDE_N,
        Direction::E => property::SIDE_E,
        Direction::S => property::SIDE_S,
        Direction::W => property::SIDE_W,
        Direction::NE => property::SIDE_NE,
        Direction::SE => property::SIDE_SE,
        Direction::SW => property::SIDE_SW,
        Direction::NW => property::SIDE_NW,
        _ => 0,
    }
}

/// The first hand of a player, or the first hand of all.
fn hand<'a>(player: Option<i32>, ctx: &Context<'a>) -> Option<&'a Container> {
    let mut containers = ctx.game.equipment.containers.iter();
    let hands = |container: &&Container| container.kind != ContainerKind::Board;
    containers.find(|c| hands(c) && player.is_none_or(|player| c.owner == player))
}

impl Context<'_> {
    /// A site of a player's first hand, counted from the start of the hand.
    pub(in crate::rules) fn hand_site(&self, player: i32, index: i32) -> i32 {
        hand(Some(player), self).map_or(OFF, |hand| hand.first_site as i32 + index)
    }
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Option<Sites>> {
    if call.path() != "functions.region.sites.Sites" {
        return Ok(None);
    }
    let args = b.args(call);
    let fixed = |sites: Region| Ok(Some(Sites::Const(Arc::new(sites))));
    let word = call.word();
    if args.has("coords") {
        let names: Vec<Arc<str>> = args.get("coords")?;
        let kind = args.kind("elementType")?;
        return fixed(
            names.iter().filter_map(|name| b.equipment.site_called(kind, name)).collect(),
        );
    }
    let line = |line| -> Result<Table> {
        Ok(Table::Line(line, args.kind("elementType")?, args.or("index", Int::Const(OFF))?))
    };
    let table = match word {
        // `(sites)` is the sites in the context.
        "" if call.args.iter().all(|arg| *arg == Arg::Missing) => return Ok(None),
        "Row" => line(Line::Rows)?,
        "Column" => line(Line::Columns)?,
        "Layer" => line(Line::Layers)?,
        "Phase" => line(Line::Phases)?,
        "Side" => match side_of(args, b)? {
            Ok(sites) => return fixed(sites),
            Err(table) => table,
        },
        "Hand" => {
            args.pass_over(&["elementType", "moves", "name"]);
            let everyone = args.get::<Option<Role>>("role").is_ok_and(|r| r == Some(Role::Shared));
            match args.any(&["pid", "role"])? {
                // Without a player Java finds no hand, not even the shared one.
                None => return fixed(Region::new()),
                Some(player) => Table::Hand((!everyone).then_some(player)),
            }
        }
        "" if call.has_parameter("player") => {
            args.pass_over(&["siteType"]);
            let name: Option<Arc<str>> = args.get("name")?;
            match name.filter(|name| is_coordinate(name)) {
                Some(name) => {
                    let kind = args.kind("siteType")?;
                    return fixed(b.equipment.site_called(kind, &name).into_iter().collect());
                }
                None => Table::Named(Lookup::build(args)?),
            }
        }
        _ => {
            let kind = if call.has_parameter("elementType") {
                args.kind("elementType")?
            } else {
                b.equipment.default_site()
            };
            let wanted = match word {
                "Board" => return fixed(Region::first(b.equipment.sites(kind).len())),
                "Bottom" => property::BOTTOM,
                "Top" => property::TOP,
                "Left" => property::LEFT,
                "Right" => property::RIGHT,
                "Outer" => property::OUTER,
                "Inner" => property::INNER,
                "Perimeter" => property::PERIMETER,
                "Corners" => property::CORNER,
                "Centre" => property::CENTRE,
                _ => return Ok(None),
            };
            return fixed(b.equipment.sites_where(kind, |site| site.properties & wanted != 0));
        }
    };
    Ok(Some(Sites::Table(table.into())))
}

/// A side given by its direction never changes. One given by a player depends on where the player
/// faces.
fn side_of(args: Args<'_>, b: &Builder<'_>) -> Result<std::result::Result<Region, Table>> {
    let kind = match args.kind("elementType")? {
        SiteType::Cell => SiteType::Cell,
        _ => SiteType::Vertex,
    };
    let part = |flag: u64| b.equipment.sites_where(kind, |site| site.properties & flag != 0);
    if let Some(direction) = args.get::<Option<Direction>>("direction")? {
        return Ok(Ok(part(side_flag(direction))));
    }
    if args.get::<Option<Role>>("role").is_ok_and(|role| role == Some(Role::Shared)) {
        return Ok(Ok(part(property::OUTER)));
    }
    match args.any(&["player", "role"])? {
        Some(player) => Ok(Err(Table::Side(kind, player))),
        None => Ok(Ok(Region::new())),
    }
}
