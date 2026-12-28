//! What a screen reader is told about each site: the piece on it, and nothing that is hidden.

use ludii_app::scene::Spot;
use ludii_core::game::Meaning;

use super::looks::{Facts, Looks, Medium};
use super::numbers::Number;
use super::pieces::Shown;
use super::position::{Piece, Position, Site};
use super::{Cause, Findings};

/// What a label says of a state that all pieces of the kind had at the start.
const FIRST: &str = "in its first state";

/// What comes before the lower pieces of a stack.
const BELOW: &str = ". Below it: ";

/// Signs that no label uses, one for each player.
const PLAYERS: char = '\u{e000}';

/// Compares the label of every spot of a panel with the pieces on its site.
pub(super) fn check(shown: &Shown<'_>, looks: &mut Looks, findings: &mut Findings) {
    let position = shown.position;
    for spot in &shown.panel.spots {
        let site = (shown.number, spot.place.kind, spot.place.site);
        if let Some(top) = position.visible(site).last()
            && let Some(lost) = missing(shown, top, shown.height(site), &spot.label)
                .or_else(|| missing_below(shown, site, &spot.label))
        {
            findings.add(Cause::WrongLabel, || format!("\"{}\" leaves out {lost}", spot.label));
        }
        if shown.has_secrets() {
            note(shown, site, spot, looks);
        }
    }
}

/// Something the viewer may know about the highest piece on a site that a label does not say.
fn missing(shown: &Shown<'_>, top: &Piece, height: usize, label: &str) -> Option<String> {
    let position = shown.position;
    let label = label.split_once(BELOW).map_or(label, |(top, _)| top);
    let numbers = numbers(&unnamed(position, label));
    let says = |number: &str| numbers.iter().any(|said| said == number);
    let hidden = top.hidden;
    if let Some(answer) = position.answer(top).map(|answer| answer.to_string()) {
        return (!says(&answer)).then_some(answer);
    }
    if let Some(face) = position.face(top) {
        let face = face.to_string();
        return (!hidden.what && !hidden.state && !says(&face)).then_some(face);
    }
    if let Some(lost) =
        missing_name(position, top, label).or_else(|| missing_number(shown, top, label))
    {
        return Some(lost);
    }
    let state = position.state(top, shown.start).filter(|_| !hidden.state);
    if state.is_some_and(|state| state.number == 0) && parts(label).any(|part| part == FIRST) {
        return Some("state 0".to_owned());
    }
    let count = usize::try_from(top.count).unwrap_or(0);
    let numbers = [(count, !hidden.count), (height, true)].into_iter();
    let numbers = numbers.filter(|&(number, known)| known && number > 1);
    numbers.map(|(number, _)| number.to_string()).find(|number| !says(number))
}

/// What a label says one after another.
fn parts(label: &str) -> impl Iterator<Item = &str> {
    label.split([',', ';', '.']).map(str::trim)
}

/// A state or value other than 0 that a label leaves out.
fn missing_number(shown: &Shown<'_>, piece: &Piece, label: &str) -> Option<String> {
    let (position, hidden) = (shown.position, piece.hidden);
    // Whoever does not know the kind of piece cannot tell what its numbers mean.
    if hidden.what || hidden.who {
        return None;
    }
    let text = unnamed(position, label);
    let says = |words: &str| parts(&text).any(|part| part == words);
    let is_told = |name: &str, number: Number| match (number.meaning, number.number) {
        (Meaning::Player, player) if (1..=position.players.len() as i32).contains(&player) => {
            let sign = (PLAYERS..).nth(player as usize - 1);
            sign.is_some_and(|sign| says(&format!("held by {sign}")))
        }
        (Meaning::Site, site) => {
            let names = position.names((0, position.game.default_site, site));
            let mut tied = parts(&text).filter(|part| part.starts_with("tied to"));
            tied.any(|part| tokens(part).any(|word| names.iter().any(|name| name == word)))
        }
        (_, state) if state == number.usual && name == "state" && says(FIRST) => true,
        (_, number) => says(&format!("{name} {number}")),
    };
    let state = position.state(piece, shown.start).filter(|_| !hidden.state);
    let value = position.value(piece, shown.start).filter(|_| !hidden.value);
    let mut numbers = [("state", state), ("value", value)].into_iter();
    numbers.find_map(|(name, number)| {
        let number = number.filter(|number| number.number != 0 && !is_told(name, *number))?;
        Some(format!("{name} {}", number.number))
    })
}

/// Whether a label leaves out what a piece is called or whose it is.
fn missing_name(position: &Position<'_>, piece: &Piece, label: &str) -> Option<String> {
    let said = squashed(label);
    let is_lost = |name: &&str| !said.contains(&squashed(name));
    let name = (!piece.hidden.what).then_some(position.kind(piece));
    let owner = usize::try_from(piece.who - 1).ok().and_then(|at| position.players.get(at));
    let owner = owner.map(String::as_str).filter(|_| !piece.hidden.who);
    name.filter(is_lost).or(owner.filter(is_lost)).map(str::to_owned)
}

/// The same for the pieces below the highest one, but for those that lie unseen under a larger one.
fn missing_below(shown: &Shown<'_>, site: Site, label: &str) -> Option<String> {
    /// How many levels are looked at. A label does not have to list all of a tall stack.
    const LEVELS: usize = 8;
    let position = shown.position;
    let pieces: Vec<&Piece> = position.visible(site).collect();
    let below = pieces.iter().rev().skip(1).take(LEVELS);
    let mut named = below
        .filter(|piece| position.face(piece).is_none() && !shown.is_covered_by_size(site, piece));
    named.find_map(|piece| {
        missing_name(position, piece, label).or_else(|| missing_number(shown, piece, label))
    })
}

/// Remembers how a site was labelled, so that sites which are the same to the viewer can be
/// compared. A site whose pieces may not be known of has to read like an empty one.
fn note(shown: &Shown<'_>, site: Site, spot: &Spot, looks: &mut Looks) {
    let position = shown.position;
    let height = shown.height(site);
    let visible = position.visible(site).last();
    let numbers = visible.map(|top| (!top.hidden.count).then_some(top.count));
    let place = format!("{:?} {height} {numbers:?}", (site.0, site.1));
    let name = |piece: &Piece| position.component(piece).map_or("", |one| &one.name).to_owned();
    let written = |number: Option<Number>| number.map_or(0, |number| number.number).to_string();
    let state = |piece: &Piece| written(position.state(piece, shown.start));
    let value = |piece: &Piece| written(position.value(piece, shown.start));
    let pieces = position.visible(site).flat_map(|piece| {
        let hidden = piece.hidden;
        [
            (name(piece), hidden.what),
            (piece.who.to_string(), hidden.who),
            (state(piece), hidden.state),
            (value(piece), hidden.value),
        ]
    });
    let all = position.pieces.get(&site).into_iter().flatten();
    let unknown = all.filter(|piece| piece.hidden.all);
    let unknown: Vec<_> = unknown.map(|one| [name(one), state(one), value(one)]).collect();
    let is_open = visible.is_some() && unknown.is_empty();
    let secrets = (format!("under secrecy {unknown:?}"), !is_open);
    let facts = Facts::new(pieces.chain([secrets]));
    let known = visible.filter(|top| !top.hidden.count).map(|top| top.count.to_string());
    let words = words(shown, site, &spot.label, known.into_iter().chain([height.to_string()]));
    let look = (Medium::Label, position.round);
    let example = || format!("the label \"{}\"{}", spot.label, position.viewer.whose());
    looks.add(look, words, (facts, place), example);
}

/// The words of a label without what names the site, so that labels of two sites can be compared.
/// Numbers that the viewer knows are left out as well, as they can be the same as that of the site.
fn words(
    shown: &Shown<'_>,
    site: Site,
    label: &str,
    numbers: impl Iterator<Item = String>,
) -> String {
    let text = unnamed(shown.position, label);
    let mut names = shown.position.names(site);
    names.extend(numbers);
    let named = |word: &str| names.iter().any(|name| tokens(name).any(|token| token == word));
    let words = tokens(&text).map(|word| if named(word) { "#" } else { word });
    words.collect::<Vec<_>>().join(" ")
}

/// A text in small letters with a sign for the name of each player, as names can hold numbers too.
fn unnamed(position: &Position<'_>, text: &str) -> String {
    let players = position.players.iter().zip(PLAYERS..);
    let mut players: Vec<_> = players.map(|(name, sign)| (name.to_lowercase(), sign)).collect();
    // Longer ones first: one can be a part of another.
    players.sort_by_key(|(name, _)| std::cmp::Reverse(name.len()));
    let players = players.iter().filter(|(name, _)| !name.is_empty());
    players.fold(text.to_lowercase(), |text, (name, sign)| text.replace(name, &sign.to_string()))
}

/// The numbers of a label that do not name its site, as in "place 2" or "on 12".
fn numbers(text: &str) -> Vec<String> {
    let before = std::iter::once("").chain(tokens(text));
    let numbers = before.zip(tokens(text)).filter(|(before, token)| {
        !["place", "on"].contains(before) && token.chars().all(|sign| sign.is_ascii_digit())
    });
    numbers.map(|(_, number)| number.to_owned()).collect()
}

/// The letters and digits of a text, all small.
fn squashed(text: &str) -> String {
    text.chars().filter(|sign| sign.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// The words and numbers of a text.
fn tokens(text: &str) -> impl Iterator<Item = &str> {
    let between = |sign: char| !sign.is_alphanumeric() && sign < PLAYERS;
    text.split(between).filter(|token| !token.is_empty())
}
