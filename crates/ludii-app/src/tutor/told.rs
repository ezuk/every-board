//! Says what one decision did, as far as the learner may see it.

use ludii_core::play::{Effect, Move, Place, Shift};
use ludii_core::site::{OFF, SiteType};

use crate::scene::Sight;
use crate::words::Words;

/// A decision, and the position before and after it.
pub(crate) struct Change<'a> {
    pub(crate) words: Words<'a>,
    pub(crate) before: Sight<'a>,
    pub(crate) after: Sight<'a>,
    pub(crate) done: &'a Move,
    /// Who decided, or 0 for everyone together.
    pub(crate) mover: i32,
    pub(crate) learner: i32,
    /// Whether the game sows pieces from hole to hole.
    pub(crate) sows: bool,
}

/// What a decision did, and which kinds of thing happened in it.
#[derive(Debug, Default)]
pub(crate) struct Story {
    pub(crate) lines: Vec<String>,
    pub(crate) took: bool,
    pub(crate) promoted: bool,
    pub(crate) passed: bool,
    pub(crate) swapped: bool,
    pub(crate) turned: bool,
}

/// How many things of one kind are told one by one.
const ONE_BY_ONE: usize = 2;

pub(crate) fn tell(change: &Change<'_>) -> Story {
    let mut actions = vec![];
    flatten(change.done, &mut actions);
    let mut story = Story::default();
    if change.mover == 0 {
        story.lines.push("Everyone’s moves were made at the same time.".into());
    } else if change.is_unseen(&actions) {
        let name = change.words.player(change.mover);
        story.lines.push(format!("{name} made a move that you cannot see."));
    } else {
        for &(effect, decision) in &actions {
            if decision {
                change.decision(effect, &actions, &mut story);
            }
        }
        if story.lines.is_empty() && !story.passed {
            let choice = change.words.choice(change.done);
            story.lines.push(format!("{} chose: {choice}.", change.subject()));
        }
    }
    change.consequences(&actions, &mut story);
    story
}

fn flatten<'a>(m: &'a Move, actions: &mut Vec<(&'a Effect, bool)>) {
    for action in &m.actions {
        match &action.effect {
            Effect::Moves(inner) => flatten(inner, actions),
            effect => actions.push((effect, action.decision)),
        }
    }
}

fn article(noun: &str) -> &'static str {
    if noun.starts_with(['a', 'e', 'i', 'o']) { "an" } else { "a" }
}

fn counted(count: i32) -> String {
    if count == 1 { "1 piece".into() } else { format!("{count} pieces") }
}

fn capitalised(text: &str) -> String {
    let mut letters = text.chars();
    let first = letters.next().into_iter().flat_map(char::to_uppercase);
    first.chain(letters).collect()
}

fn same(a: Place, b: Place) -> bool {
    (a.kind, a.site) == (b.kind, b.site)
}

/// A piece that the learner can see.
#[derive(Clone, Copy)]
struct Piece {
    what: usize,
    owner: i32,
}

impl Change<'_> {
    fn subject(&self) -> String {
        if self.mover == self.learner { "You".into() } else { self.words.player(self.mover) }
    }

    /// Whether the move itself goes to or from a site that the learner may not look at.
    fn is_unseen(&self, actions: &[(&Effect, bool)]) -> bool {
        if self.mover == self.learner {
            return false;
        }
        let places = actions.iter().filter(|(_, decision)| *decision);
        let mut places = places.filter_map(|(effect, _)| effect.places());
        places.any(|(from, to)| {
            [from, to]
                .into_iter()
                .any(|at| at.site != OFF && !self.after.may_mark(&self.before, at.kind, at.site))
        })
    }

    fn top(sight: &Sight<'_>, at: Place) -> Option<Piece> {
        let (_, seen) = sight.levels(at.kind, at.site).last()?;
        let what = seen.what?;
        // A neutral piece belongs to nobody, whatever its site says.
        let component = sight.game.equipment.components.get(what);
        let neutral = component.is_some_and(|component| component.owner == 0);
        Some(Piece { what, owner: if neutral { 0 } else { seen.who.unwrap_or(0) } })
    }

    fn name_of(&self, what: usize) -> String {
        match self.words.game.equipment.components.get(what) {
            Some(component) if component.is_die() => "die".into(),
            Some(component) => {
                let name = self.words.component(component);
                let plain = name.strip_suffix(" 0").filter(|_| component.owner == 0);
                plain.map_or_else(|| name.clone(), str::to_owned)
            }
            None => "piece".into(),
        }
    }

    /// Whether only one piece of this kind is on the board.
    fn is_only_one(&self, what: usize) -> bool {
        let board = &self.before.game.equipment.board;
        let kind = board.default_site;
        let sites = 0..board.topology.elements(kind).len() as i32;
        let found = sites.filter(|&site| {
            Self::top(&self.before, Place::new(kind, site)).is_some_and(|piece| piece.what == what)
        });
        found.take(2).count() == 1
    }

    fn is_player(&self, number: i32) -> bool {
        (1..=self.words.game.layout.features().players as i32).contains(&number)
    }

    /// A piece as the object of a move by its mover.
    fn moved(&self, piece: Option<Piece>) -> String {
        let Some(piece) = piece else { return "a piece".into() };
        let name = self.name_of(piece.what);
        if piece.owner == self.learner {
            return format!("your {name}");
        }
        if piece.owner != self.mover && self.is_player(piece.owner) {
            return format!("{}’s {name}", self.words.player(piece.owner));
        }
        if self.is_only_one(piece.what) {
            format!("the {name}")
        } else {
            format!("{} {name}", article(&name))
        }
    }

    /// A piece that something was done to.
    fn hit(&self, piece: Option<Piece>) -> String {
        let Some(piece) = piece else { return "a piece".into() };
        let name = self.name_of(piece.what);
        if piece.owner == self.learner {
            format!("your {name}")
        } else if piece.owner == self.mover {
            format!("their own {name}")
        } else if self.is_player(piece.owner) {
            format!("{}’s {name}", self.words.player(piece.owner))
        } else {
            format!("{} {name}", article(&name))
        }
    }

    /// The owner of the hand that a place is in, if it is in one.
    fn hand(&self, at: Place) -> Option<i32> {
        let equipment = &self.words.game.equipment;
        let site = usize::try_from(at.site).ok().filter(|_| at.kind == SiteType::Cell)?;
        let container = *equipment.container_of.get(site)? as usize;
        equipment.containers.get(container).filter(|_| container > 0).map(|hand| hand.owner)
    }

    /// The name of a place, if it has one that means something to a player.
    fn named(&self, at: Place) -> Option<String> {
        if at.site == OFF || self.hand(at).is_some() {
            return None;
        }
        Some(self.words.place(at)).filter(|name| !name.starts_with("site "))
    }

    fn place(&self, word: &str, at: Place) -> String {
        match self.hand(at) {
            Some(owner) if owner == self.learner => format!(" {word} your hand"),
            Some(owner) if owner == self.mover => format!(" {word} their hand"),
            Some(_) => format!(" {word} the side"),
            None => self.named(at).map_or_else(String::new, |name| format!(" {word} {name}")),
        }
    }

    fn decision(&self, effect: &Effect, actions: &[(&Effect, bool)], story: &mut Story) {
        let who = self.subject();
        let line = match *effect {
            Effect::Shift(Shift { from, to, stack, .. }) => {
                let piece = self.moved(Self::top(&self.before, from));
                let what = if stack { "a stack".into() } else { piece };
                match self.hand(from) {
                    Some(_) => self.put(&who, Self::top(&self.before, from), to, from),
                    None => format!(
                        "{who} moved {what}{}{}.",
                        self.place("from", from),
                        self.place("to", to)
                    ),
                }
            }
            Effect::ShiftCount { from, to, count: n }
            | Effect::ShiftLevels { from, to, levels: n } => format!(
                "{who} moved {}{}{}.",
                counted(n),
                self.place("from", from),
                self.place("to", to),
            ),
            Effect::Copy(Shift { from, to, .. }) if self.hand(from).is_some() => {
                self.put(&who, Self::top(&self.after, to), to, from)
            }
            Effect::Copy(Shift { from, to, .. }) => format!(
                "{who} copied {}{}{}.",
                self.moved(Self::top(&self.before, from)),
                self.place("from", from),
                self.place("to", to),
            ),
            Effect::Add { at, count, .. } if count > 1 => {
                format!("{who} put {}{}.", counted(count), self.place("on", at))
            }
            Effect::Add { at, .. } | Effect::Insert { at, .. } => {
                self.put(&who, Self::top(&self.after, at), at, at)
            }
            Effect::Select { from, to } => {
                if to.is_none()
                    && let Some(sown) = self.sown(from, actions)
                {
                    sown
                } else {
                    let first = self.named(from);
                    let second = to.and_then(|to| self.named(to));
                    match (first, second) {
                        (Some(first), Some(second)) => {
                            format!("{who} chose {first} and then {second}.")
                        }
                        (Some(first), None) => format!("{who} chose {first}."),
                        _ => return,
                    }
                }
            }
            Effect::Remove(at) => {
                story.took = true;
                let found = Self::top(&self.before, at);
                let piece = self.hit(found);
                let place = self.place("on", at);
                if found.is_some_and(|found| found.owner == self.mover) {
                    format!("{who} took {piece}{place} off the board.")
                } else {
                    format!("{who} took {piece}{place}.")
                }
            }
            Effect::Promote { at, what } => {
                story.promoted = true;
                let name = self.name_of(usize::try_from(what).unwrap_or(0));
                format!(
                    "{who} turned the piece{} into {} {name}.",
                    self.place("on", at),
                    article(&name)
                )
            }
            Effect::Pass { forced } => {
                story.passed |= forced;
                if forced {
                    let whose = if self.mover == self.learner {
                        "your".into()
                    } else {
                        format!("{who}’s")
                    };
                    format!("There was no move to make, so {whose} turn was passed.")
                } else {
                    format!("{who} passed.")
                }
            }
            Effect::SwapPlayers { .. } => {
                story.swapped = true;
                format!("{who} swapped sides.")
            }
            _ => return,
        };
        story.lines.push(line);
    }

    /// A piece being put on the board, from a hand if `from` is in one.
    fn put(&self, who: &str, piece: Option<Piece>, at: Place, from: Place) -> String {
        let name = piece.map_or_else(|| "piece".into(), |piece| self.name_of(piece.what));
        let onto = self.place("on", at);
        let onto = if onto.is_empty() { " on the board".into() } else { onto };
        let source = if self.hand(from).is_some() { self.place("from", from) } else { "".into() };
        format!("{who} put {} {name}{onto}{source}.", article(&name))
    }

    /// What sowing from a hole did, if that is what happened.
    fn sown(&self, from: Place, actions: &[(&Effect, bool)]) -> Option<String> {
        let seeds: Vec<Place> = actions
            .iter()
            .filter_map(|&(effect, decision)| match *effect {
                Effect::Shift(shift) if !decision && same(shift.from, from) => Some(shift.to),
                _ => None,
            })
            .collect();
        let last = *seeds.last().filter(|_| self.sows)?;
        let who = self.subject();
        let hole = self.place("in", from);
        let name = Self::top(&self.before, from).map(|piece| self.name_of(piece.what));
        let name = name.filter(|name| !name.ends_with(['s', 'x']) && name != "die");
        let name = name.unwrap_or_else(|| "piece".into());
        let end = self.named(last);
        Some(match (seeds.len(), end) {
            (1, Some(end)) => {
                format!("{who} picked up the {name}{hole} and dropped it in {end}.")
            }
            (1, None) => format!("{who} picked up the {name}{hole} and dropped it further on."),
            (count, end) => {
                let end =
                    end.map_or_else(String::new, |end| format!(" The last one landed in {end}."));
                format!(
                    "{who} picked up {count} {name}s{hole} and dropped them one at a time.{end}"
                )
            }
        })
    }

    fn consequences(&self, actions: &[(&Effect, bool)], story: &mut Story) {
        // Turning pieces over can be noted as part of what was chosen.
        let after = actions
            .iter()
            .filter(|(effect, decision)| !decision || matches!(effect, Effect::SetState { .. }));
        let effects: Vec<&Effect> = after.map(|&(effect, _)| effect).collect();
        // A site that is emptied and filled again in one move only changed what is on it.
        let refilled = |at: Place| {
            effects
                .iter()
                .any(|effect| matches!(effect, Effect::Add { at: to, .. } if same(*to, at)))
        };
        let sown: Vec<Place> = actions
            .iter()
            .filter_map(|&(effect, decision)| match *effect {
                Effect::Select { from, to: None } if decision && self.sows => Some(from),
                _ => None,
            })
            .collect();
        let chosen: Vec<Place> = actions
            .iter()
            .filter(|(_, decision)| *decision)
            .filter_map(|&(effect, _)| match *effect {
                Effect::Add { at, .. } | Effect::Insert { at, .. } => Some(at),
                Effect::Copy(shift) | Effect::Shift(shift) => Some(shift.to),
                _ => None,
            })
            .collect();
        let mut taken: Vec<(Place, Option<Piece>)> = vec![];
        let mut later = false;
        let mut carried = vec![];
        let mut counted_moves = vec![];
        let mut added = vec![];
        let mut promoted = vec![];
        let mut turned = 0;
        for effect in &effects {
            match **effect {
                Effect::Remove(at) if !refilled(at) => {
                    if !taken.iter().any(|(other, _)| same(*other, at)) {
                        taken.push((at, Self::top(&self.before, at)));
                    }
                }
                Effect::RemoveLater { kind, site } => {
                    let at = Place::new(kind.unwrap_or(self.words.game.default_site), site);
                    if !taken.iter().any(|(other, _)| same(*other, at)) {
                        taken.push((at, Self::top(&self.before, at)));
                        later = true;
                    }
                }
                Effect::Shift(shift) if !sown.iter().any(|&from| same(from, shift.from)) => {
                    carried.push(shift);
                }
                Effect::ShiftCount { from, to, count }
                | Effect::ShiftLevels { from, to, levels: count } => {
                    counted_moves.push((from, to, count));
                }
                Effect::Add { at, .. } if !chosen.iter().any(|&to| same(to, at)) => {
                    added.push(at);
                }
                Effect::Promote { at, what } => promoted.push((at, what)),
                Effect::SetState { at, state } => {
                    let piece = Self::top(&self.before, at);
                    let flips = piece.and_then(|piece| {
                        self.words.game.equipment.components.get(piece.what)?.flips
                    });
                    turned += i32::from(flips.is_some_and(|(a, b)| state == a || state == b));
                }
                Effect::SwapPlayers { .. } => {
                    story.swapped = true;
                    story.lines.push("Sides were swapped.".into());
                }
                _ => {}
            }
        }
        self.tell_taken(&taken, later, story);
        story.promoted |= !promoted.is_empty();
        for (at, what) in promoted {
            let name = self.name_of(usize::try_from(what).unwrap_or(0));
            let place = self.place("on", at);
            story.lines.push(format!("The piece{place} became {} {name}.", article(&name)));
        }
        if turned > 0 {
            story.turned = true;
            let were = if turned == 1 { "was" } else { "were" };
            story.lines.push(format!("{} {were} turned over.", counted(turned)));
        }
        if counted_moves.len() > ONE_BY_ONE {
            story.lines.push("Several groups of pieces moved as well.".into());
        } else {
            for (from, to, count) in counted_moves {
                let (from, to) = (self.place("from", from), self.place("to", to));
                story.lines.push(format!("{} moved{from}{to}.", counted(count)));
            }
        }
        if carried.len() > ONE_BY_ONE {
            story.lines.push("Other pieces moved as well.".into());
        } else {
            for shift in carried {
                let piece = self.hit(Self::top(&self.before, shift.from));
                let (from, to) = (self.place("from", shift.from), self.place("to", shift.to));
                story.lines.push(format!("Then {piece} was moved{from}{to}."));
            }
        }
        if added.len() > ONE_BY_ONE {
            let count = i32::try_from(added.len()).unwrap_or(i32::MAX);
            story.lines.push(format!("{} appeared on the board.", counted(count)));
        } else {
            for at in added {
                let piece = Self::top(&self.after, at);
                let name = piece.map_or_else(|| "piece".into(), |piece| self.name_of(piece.what));
                let place = self.place("on", at);
                let line = format!("{} {name} appeared{place}.", article(&name));
                story.lines.push(capitalised(&line));
            }
        }
    }

    fn tell_taken(&self, taken: &[(Place, Option<Piece>)], later: bool, story: &mut Story) {
        // Pieces that were not there before, such as one that moved off the board, are not told.
        let taken: Vec<(Place, Piece)> =
            taken.iter().filter_map(|&(at, piece)| Some((at, piece?))).collect();
        if taken.is_empty() {
            return;
        }
        story.took = true;
        let who = if self.mover == 0 { "The move".into() } else { self.subject() };
        let tail = if later { " It comes off the board when the turn ends." } else { "" };
        if taken.len() > ONE_BY_ONE {
            let owner = taken[0].1.owner;
            let one_owner = taken.iter().all(|(_, piece)| piece.owner == owner);
            let whose = match one_owner {
                true if owner == self.learner => "of your pieces".into(),
                true if self.is_player(owner) && owner != self.mover => {
                    format!("of {}’s pieces", self.words.player(owner))
                }
                _ => "pieces".into(),
            };
            story.lines.push(format!("{who} took {} {whose}.", taken.len()));
            return;
        }
        for (at, piece) in taken {
            let place = self.place("on", at);
            let mine = piece.owner == self.mover && self.mover != 0;
            let line = if mine {
                let piece = self.hit(Some(piece));
                format!("{piece}{place} was taken off the board.{tail}")
            } else {
                format!("{who} took {}{place}.{tail}", self.hit(Some(piece)))
            };
            story.lines.push(capitalised(&line));
        }
    }
}
