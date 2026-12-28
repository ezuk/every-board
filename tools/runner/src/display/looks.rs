//! What pictures and labels tell a player, compared over a whole game: pieces that differ must not
//! look the same, and what is hidden must not show.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use super::{Cause, Findings};

/// Where something can be learnt about a piece.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Medium {
    Picture,
    Label,
}

/// What there is to know about a piece, such as its owner, each part in the same place.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Facts {
    truth: Vec<String>,
    /// The same, without the parts that the viewer may not know.
    known: Vec<Option<String>>,
}

impl Facts {
    /// Collects parts, each with whether it is hidden from the viewer.
    pub(super) fn new(parts: impl IntoIterator<Item = (String, bool)>) -> Self {
        let parts = parts.into_iter();
        let (truth, known) =
            parts.map(|(part, hidden)| (part.clone(), (!hidden).then_some(part))).unzip();
        Self { truth, known }
    }

    /// The facts of several pieces as those of one thing.
    pub(super) fn all(pieces: impl IntoIterator<Item = Self>) -> Self {
        let mut all = Self { truth: vec![], known: vec![] };
        for piece in pieces {
            all.truth.extend(piece.truth);
            all.known.extend(piece.known);
        }
        all
    }

    fn is_open(&self) -> bool {
        self.known.iter().all(Option::is_some)
    }

    /// Whether a viewer who knows only this much could take the piece for another one.
    fn allows(&self, other: &Self) -> bool {
        let mut parts = self.known.iter().zip(&other.truth);
        self.known.len() == other.truth.len()
            && parts.all(|(known, truth)| known.as_ref().is_none_or(|known| known == truth))
    }

    /// What the viewer knows, with a question mark for every part that is hidden.
    fn text(&self) -> String {
        let parts = self.known.iter().map(|part| part.as_deref().unwrap_or("?"));
        parts.collect::<Vec<_>>().join(", ")
    }
}

/// One way in which something was shown.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Look {
    medium: Medium,
    /// The round of a match. Every round has pictures of its own.
    round: usize,
    /// The words, or numbers that stand for the pictures.
    text: String,
}

/// A piece that was shown, with where and how if some of it is hidden.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Seen {
    facts: Facts,
    /// What else decides how the piece is shown, all of it known to the viewer.
    place: String,
}

/// Every look of a game, with what it stood for and the first example.
#[derive(Debug, Default)]
pub(super) struct Looks(BTreeMap<Look, BTreeMap<Seen, String>>);

impl Looks {
    /// Notes how a piece was shown. `place` is anything else the viewer knows that may change it.
    pub(super) fn add(
        &mut self,
        (medium, round): (Medium, usize),
        text: String,
        (facts, place): (Facts, String),
        example: impl FnOnce() -> String,
    ) {
        let place = if facts.is_open() { String::new() } else { place };
        let stood_for = self.0.entry(Look { medium, round, text }).or_default();
        stood_for.entry(Seen { facts, place }).or_insert_with(example);
    }

    /// Finds pieces that differ and look the same, and hidden pieces that show what they are.
    pub(super) fn judge(&self, findings: &mut Findings) {
        for (look, stood_for) in &self.0 {
            let mut open = stood_for.iter().filter(|(seen, _)| seen.facts.is_open());
            if let (Medium::Picture, Some(one), Some(other)) =
                (look.medium, open.next(), open.next())
            {
                findings.add(Cause::SameLook, || {
                    let name =
                        |(seen, at): (&Seen, &String)| format!("{} ({at})", seen.facts.text());
                    format!("{} and {}", name(one), name(other))
                });
            }
        }
        let mut looks = BTreeMap::new();
        for (look, seen, example) in self.hidden() {
            // What the viewer cannot tell apart has to be shown in one way.
            let same = (look.medium, look.round, &seen.facts.known, &seen.place);
            match looks.entry(same) {
                Entry::Vacant(first) => drop(first.insert((look, example))),
                Entry::Occupied(first) if first.get().0 != look => {
                    let (other_look, other) = *first.get();
                    findings.add(Cause::Leak, || {
                        let (known, one, two) = (seen.facts.text(), &look.text, &other_look.text);
                        format!(
                            "{example} as {one:?} and {other} as {two:?}, with only {known} known"
                        )
                    });
                }
                Entry::Occupied(_) => {}
            }
            if self.gives_away(look, seen) {
                findings.add(Cause::Leak, || {
                    let (known, text) = (seen.facts.text(), &look.text);
                    format!("{example} as {text:?}, which is what it is, with only {known} known")
                });
            }
        }
    }

    fn hidden(&self) -> impl Iterator<Item = (&Look, &Seen, &String)> {
        let all = self.0.iter();
        all.flat_map(|(look, stood_for)| stood_for.iter().map(move |(seen, at)| (look, seen, at)))
            .filter(|(_, seen, _)| !seen.facts.is_open())
    }

    /// Whether a hidden piece looks like the same piece in the open, while other pieces that it
    /// could be look different.
    fn gives_away(&self, look: &Look, hidden: &Seen) -> bool {
        let as_itself = self.0.get(look).is_some_and(|stood_for| {
            stood_for
                .keys()
                .any(|open| open.facts.is_open() && open.facts.truth == hidden.facts.truth)
        });
        let other_looks = self.0.iter().filter(|(other, _)| {
            (other.medium, other.round) == (look.medium, look.round) && *other != look
        });
        let mut others = other_looks.flat_map(|(_, stood_for)| stood_for.keys());
        as_itself
            && others.any(|open| {
                open.facts.is_open()
                    && open.facts.truth != hidden.facts.truth
                    && hidden.facts.allows(&open.facts)
            })
    }
}
