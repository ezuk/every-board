//! What the apps say about a game, in plain words.

use ludii_core::equipment::{Component, ComponentKind, Container, ContainerKind};
use ludii_core::game::Game;
use ludii_core::play::{Effect, Ending, Move, Place, Shift, Standing};
use ludii_core::site::{OFF, SiteType};

use crate::scene::{Look, Seen, Sight, Sprite, Told};

/// Names things in one game.
#[derive(Clone, Copy, Debug)]
pub struct Words<'a> {
    /// The game.
    pub game: &'a Game,
    /// How its author wants it to look, which includes the names of the players.
    pub look: &'a Look,
}

/// The digits at the end of the name of a kind of piece, without those that say who owns it.
fn number<'a>(component: &'a Component, others: &[&Component]) -> &'a str {
    let short = component.short_name.as_deref().unwrap_or(&component.name);
    let digits = |of: &'a Component| of.name.strip_prefix(short).unwrap_or("");
    let owner = component.owner.to_string();
    let told = digits(component);
    let is_owned = |other: &&Component| {
        let kind = other.name.strip_suffix(&owner);
        kind.is_some_and(|kind| kind.ends_with(|sign: char| sign.is_ascii_digit()))
    };
    if others.iter().all(is_owned) { told.strip_suffix(&owner).unwrap_or(told) } else { told }
}

/// A name written as one token, as separate words. A name of one letter stays as it is.
fn said(name: &str) -> String {
    let mut words = String::with_capacity(name.len());
    let mut after_small = false;
    for letter in name.chars() {
        if letter == '_' {
            words.push(' ');
        } else if after_small && letter.is_uppercase() {
            words.push(' ');
            words.push(letter);
        } else {
            words.push(letter);
        }
        after_small = letter.is_lowercase();
    }
    let lower = |word: &str| {
        if word.chars().count() > 1 { word.to_lowercase() } else { word.to_owned() }
    };
    words.split_whitespace().map(lower).collect::<Vec<_>>().join(" ")
}

fn capitalised(text: &str) -> String {
    let mut letters = text.chars();
    let first = letters.next().into_iter().flat_map(char::to_uppercase);
    first.chain(letters).collect()
}

impl<'a> Words<'a> {
    /// What a player is called.
    pub fn player(self, number: i32) -> String {
        self.look.players.name(number)
    }

    /// What a container is called.
    pub fn container(self, container: &Container) -> String {
        let players = self.game.layout.features().players as i32;
        let owner = Some(container.owner).filter(|owner| (1..=players).contains(owner));
        match (container.kind, owner) {
            (ContainerKind::Board, _) => "Board".to_owned(),
            (ContainerKind::Hand, Some(owner)) => {
                format!("Hand of {}", self.look.players.name(owner))
            }
            (ContainerKind::Hand, None) => "Shared pieces".to_owned(),
            (ContainerKind::Dice { .. }, _) => "Dice".to_owned(),
            (ContainerKind::Deck, _) => "Deck".to_owned(),
        }
    }

    /// The coordinate of a site, or its place in a hand.
    pub fn place(self, place: Place) -> String {
        let equipment = &self.game.equipment;
        let site = usize::try_from(place.site).unwrap_or(0);
        if let Some((container, number)) = self.in_hand(place) {
            return format!("place {number} in {}", self.within(container));
        }
        let topology = &equipment.board.topology;
        // Two places can have the same coordinate, and so can a corner and a space.
        let told = |name: String, is_doubled: bool| {
            if is_doubled { format!("{name}, site {site}") } else { name }
        };
        match (topology.element(place.kind, place.site), place.kind) {
            (Some(element), SiteType::Edge) => {
                let ends = element.vertices.iter();
                let is_doubled = |&end: &usize| topology.is_doubled(SiteType::Vertex, end as i32);
                let is_doubled = ends.clone().any(is_doubled);
                let ends = ends.map(|&end| topology.vertices[end].label.as_str());
                told(format!("line {}", ends.collect::<Vec<_>>().join(" to ")), is_doubled)
            }
            (Some(element), _) if element.label.is_empty() => format!("site {site}"),
            (Some(element), kind) => {
                let label = &element.label;
                let name = match kind {
                    kind if kind == equipment.board.default_site => label.clone(),
                    SiteType::Vertex => format!("point {label}"),
                    _ => format!("space {label}"),
                };
                told(name, topology.is_doubled(kind, place.site))
            }
            (None, _) => format!("site {site}"),
        }
    }

    /// What a kind of piece is called, as it would be said in the middle of a sentence:
    /// `DoubleKing` is "double king". Kinds that would have the same name keep their number.
    pub fn component(self, component: &Component) -> String {
        let short = said(component.short_name.as_deref().unwrap_or(&component.name));
        if let ComponentKind::Domino(low, high) = component.kind {
            return format!("{short} {low}-{high}");
        }
        let components = &self.game.equipment.components;
        let same = components.iter().filter(|other| {
            (other.owner, &other.short_name) == (component.owner, &component.short_name)
        });
        let same: Vec<&Component> = same.filter(|_| component.short_name.is_some()).collect();
        let number = if same.len() > 1 { number(component, &same) } else { "" };
        if number.is_empty() { short } else { format!("{short} {number}") }
    }

    /// The hand, deck or dice that a place is in, and its number there.
    fn in_hand(self, place: Place) -> Option<(&'a Container, usize)> {
        let equipment = &self.game.equipment;
        let site = usize::try_from(place.site).ok().filter(|_| place.kind == SiteType::Cell)?;
        let container = *equipment.container_of.get(site)? as usize;
        let container = equipment.containers.get(container).filter(|_| container > 0)?;
        Some((container, site - container.first_site + 1))
    }

    /// A container, as named inside a sentence. Players keep their capitals.
    fn within(self, container: &Container) -> String {
        let name = self.container(container);
        match container.kind {
            ContainerKind::Hand if name.starts_with("Hand") => format!("the h{}", &name[1..]),
            _ => format!("the {}", name.to_lowercase()),
        }
    }

    /// What a piece is called, as far as the viewer knows. A die comes with the number it shows.
    fn piece(self, piece: Seen) -> String {
        let kind = piece.what.and_then(|what| self.game.equipment.components.get(what));
        let Some(kind) = kind else { return "hidden piece".to_owned() };
        if !kind.is_die() {
            return self.component(kind);
        }
        let face = piece.state.and_then(|face| usize::try_from(face).ok());
        let shown = face.and_then(|face| kind.faces().get(face));
        shown.map_or_else(|| "die".to_owned(), |shown| format!("die showing {shown}"))
    }

    /// A site and what the viewer sees on it, such as "White rook on A1", with its `pieces` as they
    /// are drawn.
    pub(crate) fn site(self, sight: &Sight<'_>, at: Place, pieces: &[Sprite]) -> String {
        if sight.is_puzzle() {
            let answer = sight.answer(at).map_or_else(|| "empty".to_owned(), |v| v.to_string());
            return format!("{}, {answer}", self.place(at));
        }
        let spot = match self.in_hand(at) {
            Some((container, number)) if matches!(container.kind, ContainerKind::Dice { .. }) => {
                format!("in place {number}")
            }
            Some((container, number)) => format!("in {}, place {number}", self.within(container)),
            None => format!("on {}", self.place(at)),
        };
        let levels: Vec<(usize, Seen)> = sight.levels(at.kind, at.site).collect();
        let Some(&(_, piece)) = levels.last() else {
            return capitalised(&format!("{}, empty", self.place(at)));
        };
        let words = format!("{} {spot}{}", self.whose(piece), self.numbers(sight, piece));
        match sight.count(at.kind, at.site) {
            None => format!("{words}, number unknown"),
            Some(count) if count > 1 => format!("{words}, {count} of them"),
            Some(_) if levels.len() > 1 => {
                let below = self.below(sight, &levels, pieces);
                format!("{words}, top of a stack of {}{below}", levels.len())
            }
            Some(_) => words,
        }
    }

    /// What follows the name of a piece about its local state and value.
    fn numbers(self, sight: &Sight<'_>, piece: Seen) -> String {
        let told = [self.state(sight, piece), self.value(sight, piece)];
        told.into_iter().flatten().map(|told| format!(", {told}")).collect()
    }

    /// What there is to say about the local state of a piece.
    fn state(self, sight: &Sight<'_>, piece: Seen) -> Option<String> {
        Some(match sight.state_of(piece)? {
            Told::Usual(_) => "in its first state".to_owned(),
            Told::Other { number: 0, .. } => "no longer in its first state".to_owned(),
            Told::Other { number, .. } => format!("state {number}"),
            Told::Player(player) => format!("held by {}", self.look.players.name(player)),
            Told::Site(site) => self.tied(site),
        })
    }

    /// What there is to say about the value of a piece.
    fn value(self, sight: &Sight<'_>, piece: Seen) -> Option<String> {
        Some(match sight.value_of(piece)? {
            Told::Usual(value) | Told::Other { number: value, .. } => format!("value {value}"),
            Told::Player(player) => format!("held by {}", self.look.players.name(player)),
            Told::Site(site) => self.tied(site),
        })
    }

    fn tied(self, site: i32) -> String {
        format!("tied to {}", self.place(Place::new(self.game.default_site, site)))
    }

    /// A kind of piece with the player it belongs to, as far as the viewer knows.
    fn whose(self, piece: Seen) -> String {
        let kind = self.piece(piece);
        let players = self.game.layout.features().players as i32;
        match piece.who.filter(|who| (1..=players).contains(who)) {
            Some(who) => format!("{} {kind}", self.look.players.name(who)),
            None => capitalised(&kind),
        }
    }

    /// What lies below the top of a stack, from high to low, unless all of it is the same. A piece
    /// that lies unseen under a larger one is left out.
    fn below(self, sight: &Sight<'_>, levels: &[(usize, Seen)], pieces: &[Sprite]) -> String {
        /// How many groups of equal pieces are named.
        const MOST: usize = 8;
        // The lid of every kind of piece that is drawn.
        let of = |piece: &Sprite| levels.iter().find(|(level, _)| *level == piece.level);
        let lids: Vec<(Seen, usize)> =
            pieces.iter().filter_map(|piece| Some((of(piece)?.1, piece.lid))).collect();
        let has_lids = lids.iter().any(|&(_, lid)| lid > 0);
        let is_seen = |&&(level, piece): &&(usize, Seen)| {
            let lid = lids.iter().find(|(other, _)| *other == piece);
            lid.map_or(!has_lids, |&(_, lid)| level >= lid)
        };
        let seen = levels.iter().rev().filter(is_seen);
        let mut seen = seen.map(|&(_, piece)| (self.whose(piece), self.numbers(sight, piece)));
        let Some(top) = seen.next() else { return String::new() };
        let mut groups: Vec<((String, String), usize)> = vec![];
        for piece in seen {
            match groups.last_mut() {
                Some((last, count)) if *last == piece => *count += 1,
                _ => groups.push((piece, 1)),
            }
        }
        if groups.iter().all(|(piece, _)| *piece == top) {
            return String::new();
        }
        let between =
            if groups.iter().any(|((_, told), _)| !told.is_empty()) { "; " } else { ", " };
        let others: usize = groups.iter().skip(MOST).map(|(_, count)| count).sum();
        let named = groups.into_iter().take(MOST).map(|((name, told), count)| match count {
            1 => format!("{name}{told}"),
            2 => format!("{name} twice{told}"),
            _ => format!("{name} {count} times{told}"),
        });
        let others = (others > 0).then(|| format!("{others} more"));
        format!(". Below it: {}", named.chain(others).collect::<Vec<_>>().join(between))
    }

    /// What a player does with a move.
    pub fn choice(self, m: &Move) -> String {
        let chosen = m.actions.iter().filter(|action| action.decision);
        let words: Vec<String> = chosen.filter_map(|action| self.effect(&action.effect)).collect();
        if words.is_empty() { "Continue".to_owned() } else { words.join(", ") }
    }

    /// What the other changes of a move are, one by one and then together, to tell it from a move
    /// that looks the same.
    pub(crate) fn consequences(self, m: &Move) -> Vec<String> {
        let mut words = self.effects(m);
        words.push(words.join(", "));
        words
    }

    /// Everything that a move does besides what the player chose, step by step.
    pub fn effects(self, done: &Move) -> Vec<String> {
        let others = done.actions.iter().filter(|action| !action.decision);
        others.filter_map(|action| self.effect(&action.effect)).collect()
    }

    /// Which piece of a stack is meant.
    pub(crate) fn level(self, level: usize, height: usize) -> String {
        match level {
            0 => "The lowest piece".to_owned(),
            _ if level + 1 == height => "The top piece".to_owned(),
            _ => format!("Piece {} from the bottom", level + 1),
        }
    }

    /// A kind of piece with the player it belongs to, such as "White rook".
    pub fn owned(self, piece: &Component) -> String {
        let players = self.game.layout.features().players as i32;
        match piece.owner {
            owner if (1..=players).contains(&owner) => {
                format!("{} {}", self.look.players.name(owner), self.component(piece))
            }
            _ => capitalised(&self.component(piece)),
        }
    }

    /// The cells under a large piece. Of many cells only the last one is named.
    pub fn covered(self, cells: &[i32]) -> Option<String> {
        const MOST: usize = 5;
        let name = |&cell: &i32| self.place(Place::new(SiteType::Cell, cell));
        let (last, others) = cells.split_last()?;
        if others.is_empty() || cells.len() > MOST {
            return Some(format!("Reaches {}", name(last)));
        }
        let others = others.iter().map(name).collect::<Vec<_>>().join(", ");
        Some(format!("Covers {others} and {}", name(last)))
    }

    fn effect(self, effect: &Effect) -> Option<String> {
        let at = |at: Place| self.place(at);
        let piece = |what: i32| {
            let what = usize::try_from(what)
                .ok()
                .and_then(|what| self.game.equipment.components.get(what));
            what.map_or_else(|| "piece".to_owned(), |what| self.component(what))
        };
        Some(match *effect {
            Effect::Moves(ref inner) => self.choice(inner),
            Effect::Shift(Shift { from, to, stack: true, .. }) => {
                format!("Move the stack from {} to {}", at(from), at(to))
            }
            Effect::Shift(Shift { from, to, .. }) => format!("Move {} to {}", at(from), at(to)),
            Effect::ShiftCount { from, to, count }
            | Effect::ShiftLevels { from, to, levels: count } => {
                format!("Move {count} from {} to {}", at(from), at(to))
            }
            Effect::Copy(Shift { from, to, .. }) => format!("Copy {} to {}", at(from), at(to)),
            Effect::Add { at: to, what, count, .. } if count > 1 => {
                format!("Place {count} pieces ({}) on {}", piece(what), at(to))
            }
            Effect::Add { at: to, what, .. } | Effect::Insert { at: to, what, .. } => {
                format!("Place {} on {}", piece(what), at(to))
            }
            Effect::Remove(from) => format!("Take {}", at(from)),
            Effect::RemoveLater { kind, site } => {
                format!("Take {}", at(Place::new(kind.unwrap_or_default(), site)))
            }
            Effect::Promote { what, .. } => format!("Promote to {}", piece(what)),
            Effect::Select { from, to: None } => format!("Choose {}", at(from)),
            Effect::Select { from, to: Some(to) } => format!("Choose {} and {}", at(from), at(to)),
            Effect::SetState { at: on, state } => format!("Set {} to state {state}", at(on)),
            Effect::SetValue { at: on, value } | Effect::Solve { at: on, value } => {
                format!("Set {} to {value}", at(on))
            }
            Effect::SetRotation { at: on, rotation } => format!("Turn {} to {rotation}", at(on)),
            Effect::SetCount { at: on, count, .. } => format!("Leave {count} on {}", at(on)),
            Effect::Toggle { at: on, value } => format!("Note {value} on {}", at(on)),
            Effect::Reset { at: on, .. } => format!("Clear {}", at(on)),
            Effect::Pass { .. } => "Pass".to_owned(),
            Effect::NextInstance => "Play the next round".to_owned(),
            Effect::Propose { ref text, .. } => format!("Propose \"{text}\""),
            Effect::Vote { ref text, .. } => format!("Vote for \"{text}\""),
            Effect::Bet { amount, .. } => format!("Bet {amount}"),
            Effect::SwapPlayers { .. } => "Swap sides".to_owned(),
            Effect::SetNextPlayer(next) => format!("{} goes next", self.look.players.name(next)),
            Effect::SetTrump(suit) => format!("Make suit {suit} trumps"),
            Effect::SetScore { player: who, score, add: true } => {
                format!("{score:+} points for {}", self.look.players.name(who))
            }
            Effect::UseDie { die, .. } => format!("Use die {}", die + 1),
            _ => return None,
        })
    }

    /// Who may move now, or how the game ended. `you` is the player who is spoken to, if only one
    /// person plays.
    pub fn status(self, movers: &[i32], standing: &Standing, you: Option<i32>) -> String {
        let names = |players: &[i32]| {
            players
                .iter()
                .map(|&number| self.look.players.name(number))
                .collect::<Vec<_>>()
                .join(" and ")
        };
        let players = standing.players();
        let Some(outcome) = standing.outcome else {
            // Nobody moves in a simulation. Its steps are gone through one by one.
            let running = || "The game runs by itself".to_owned();
            return match movers {
                _ if players == 0 => running(),
                &[mover] if you == Some(mover) => "Your move".to_owned(),
                _ => format!("{} to move", names(movers)),
            };
        };
        let limit = match outcome.ending {
            Ending::Natural => "",
            Ending::MoveLimit => ", because the game reached its limit of moves",
            Ending::TurnLimit => ", because the game reached its limit of turns",
        };
        let result = match outcome.winner {
            OFF => "The game was abandoned".to_owned(),
            _ if players == 0 => "The game has ended".to_owned(),
            // A game for one player is solved or lost.
            1 if players == 1 => "Solved".to_owned(),
            0 if players == 1 => "Not solved".to_owned(),
            winner if you == Some(winner) => "You win".to_owned(),
            winner if (1..=players).contains(&winner) => {
                format!("{} wins", self.look.players.name(winner))
            }
            0 => "Draw".to_owned(),
            _ => "Everyone wins".to_owned(),
        };
        format!("{result}{limit}")
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::sync::Arc;

    use ludii_core::budget::Budget;
    use ludii_core::text::{Library, Selection, Source};

    use super::*;
    use crate::chance::Dice;
    use crate::load::{Origin, load};
    use crate::session::Session;

    #[test]
    fn names_of_pieces_are_said_as_words() {
        assert_eq!(said("Rook"), "rook");
        assert_eq!(said("DoubleKing"), "double king");
        assert_eq!(said("Silver_General"), "silver general");
        assert_eq!(said("L"), "L");
        assert_eq!(capitalised("double king"), "Double king");
    }

    /// What is said of every site of a board with these pieces on it.
    fn labels(board: &str, pieces: &str, start: &str) -> Vec<String> {
        let text = format!(
            r#"(game "Test" (players 2) (equipment {{ (board {board}) {pieces} }})
                (rules (start {{ {start} }}) (play (move Pass)) (end (if (all Passed) (result Mover Win)))))"#
        );
        let budget = Budget::unlimited();
        let (origin, map) = (Origin::Pack("test".into()), Dice::new([1; 32]));
        let source = Source { name: "test", text: &text };
        let loaded = load(origin, source, Selection::default(), &Library::new(), map, &budget);
        let dice = Dice::new([2; 32]);
        let mut session = Session::new(Arc::new(loaded.unwrap()), vec![], dice, &budget).unwrap();
        let scene = session.view().scene;
        scene.panels[0].spots.iter().map(|spot| spot.label.clone()).collect()
    }

    #[test]
    fn kinds_of_piece_with_the_same_name_keep_their_number() {
        let row = "(rectangle 1 2)";
        let start = r#"(place "Disc11" 0) (place "Disc22" 1)"#;
        let numbered = labels(row, r#"(piece "Disc1" Each) (piece "Disc2" Each)"#, start);
        assert_eq!(numbered, ["Player 1 disc 1 on A1", "Player 2 disc 2 on B1"]);
        let start = r#"(place "Square20" 0) (place "Square40" 1)"#;
        let neutral = labels(row, r#"(piece "Square2" Neutral) (piece "Square4" Neutral)"#, start);
        assert_eq!(neutral, ["Square 2 on A1", "Square 4 on B1"]);
        let alone = labels(row, r#"(piece "Disc7" Each)"#, r#"(place "Disc71" 0)"#);
        assert_eq!(alone, ["Player 1 disc on A1", "B1, empty"]);
    }

    #[test]
    fn a_coordinate_that_a_board_has_twice_is_told_apart() {
        let labels =
            labels("(merge (square 3) (shift 9 0 (square 3)))", r#"(piece "Disc" Each)"#, "");
        let different: BTreeSet<&String> = labels.iter().collect();
        assert_eq!(different.len(), labels.len(), "{labels:?}");
    }
}
