//! Making containers and components from the items of an `(equipment ...)`.

use std::sync::Arc;

use super::component::{Card, Component, ComponentKind, TilePath, Turn};
use super::container::{Container, ContainerKind};
use super::{Equipment, call, charge, invalid, list, number, numbers, unsupported, whole};
use crate::board::{Board, strip};
use crate::budget::Budget;
use crate::direction::{Direction, Facing};
use crate::error::Error;
use crate::game::Flags;
use crate::language::{Arg, Call};
use crate::order::by_number;
use crate::rules::Role;
use crate::site::SiteType;

/// Most players, and so most owners, that a game may have.
const MAX_PLAYERS: i32 = 16;

/// Most sites in a hand, deck or set of dice, and most faces on a die or cards in a suit.
const MAX_COUNT: i32 = 1000;

/// Most kinds of component.
const MAX_COMPONENTS: usize = 4000;

const CARD_FACES: [&str; 14] = [
    "Joker", "Ace", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine", "Ten", "Jack",
    "Queen", "King",
];

fn role(item: &Call, usual: Role) -> Role {
    match item.arg("role") {
        Arg::Word(word) => Role::from_name(word.name).unwrap_or(usual),
        _ => usual,
    }
}

fn count(value: i32) -> Result<usize, Error> {
    if !(0..=MAX_COUNT).contains(&value) {
        return Err(invalid(format!("A count of {value} is out of range")));
    }
    Ok(value as usize)
}

/// How many players a game or a match has.
pub(crate) fn player_count(game: &Call) -> Result<i32, Error> {
    players(game).map(|(count, _)| count)
}

/// How many players, and the way each one's pieces face.
fn players(game: &Call) -> Result<(i32, Vec<Option<Facing>>), Error> {
    let Some(players) = call(game, "players") else { return Ok((2, vec![])) };
    let listed = list(players, "players");
    let total = match players.arg("numPlayers") {
        Arg::Missing => i32::try_from(listed.len()).unwrap_or(i32::MAX),
        arg => whole(arg)?,
    };
    if !(0..=MAX_PLAYERS).contains(&total) {
        return Err(invalid(format!("A game cannot have {total} players")));
    }
    let facings = listed.iter().map(|player| match player {
        Arg::Call(player) => facing(player),
        _ => None,
    });
    Ok((total, facings.collect()))
}

fn facing(item: &Call) -> Option<Facing> {
    match item.arg("dirn") {
        Arg::Word(word) => Direction::from_name(word.name).and_then(Facing::new),
        _ => None,
    }
}

/// Where an item comes in the order Java makes them.
fn rank(item: &Call) -> u8 {
    match item.class.name {
        "game.equipment.container.other.Hand" | "game.equipment.container.other.Deck" => 1,
        "game.equipment.container.other.Dice" => 2,
        "game.equipment.other.Hints" => 3,
        "game.equipment.other.Regions" => 4,
        "game.equipment.other.Map" => 5,
        "game.equipment.other.Dominoes" => 6,
        name if name.starts_with("game.equipment.container.board.") => 0,
        _ => 7,
    }
}

/// A container before its sites are laid out.
struct Holder {
    name: String,
    role: Role,
    kind: ContainerKind,
    /// The number of places asked for.
    places: usize,
}

struct Making<'a> {
    players: i32,
    budget: &'a Budget,
    holders: Vec<Holder>,
    components: Vec<Component>,
    cards: usize,
    dice: usize,
}

impl Making<'_> {
    fn add(&mut self, component: Component) -> Result<(), Error> {
        charge(self.budget, 1)?;
        if self.components.len() >= MAX_COMPONENTS {
            return Err(invalid("The game has too many kinds of components"));
        }
        self.components.push(component);
        Ok(())
    }

    /// A hand, or one for each player.
    fn hand(&mut self, item: &Call) -> Result<(), Error> {
        let places = count(number(item, "size", 1)?)?;
        let roles = match role(item, Role::Neutral) {
            Role::Each => (1..=self.players).map(Role::Number).collect(),
            role => vec![role],
        };
        for role in roles {
            let name = format!("Hand{}", name_number(role).unwrap_or(-1));
            self.holders.push(Holder { name, role, kind: ContainerKind::Hand, places });
        }
        Ok(())
    }

    fn deck(&mut self, item: &Call) -> Result<(), Error> {
        let role = one_role(item)?;
        let name = name_number(role).map_or_else(String::new, |owner| format!("Deck{owner}"));
        self.holders.push(Holder { name, role, kind: ContainerKind::Deck, places: 1 });

        let written = list(item, "cards");
        let ranks: Vec<(Card, i32)> = if written.is_empty() {
            let cards = count(number(item, "cardsBySuit", 13)?)?;
            (1..=cards).map(usual_card).collect::<Result<_, _>>()?
        } else {
            written.iter().map(written_card).collect::<Result<_, _>>()?
        };
        let bias = |card: &Arg| card.call().map_or(Ok(-1), |card| number(card, "biased", -1));
        let bias: Vec<i32> = written.iter().map(bias).collect::<Result<_, _>>()?;
        for suit in 1..=number(item, "suits", 4)? {
            for &(card, value) in &ranks {
                self.cards += 1;
                self.add(Component {
                    name: format!("Card{}", self.cards),
                    kind: ComponentKind::Card(Card { suit, ..card }),
                    role,
                    value,
                    bias: (!bias.is_empty()).then(|| bias.clone()),
                    ..plain()
                })?;
            }
        }
        Ok(())
    }

    /// Dice. A second `(dice ...)` joins the first, which then takes its name, role and faces.
    fn dice(&mut self, item: &Call) -> Result<(), Error> {
        let places = count(number(item, "num", 1)?)?;
        let role = one_role(item)?;
        let faces = numbers(item, "faces")?;
        let by_die: Vec<Vec<i32>> = list(item, "facesByDie")
            .iter()
            .map(|die| match die {
                Arg::List(faces) => faces.iter().map(whole).collect(),
                _ => Err(invalid("Expected the faces of a die")),
            })
            .collect::<Result<_, _>>()?;
        let default = faces.as_ref().map(Vec::len).or_else(|| by_die.first().map(Vec::len));
        let default = i32::try_from(default.unwrap_or(6)).unwrap_or(i32::MAX);
        let sides = number(item, "d", default)?;
        count(sides)?;
        let from = number(item, "from", 1)?;
        let bias = numbers(item, "biased")?;
        for die in 0..places {
            charge(self.budget, sides as usize + 1)?;
            let shown = match &faces {
                _ if !by_die.is_empty() => {
                    let found = by_die.get(die).cloned();
                    found.ok_or_else(|| invalid("There are fewer lists of faces than dice"))?
                }
                Some(faces) => faces.clone(),
                None => (0..sides).map(|face| from.wrapping_add(face)).collect(),
            };
            self.dice += 1;
            self.add(Component {
                name: format!("Die{}", self.dice),
                kind: ComponentKind::Die { faces: shown, count: sides },
                role,
                bias: bias.clone(),
                ..plain()
            })?;
        }
        let name = name_number(role).map_or_else(String::new, |owner| format!("Dice{owner}"));
        let kind = ContainerKind::Dice { faces: sides };
        let merged = self
            .holders
            .iter_mut()
            .find(|holder| matches!(holder.kind, ContainerKind::Dice { .. }));
        match merged {
            Some(holder) => {
                let places = count((holder.places + places) as i32)?;
                *holder = Holder { name, role, kind, places };
            }
            None => self.holders.push(Holder { name, role, kind, places }),
        }
        Ok(())
    }

    fn dominoes(&mut self, item: &Call) -> Result<(), Error> {
        use Turn::{F, L, R};
        let most = number(item, "upTo", 6)?;
        if !(0..=20).contains(&most) {
            return Err(invalid("Dominoes cannot have that many pips"));
        }
        for low in 0..=most {
            for high in low..=most {
                let name = format!("Domino{low}{high}");
                self.add(Component {
                    short_name: Some(without_number(&name)),
                    name,
                    kind: ComponentKind::Domino(low, high),
                    role: Role::Shared,
                    value: low,
                    walks: Some(vec![vec![F, R, F, R, F, L, F, L, F, R, F, R, F]]),
                    ..plain()
                })?;
            }
        }
        Ok(())
    }

    /// A piece or tile, or one for each player.
    fn piece(&mut self, item: &Call) -> Result<(), Error> {
        let tile = match item.class.name {
            "game.equipment.component.Piece" => false,
            "game.equipment.component.tile.Tile" => true,
            _ => return Err(unsupported(item)),
        };
        let Arg::Text(name) = item.arg("name") else {
            return Err(invalid("A piece needs a name"));
        };
        let flips = match call(item, "flips") {
            Some(flips) => Some((number(flips, "flipA", 0)?, number(flips, "flipB", 0)?)),
            None => None,
        };
        let (kind, walks) = if tile { tile_shape(item)? } else { Default::default() };
        let component = Component {
            name: name.clone(),
            short_name: Some(without_number(name)),
            kind,
            facing: facing(item),
            walks,
            flips,
            moves: call(item, "generator").cloned(),
            max_state: number(item, "maxState", -1)?,
            max_count: number(item, "maxCount", -1)?,
            max_value: number(item, "maxValue", -1)?,
            ..plain()
        };
        match role(item, if tile { Role::Shared } else { Role::Each }) {
            Role::Each => {
                for player in 1..=self.players {
                    self.add(Component { role: Role::Number(player), ..component.clone() })?;
                }
                Ok(())
            }
            role => self.add(Component { role, ..component }),
        }
    }
}

/// The card at a place in a suit, counted from the ace, and its value.
fn usual_card(place: usize) -> Result<(Card, i32), Error> {
    let face = CARD_FACES.get(place).copied();
    let face = face.ok_or_else(|| invalid("A suit has at most 13 cards"))?;
    let value = place as i32;
    Ok((Card { rank: value, trump_rank: value, trump_value: value, suit: 0, face }, value))
}

/// A card as `(card ...)` describes it, and its value.
fn written_card(card: &Arg) -> Result<(Card, i32), Error> {
    let card = card.call().ok_or_else(|| invalid("Expected a card"))?;
    let face = match card.arg("type") {
        Arg::Word(word) => CARD_FACES.iter().find(|face| **face == word.name),
        _ => None,
    };
    let rank = number(card, "rank", 0)?;
    let value = number(card, "value", 0)?;
    let card = Card {
        rank,
        trump_rank: number(card, "trumpRank", rank)?,
        trump_value: number(card, "trumpValue", value)?,
        suit: 0,
        face: face.copied().ok_or_else(|| invalid("A card needs a type"))?,
    };
    Ok((card, value))
}

/// A component with nothing said about it.
fn plain() -> Component {
    Component { value: -1, max_state: -1, max_count: -1, max_value: -1, ..Component::default() }
}

/// The role of a deck or of dice. Java fails if every player should get one.
fn one_role(item: &Call) -> Result<Role, Error> {
    match role(item, Role::Shared) {
        Role::Each => Err(invalid("Only a hand can be given to each player")),
        role => Ok(role),
    }
}

/// What an empty site holds. For Java it is a disc of nobody, and some rules find it by its name.
fn nothing() -> Component {
    let name = "Disc".to_owned();
    Component { short_name: Some(name.clone()), name, ..plain() }
}

/// What a player has in a game without pieces, such as one of drawing lines.
fn ball(player: i32) -> Component {
    let (name, short_name) = (format!("Ball{player}"), Some("Ball".to_owned()));
    Component { name, short_name, role: Role::Number(player), ..plain() }
}

/// The number that Java puts in the name of a container for a role. It names one for some other role
/// before it knows the owner.
fn name_number(role: Role) -> Option<i32> {
    let known = role.owner() > 0 || matches!(role, Role::Neutral | Role::Shared);
    known.then(|| role.owner())
}

fn without_number(name: &str) -> String {
    let kept = name.trim_end_matches(|c: char| c.is_ascii_digit());
    if kept.is_empty() { name.to_owned() } else { kept.to_owned() }
}

type Shape = (ComponentKind, Option<Vec<Vec<Turn>>>);

fn tile_shape(item: &Call) -> Result<Shape, Error> {
    let turns = |arg: &Arg| match arg {
        Arg::List(turns) => turns
            .iter()
            .map(|turn| match turn {
                Arg::Word(word) if word.name == "F" => Ok(Turn::F),
                Arg::Word(word) if word.name == "L" => Ok(Turn::L),
                Arg::Word(word) if word.name == "R" => Ok(Turn::R),
                _ => Err(invalid("A walk is made of F, L and R")),
            })
            .collect::<Result<Vec<_>, _>>(),
        _ => Err(invalid("A walk is a list of turns")),
    };
    let walks = match (item.arg("walk"), item.arg("walks")) {
        (Arg::Missing, Arg::Missing) => None,
        (Arg::Missing, Arg::List(all)) => Some(all.iter().map(turns).collect::<Result<_, _>>()?),
        (one, _) => Some(vec![turns(one)?]),
    };
    let slots = numbers(item, "slots")?;
    let per_side = match item.arg("slotsPerSide") {
        Arg::Missing => None,
        arg => Some(whole(arg)?),
    };
    let mut paths = None;
    if let Arg::List(written) = item.arg("paths") {
        let path = |arg: &Arg| match arg {
            Arg::Call(path) => Ok(TilePath {
                from: number(path, "from", 0)?,
                from_slot: number(path, "slotsFrom", 0)?,
                to: number(path, "to", 0)?,
                to_slot: number(path, "slotsTo", 0)?,
                colour: number(path, "colour", 0)?,
            }),
            _ => Err(invalid("Expected a path")),
        };
        paths = Some(written.iter().map(path).collect::<Result<_, _>>()?);
    }
    let kind = ComponentKind::Tile {
        sides: number(item, "numSides", -1)?,
        slots_per_side: per_side.or_else(|| slots.is_none().then_some(1)),
        slots,
        paths,
    };
    Ok((kind, walks))
}

/// Whether the player fills in numbers instead of moving pieces.
fn is_number_puzzle(game: &Call) -> bool {
    let mut found = false;
    game.visit(&mut |inner| {
        let name = inner.class.name;
        found |= name.contains(".deductionPuzzle.")
            || name == "game.rules.play.moves.nonDecision.effect.Satisfy"
            || name == "game.functions.region.sites.simple.SitesHint";
    });
    found
}

pub(super) fn build(game: &Call, budget: &Budget) -> Result<Equipment, Error> {
    let (players, facings) = players(game)?;
    let equipment = call(game, "equipment").ok_or_else(|| invalid("The game has no equipment"))?;
    let items: Vec<&Call> = list(equipment, "items")
        .iter()
        .filter_map(|item| match item {
            Arg::Call(item) => Some(item),
            _ => None,
        })
        .collect();
    charge(budget, items.len() + 1)?;
    let items = by_number(items, |item| rank(item).into());

    let mut making =
        Making { players, budget, holders: vec![], components: vec![nothing()], cards: 0, dice: 0 };
    let mut board = None;
    let (mut regions, mut maps, mut hints) = (vec![], vec![], vec![]);
    for item in items {
        let made = match rank(item) {
            0 if board.is_none() => {
                let layers = Flags::of_game(game).has(Flags::THREE_DIMENSIONS);
                Board::build(item, layers, budget).map(|made| board = Some(made))
            }
            0 => Err(invalid("The game has two boards")),
            1 if item.class.name.ends_with(".Deck") => making.deck(item),
            1 => making.hand(item),
            2 => making.dice(item),
            3 => {
                // The board shows them, whether a rule reads them or not.
                ["label", "records", "type"].iter().for_each(|name| item.pass_over(name));
                hints.push(item.clone());
                Ok(())
            }
            4 => {
                regions.push(item.clone());
                Ok(())
            }
            5 => {
                maps.push(item.clone());
                Ok(())
            }
            6 => making.dominoes(item),
            _ => making.piece(item),
        };
        made.map_err(|error| error.within(item.span))?;
    }
    let board = board.ok_or_else(|| invalid("The game has no board"))?;

    let mut components = making.components;
    if is_number_puzzle(game) {
        // Its numbers are not pieces once the game has been made.
        components.truncate(1);
    } else if components.len() == 1 {
        components.extend((1..=players).map(ball));
    }
    finish(&mut components, &board, players, &facings)?;
    let containers = lay_out(making.holders, &board, players, budget)?;
    let (container_of, offset) = sites(&containers, &board, budget)?;
    Ok(Equipment {
        board: Arc::new(board),
        containers,
        components,
        players,
        regions,
        maps,
        hints,
        container_of,
        offset,
    })
}

/// The number of the player who owns something with a role.
fn owner(role: Role, players: i32) -> i32 {
    match role {
        Role::Shared | Role::All => players + 1,
        role => role.owner(),
    }
}

/// Owners, tile shapes, the numbers added to names, and the way pieces face.
fn finish(
    components: &mut [Component],
    board: &Board,
    players: i32,
    facings: &[Option<Facing>],
) -> Result<(), Error> {
    for component in components.iter_mut().skip(1) {
        component.owner = owner(component.role, players);
        if let ComponentKind::Tile { sides, .. } = &mut component.kind
            && *sides == -1
        {
            let cell = board.topology.cells.first();
            let cell = cell.ok_or_else(|| invalid("A tile needs a board with cells"))?;
            *sides = i32::try_from(cell.edges.len()).unwrap_or(-1);
        }
        let named = component.name.contains("Domino") || component.name.contains("Die");
        // Shared and everyone count as 0 here, unlike in `owner`.
        let number = component.role.owner();
        let neutral = component.role == Role::Neutral;
        if !named && (neutral || players != 1 && number > 0) {
            component.name = format!("{}{number}", component.name);
        }
    }
    for (player, facing) in (1..).zip(facings) {
        let Some(facing) = facing else { continue };
        for component in components.iter_mut().skip(1).filter(|c| c.owner == player) {
            component.facing = Some(*facing);
        }
    }
    Ok(())
}

/// Numbers the sites of every container.
fn lay_out(
    holders: Vec<Holder>,
    board: &Board,
    players: i32,
    budget: &Budget,
) -> Result<Vec<Container>, Error> {
    let default = board.topology.elements(board.default_site).len();
    let mut containers = vec![Container {
        name: "Board".to_owned(),
        kind: ContainerKind::Board,
        owner: 0,
        role: Role::Neutral,
        first_site: 0,
        sites: default,
        default_site: board.default_site,
        cells: vec![],
    }];
    let mut next = default.max(board.topology.cells.len());
    let sides = board.sides_per_cell().unwrap_or(4);
    for holder in holders {
        let places = i32::try_from(holder.places).unwrap_or(MAX_COUNT);
        let mut cells = strip(sides, places, budget)?;
        // A hand has the places asked for. Dice and decks keep every tile of the strip.
        if holder.kind == ContainerKind::Hand {
            if cells.len() < holder.places {
                return Err(invalid("A hand cannot be laid out"));
            }
            cells.truncate(holder.places);
        }
        let sites = cells.len();
        containers.push(Container {
            name: holder.name,
            kind: holder.kind,
            owner: owner(holder.role, players),
            role: holder.role,
            first_site: next,
            sites,
            default_site: SiteType::Cell,
            cells,
        });
        next += sites;
    }
    Ok(containers)
}

/// For every site number, its container and its place in it.
fn sites(
    containers: &[Container],
    board: &Board,
    budget: &Budget,
) -> Result<(Vec<u32>, Vec<u32>), Error> {
    // Java gives the board room for its cells even when pieces go elsewhere.
    let room = board.topology.elements(board.default_site).len().max(board.topology.cells.len());
    let extent = room + containers.iter().skip(1).map(|c| c.sites).sum::<usize>();
    charge(budget, extent)?;
    let (mut container_of, mut offset) = (vec![0; extent], vec![0; extent]);
    for (site, offset) in offset.iter_mut().enumerate().take(room) {
        *offset = site as u32;
    }
    for (number, container) in containers.iter().enumerate().skip(1) {
        for place in 0..container.sites {
            let site = container.first_site + place;
            if let (Some(of), Some(at)) = (container_of.get_mut(site), offset.get_mut(site)) {
                *of = number as u32;
                *at = place as u32;
            }
        }
    }
    Ok((container_of, offset))
}
