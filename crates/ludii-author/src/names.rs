//! Short names for the places, pieces, players and moves of a game, to write and to read.
//!
//! A place is its coordinate, such as `D4`. A place that has none, or shares it with another, is
//! `#12`, its number. Places of another kind than most rules of the game mean have the kind in front:
//! `cell:D4` or `point:D4`. A line of the board is `line:A1/A2` after the points at its ends, or
//! `line:7`, its number, if these do not tell it apart. It can also be written as `between:A1/B1`
//! after the two cells beside it. The words `vertex` and `edge` of the rules are read as `point` and
//! `line`. Places next to the board are `hand1:2` for the second place in the
//! hand of player 1, `hand:2` in a hand that nobody owns, `deck:1` and `dice:1`.

use ludii_app::words::Words;
use ludii_core::board::Element;
use ludii_core::equipment::{Component, Container, ContainerKind};
use ludii_core::game::Game;
use ludii_core::play::{Move, Place};
use ludii_core::site::{OFF, SiteType};
use ludii_core::spelling::nearest;

/// Names the things of one game.
#[derive(Clone, Copy, Debug)]
pub struct Names<'a> {
    /// The words that the apps use for them.
    pub words: Words<'a>,
}

impl<'a> Names<'a> {
    fn game(self) -> &'a Game {
        self.words.game
    }

    /// The name of a place.
    pub fn place(self, at: Place) -> String {
        if let Some((container, number)) = self.beside_board(at) {
            return format!("{}:{number}", container_name(container));
        }
        if at.kind == SiteType::Edge {
            return self.line(at.site).unwrap_or_else(|| format!("line:{}", at.site));
        }
        let name = self.label(at.kind, at.site);
        let name = name.map_or_else(|| format!("#{}", at.site), str::to_owned);
        match at.kind {
            kind if kind == self.game().default_site => name,
            SiteType::Cell => format!("cell:{name}"),
            _ => format!("point:{name}"),
        }
    }

    /// The coordinate of a place, if no other has the same.
    fn label(self, kind: SiteType, site: i32) -> Option<&'a str> {
        let board = &self.game().equipment.board.topology;
        let label = board.element(kind, site)?.label.as_str();
        let is_plain = !label.is_empty() && label.chars().all(|c| c.is_ascii_alphanumeric());
        (is_plain && !board.is_doubled(kind, site)).then_some(label)
    }

    /// The name of a line after its ends, if no other line has the same.
    fn line(self, site: i32) -> Option<String> {
        let board = &self.game().equipment.board.topology;
        let ends = &board.element(SiteType::Edge, site)?.vertices;
        let &[a, b] = ends.as_slice() else { return None };
        let others = board.vertices.get(a)?.edges.iter();
        let between = others.filter(|&&edge| {
            board
                .edges
                .get(edge)
                .is_some_and(|e| e.vertices.contains(&a) && e.vertices.contains(&b))
        });
        if between.count() > 1 {
            return None;
        }
        let label = |end: usize| self.label(SiteType::Vertex, i32::try_from(end).ok()?);
        let (a, b) = (label(a)?, label(b)?);
        Some(format!("line:{}/{}", a.min(b), a.max(b)))
    }

    /// Finds the only line that touches two points or two cells, by their names.
    fn find_line(self, name: &str, kind: SiteType, ends: (&str, &str)) -> Result<Place, String> {
        let board = &self.game().equipment.board.topology;
        let find = |end: &str| {
            let named = |element: &Element| element.label.eq_ignore_ascii_case(end.trim());
            let what = if kind == SiteType::Cell { "cell" } else { "point" };
            let found = board.elements(kind).iter().position(named);
            found.ok_or_else(|| format!("the board has no {what} called {end}, as in {name}"))
        };
        let (a, b) = (find(ends.0)?, find(ends.1)?);
        let touches = |element: &Element| {
            let touched = if kind == SiteType::Cell { &element.cells } else { &element.vertices };
            touched.contains(&a) && touched.contains(&b)
        };
        let mut found = board.edges.iter().enumerate().filter(|(_, line)| touches(line));
        match (found.next(), found.next()) {
            (Some((site, _)), None) => {
                let site = i32::try_from(site).map_err(|e| e.to_string())?;
                Ok(Place::new(SiteType::Edge, site))
            }
            (None, _) => Err(format!("the board has no line {name}")),
            _ => Err(format!("{name} can be several lines. Write the number: line:7")),
        }
    }

    /// The hand, deck or dice that a place is in, and its number there from 1.
    fn beside_board(self, at: Place) -> Option<(&'a Container, usize)> {
        let equipment = &self.game().equipment;
        let site = usize::try_from(at.site).ok().filter(|_| at.kind == SiteType::Cell)?;
        let container = *equipment.container_of.get(site)? as usize;
        let container = equipment.containers.get(container).filter(|_| container > 0)?;
        Some((container, site + 1 - container.first_site))
    }

    /// Finds the place with a name.
    pub fn find(self, name: &str) -> Result<Place, String> {
        let game = self.game();
        let (kind, rest) = match name.split_once(':') {
            Some((start @ ("line" | "between"), rest)) if rest.contains('/') => {
                let kind = if start == "line" { SiteType::Vertex } else { SiteType::Cell };
                return self.find_line(name, kind, rest.split_once('/').unwrap_or_default());
            }
            Some(("cell", rest)) => (SiteType::Cell, rest),
            Some(("point" | "vertex", rest)) => (SiteType::Vertex, rest),
            Some(("line" | "edge", rest)) => (SiteType::Edge, rest),
            Some((container, number)) => return self.find_beside(name, container, number),
            None => (game.default_site, name),
        };
        let board = &game.equipment.board.topology;
        let by_label = || {
            let labels =
                board.elements(kind).iter().position(|e| e.label.eq_ignore_ascii_case(rest));
            labels.and_then(|site| i32::try_from(site).ok())
        };
        let number = rest.strip_prefix('#').unwrap_or(rest).parse::<i32>().ok();
        let site = by_label().filter(|_| !rest.starts_with('#')).or(number);
        let site = site.filter(|&site| board.element(kind, site).is_some());
        site.map(|site| Place::new(kind, site)).ok_or_else(|| {
            let labels = board.elements(kind).iter().map(|element| element.label.as_str());
            let near = nearest(rest, labels).map(|near| format!(" Did you mean {near}?"));
            format!("the board has no place called {name}.{}", near.unwrap_or_default())
        })
    }

    fn find_beside(self, name: &str, container: &str, number: &str) -> Result<Place, String> {
        let containers = &self.game().equipment.containers;
        let found = containers.iter().skip(1).find(|c| container_name(c) == container);
        let missing = || {
            let known: Vec<_> = containers.iter().skip(1).map(container_name).collect();
            if known.is_empty() {
                return format!("there is nothing called {name}: this game has only a board");
            }
            format!(
                "there is nothing called {name}. Beside the board there are {}",
                known.join(", ")
            )
        };
        let found = found.ok_or_else(missing)?;
        let number = number.parse::<usize>().ok().filter(|n| (1..=found.sites).contains(n));
        let number = number.ok_or_else(|| {
            format!("{container} has {} places, so {name} does not exist", found.sites)
        })?;
        let site = i32::try_from(found.first_site + number - 1).map_err(|e| e.to_string())?;
        Ok(Place::new(SiteType::Cell, site))
    }

    /// The places of a hand or something else beside the board.
    pub fn beside(self, name: &str) -> Vec<Place> {
        let containers = self.game().equipment.containers.iter().skip(1);
        let places = containers.filter(|c| container_name(c) == name).flat_map(|c| {
            (c.first_site..c.first_site + c.sites).filter_map(|site| i32::try_from(site).ok())
        });
        places.map(|site| Place::new(SiteType::Cell, site)).collect()
    }

    /// The name of a piece, as the rules of the game call it, such as `Rook1`.
    pub fn piece(self, what: i32) -> String {
        let piece = usize::try_from(what).ok().and_then(|what| self.components().get(what));
        piece.map_or_else(|| format!("piece {what}"), |piece| piece.name.clone())
    }

    /// Every piece, die and card. The first one stands for nothing.
    pub fn components(self) -> &'a [Component] {
        &self.game().equipment.components
    }

    /// Finds a piece by its name, or by its owner and kind as in "White rook".
    pub fn find_piece(self, name: &str) -> Result<i32, String> {
        let pieces = || self.components().iter().enumerate().skip(1);
        let exact = pieces().find(|(_, piece)| piece.name.eq_ignore_ascii_case(name));
        let said = || pieces().find(|(_, p)| self.words.owned(p).eq_ignore_ascii_case(name));
        let alone = || {
            let mut same =
                pieces().filter(|(_, p)| self.words.component(p).eq_ignore_ascii_case(name));
            same.next().filter(|_| same.next().is_none())
        };
        if let Some((what, _)) = exact.or_else(said).or_else(alone) {
            return i32::try_from(what).map_err(|e| e.to_string());
        }
        let names = || pieces().map(|(_, piece)| piece.name.as_str());
        let near = nearest(name, names()).map(|near| format!(" Did you mean {near}?"));
        let known: Vec<_> = names().take(30).collect();
        Err(format!(
            "there is no piece called {name}.{} The pieces are {}",
            near.unwrap_or_default(),
            known.join(", ")
        ))
    }

    /// What a player is called.
    pub fn player(self, number: i32) -> String {
        match number {
            0 => "nobody".to_owned(),
            number => self.words.player(number),
        }
    }

    /// Finds a player by number, as in `2` or `P2`, or by name.
    pub fn find_player(self, name: &str) -> Result<i32, String> {
        let players = self.game().equipment.players;
        let number = name.strip_prefix(['P', 'p']).unwrap_or(name).parse::<i32>().ok();
        let named = || (1..=players).find(|&n| self.player(n).eq_ignore_ascii_case(name));
        number.filter(|number| (1..=players).contains(number)).or_else(named).ok_or_else(|| {
            let known = (1..=players).map(|n| format!("P{n} ({})", self.player(n)));
            format!("there is no player {name}. There are {}", known.collect::<Vec<_>>().join(", "))
        })
    }

    /// Where a move goes, such as `A1-B2`, or just `B2` if it only happens there. A move without
    /// places is `pass`, `swap` or what it does in words.
    pub fn route(self, m: &Move) -> String {
        if m.is_pass() {
            return "pass".to_owned();
        }
        if m.is_swap() {
            return "swap".to_owned();
        }
        match ends(m) {
            Some((from, to)) if from == to => self.place(from),
            Some((from, to)) => format!("{}-{}", self.place(from), self.place(to)),
            None => format!("\"{}\"", self.words.choice(m)),
        }
    }

    /// Finds the place in a move that a name stands for: a place, or a hand as a whole.
    pub fn find_end(self, name: &str) -> Result<Vec<Place>, String> {
        let whole = self.beside(name);
        if whole.is_empty() { self.find(name).map(|place| vec![place]) } else { Ok(whole) }
    }
}

/// Where the choice of a move goes from and to, without levels of a stack.
pub fn ends(m: &Move) -> Option<(Place, Place)> {
    let (from, to) = m.chosen_places()?;
    let flat = |at: Place| Place::new(at.kind, at.site);
    let (from, to) = (flat(from), flat(to));
    // Without a place to go to, a move happens where it starts.
    match (from.site, to.site) {
        (OFF, OFF) => None,
        (_, OFF) => Some((from, from)),
        (OFF, _) => Some((to, to)),
        _ => Some((from, to)),
    }
}

/// What the places of a container beside the board are called.
fn container_name(container: &Container) -> String {
    let kind = match container.kind {
        ContainerKind::Dice { .. } => return "dice".to_owned(),
        ContainerKind::Deck => return "deck".to_owned(),
        ContainerKind::Board => "board",
        ContainerKind::Hand => "hand",
    };
    if container.owner > 0 { format!("{kind}{}", container.owner) } else { kind.to_owned() }
}
