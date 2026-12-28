//! What should be seen of a position, read from the engine and not from the drawing code.

use std::collections::{BTreeMap, HashMap, HashSet};

use ludii_app::Session;
use ludii_app::scene::Look;
use ludii_app::scene::shape::Ink;
use ludii_app::session::PlayerView;
use ludii_core::board::BoardKind;
use ludii_core::chance::Chance;
use ludii_core::equipment::{Component, ComponentKind, Container, ContainerKind};
use ludii_core::game::Game;
use ludii_core::language::Arg;
use ludii_core::play::{Effect, Move};
use ludii_core::site::SiteType;
use ludii_core::state::{Secret, State};

/// Who a scene was made for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Viewer {
    /// Everything may be seen.
    All,
    Player(usize),
    /// The device is being passed on, so nothing kept from any player may be seen.
    Nobody,
}

impl Viewer {
    /// Whose scene it is, for the end of a message.
    pub(super) fn whose(self) -> String {
        match self {
            Self::All => String::new(),
            Self::Player(player) => format!(" (for player {player})"),
            Self::Nobody => " (while the device is passed on)".into(),
        }
    }
}

/// A site: the number of its panel, its kind and its own number. Cells of a hand can have the
/// same numbers as cells of the board.
pub(super) type Site = (usize, SiteType, i32);

/// What the viewer may not know about one piece.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Hidden {
    pub(super) all: bool,
    pub(super) what: bool,
    pub(super) who: bool,
    pub(super) state: bool,
    pub(super) value: bool,
    pub(super) rotation: bool,
    pub(super) count: bool,
}

/// One piece of the position.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Piece {
    pub(super) level: usize,
    pub(super) what: usize,
    pub(super) who: i32,
    /// The local state. That of a die is the number of the face it shows, and in a deduction puzzle
    /// this is the value of the site.
    pub(super) state: i32,
    pub(super) value: i32,
    pub(super) rotation: i32,
    /// How many pieces the site counts.
    pub(super) count: i32,
    pub(super) hidden: Hidden,
}

/// A position as one viewer should see it.
pub(super) struct Position<'a> {
    pub(super) game: &'a Game,
    /// The round of a match.
    pub(super) round: usize,
    pub(super) viewer: Viewer,
    /// Whether the viewer made the last move.
    pub(super) is_own_move: bool,
    /// Whether the author wants the board to be left out.
    pub(super) board_is_hidden: bool,
    /// Whether the author wants pieces to lie on one another somewhere.
    pub(super) is_nested: bool,
    /// What the players are called, from player 1.
    pub(super) players: Vec<String>,
    /// The colours of the players, from player 1.
    pub(super) colours: Vec<Ink>,
    /// What each kind of piece is called, by its number.
    kinds: Vec<&'a str>,
    /// The pieces on every site that has some, from the lowest level up.
    pub(super) pieces: BTreeMap<Site, Vec<Piece>>,
}

impl<'a> Position<'a> {
    pub(super) fn of<C: Chance + Clone>(
        session: &'a Session<C>,
        viewer: Viewer,
        players: &[PlayerView],
    ) -> Self {
        let trial = session.trial();
        let game = session.loaded().game.game(trial);
        let (round, kinds, pieces) = (trial.round(), kinds(game), BTreeMap::new());
        let look = session.loaded().looks.get(round);
        let board_is_hidden = look.is_some_and(Look::hides_board);
        let is_nested = look.is_some_and(Look::nests_pieces);
        let last = session.last_decision().and_then(|last| usize::try_from(last.mover).ok());
        let is_own_move = last.is_some_and(|last| viewer == Viewer::Player(last));
        let mut position = Self {
            game,
            round,
            viewer,
            is_own_move,
            board_is_hidden,
            is_nested,
            players: players.iter().map(|player| player.name.clone()).collect(),
            colours: players.iter().map(|player| player.colour).collect(),
            kinds,
            pieces,
        };
        let state = &trial.play().state;
        if position.is_puzzle() {
            position.pieces = position.answers(state);
            return position;
        }
        for (panel, container) in game.equipment.containers.iter().enumerate() {
            for site in sites(game, container, None) {
                let (kind, number) = site;
                let mut pieces = position.on_site(state, panel, site);
                if matches!(container.kind, ContainerKind::Dice { .. })
                    && let Some(face) = thrown(trial.legal(), number)
                {
                    pieces.iter_mut().for_each(|die| die.state = face);
                }
                if !pieces.is_empty() {
                    position.pieces.insert((panel, kind, number), pieces);
                }
            }
        }
        position
    }

    /// Whether the game is a deduction puzzle, whose sites have values instead of pieces.
    pub(super) fn is_puzzle(&self) -> bool {
        self.game.layout.features().ranges != Default::default()
    }

    /// The sites of a deduction puzzle that have only one value left.
    fn answers(&self, state: &State) -> BTreeMap<Site, Vec<Piece>> {
        let answer = |site: Site| {
            let mut values = state.container(site.0)?.values(site.1, site.2);
            let value = values.next().filter(|_| values.next().is_none())?;
            let state = i32::try_from(value).ok()?;
            Some((site, vec![Piece { state, ..Piece::default() }]))
        };
        self.playable(0).into_iter().filter_map(answer).collect()
    }

    /// What is written on the site of a piece in a deduction puzzle.
    pub(super) fn answer(&self, piece: &Piece) -> Option<i32> {
        self.is_puzzle().then_some(piece.state)
    }

    /// The numbers that a deduction puzzle gives as clues.
    pub(super) fn clues(&self) -> impl Iterator<Item = i32> {
        let hints = self.game.equipment.hints.iter().flat_map(|hints| hints.arg("records").calls());
        hints.filter_map(|hint| match hint.arg("hint") {
            Arg::Int(number) => Some(*number),
            _ => None,
        })
    }

    fn is_domino(&self, what: usize) -> bool {
        let piece = self.game.equipment.components.get(what);
        piece.is_some_and(|piece| matches!(piece.kind, ComponentKind::Domino(..)))
    }

    /// The pieces on one site.
    fn on_site(&self, state: &State, panel: usize, (kind, site): (SiteType, i32)) -> Vec<Piece> {
        let players = self.game.layout.features().players;
        let Some(container) = state.container(panel) else { return vec![] };
        let top = usize::from(state.what(kind, site) != 0);
        let piece = |level| {
            let what = usize::try_from(state.what_at(kind, site, level)).ok()?;
            let kept = |secret| {
                let from = |player| container.is_hidden(kind, site, level, player, secret);
                match self.viewer {
                    Viewer::All => false,
                    Viewer::Player(player) => from(player),
                    Viewer::Nobody => (1..=players).any(from),
                }
            };
            (what > 0).then(|| Piece {
                level,
                what,
                who: state.who_at(kind, site, level),
                state: state.state_at(kind, site, level),
                value: state.value_at(kind, site, level),
                rotation: state.rotation_at(kind, site, level),
                // Java keeps another number there for a domino, and writes none on it.
                count: if self.is_domino(what) { 1 } else { state.count(kind, site) },
                hidden: Hidden {
                    all: kept(Secret::All),
                    what: kept(Secret::What),
                    who: kept(Secret::Who),
                    state: kept(Secret::State),
                    value: kept(Secret::Value),
                    rotation: kept(Secret::Rotation),
                    count: kept(Secret::Count),
                },
            })
        };
        (0..state.stack_size(kind, site).max(top)).filter_map(piece).collect()
    }

    /// The pieces of a site that the viewer may know of.
    pub(super) fn visible(&self, site: Site) -> impl Iterator<Item = &Piece> + Clone {
        self.pieces.get(&site).into_iter().flatten().filter(|piece| !piece.hidden.all)
    }

    /// The sites where the viewer sees a piece.
    pub(super) fn seen(&self) -> HashSet<Site> {
        self.pieces.keys().copied().filter(|&site| self.visible(site).next().is_some()).collect()
    }

    pub(super) fn component(&self, piece: &Piece) -> Option<&'a Component> {
        self.game.equipment.components.get(piece.what)
    }

    /// What a piece is called, whoever owns it.
    pub(super) fn kind(&self, piece: &Piece) -> &'a str {
        self.kinds.get(piece.what).copied().unwrap_or_default()
    }

    /// The number on the side that a die shows, if the piece is one.
    pub(super) fn face(&self, piece: &Piece) -> Option<i32> {
        let faces = self.component(piece)?.faces();
        usize::try_from(piece.state).ok().and_then(|face| faces.get(face).copied())
    }

    /// The sites of a panel that can always be touched and read out: those that the game is played
    /// on. A boardless board has no end, so none of its sites has to be there.
    pub(super) fn playable(&self, panel: usize) -> Vec<Site> {
        let board = &self.game.equipment.board;
        let Some(container) = self.game.equipment.containers.get(panel) else { return vec![] };
        if panel == 0 && board.kind == BoardKind::Boardless {
            return vec![];
        }
        let sites = sites(self.game, container, Some(board.default_site));
        sites.map(|(kind, site)| (panel, kind, site)).collect()
    }

    /// The words that name a site: its coordinates or its number.
    pub(super) fn names(&self, (panel, kind, site): Site) -> Vec<String> {
        let equipment = &self.game.equipment;
        let mut names = vec![site.to_string()];
        let first = equipment.containers.get(panel).map_or(0, |container| container.first_site);
        if panel > 0 {
            names.extend(usize::try_from(site).ok().map(|site| (site + 1 - first).to_string()));
        } else if let Some(element) = equipment.board.topology.element(kind, site) {
            names.push(element.label.to_lowercase());
            // A line is named after its ends.
            let ends = element.vertices.iter().filter(|_| kind == SiteType::Edge);
            let ends = ends.filter_map(|&end| equipment.board.topology.vertices.get(end));
            names.extend(ends.map(|end| end.label.to_lowercase()));
        }
        names
    }

    /// A piece, for a message.
    pub(super) fn describe(&self, (panel, kind, number): Site, piece: &Piece) -> String {
        let name = match self.answer(piece) {
            Some(answer) => answer.to_string(),
            None => self.component(piece).map_or("?".into(), |component| component.name.clone()),
        };
        format!("{name} on {kind:?} {number} of panel {panel}, level {}", piece.level)
    }
}

/// What the kinds of pieces are called, without the number of the owner. Pieces of one owner can
/// share the name without any number, as dominoes do, and then the number tells them apart.
fn kinds(game: &Game) -> Vec<&str> {
    let components = &game.equipment.components;
    let mut shared = HashMap::<_, Vec<Option<&str>>>::new();
    // The first one stands for an empty site.
    for component in components.iter().skip(1) {
        // A name that is still numbered without the owner, such as the Disc1 of Disc12.
        let kind = component.name.strip_suffix(&component.owner.to_string());
        let kind = kind.filter(|kind| kind.ends_with(|sign: char| sign.is_ascii_digit()));
        shared.entry((&component.short_name, component.owner)).or_default().push(kind);
    }
    let names = components.iter().map(|component| {
        let same = shared.get(&(&component.short_name, component.owner));
        let name = component.name.as_str();
        match same.map(Vec::as_slice) {
            Some([_]) | None => component.short_name.as_deref().unwrap_or(name),
            Some(same) if same.iter().all(Option::is_some) => {
                name.strip_suffix(&component.owner.to_string()).unwrap_or(name)
            }
            Some(_) => name,
        }
    });
    names.collect()
}

/// The sites of a container, or only those of one kind if it is the board.
fn sites(
    game: &Game,
    container: &Container,
    only: Option<SiteType>,
) -> impl Iterator<Item = (SiteType, i32)> {
    let board = container.kind == ContainerKind::Board;
    let kinds: &[SiteType] =
        if board { &[SiteType::Cell, SiteType::Edge, SiteType::Vertex] } else { &[SiteType::Cell] };
    let kinds = kinds.iter().filter(move |&&kind| !board || only.is_none_or(|only| only == kind));
    let (first, hand) = (container.first_site, container.sites);
    kinds.flat_map(move |&kind| {
        let elements = || game.equipment.board.topology.elements(kind).len();
        let sites = if board { 0..elements() } else { first..first + hand };
        sites.filter_map(move |site| Some((kind, i32::try_from(site).ok()?)))
    })
}

/// The face that a die shows for the coming turn. Every legal move holds the same throw.
fn thrown(legal: &[Move], die: i32) -> Option<i32> {
    legal.first()?.actions.iter().find_map(|action| match action.effect {
        Effect::RollDie { site, state } if site == die => Some(state),
        _ => None,
    })
}
