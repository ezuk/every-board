//! What the rules do with the two numbers that a piece carries: its local state and its value.

use std::collections::{BTreeMap, BTreeSet};

use crate::equipment::Component;
use crate::language::{Arg, Call};

/// How the rules use one of the two numbers.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Carried {
    /// Whether it makes a difference to a rule in a later move.
    pub is_read: bool,
    /// The numbers that moves can give to a piece, or nothing if one of them is worked out.
    pub given: Option<BTreeSet<i32>>,
    /// What the numbers stand for.
    pub meaning: Meaning,
    /// The number of each component that only comes into the game by moves that give it that number.
    pub born: BTreeMap<usize, i32>,
}

/// What a number stands for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Meaning {
    /// Only itself.
    #[default]
    Number,
    /// A player.
    Player,
    /// A site.
    Site,
}

const SET: &str = "rules.play.moves.nonDecision.effect.set.Set";
const THEN: &str = "rules.play.moves.nonDecision.effect.Then";
const APPLY: &str = "rules.play.moves.nonDecision.effect.Apply";
const PIECE: &str = "util.moves.Piece";

impl Carried {
    /// What the rules do with the local state. That of a die is its face, and is not meant here.
    pub(super) fn state(game: &Call, components: &[Component]) -> Self {
        let mut gifts = Gifts::default();
        let mut is_read = false;
        game.visit(&mut |call| match (call.path(), call.word()) {
            (SET, "State") => gifts.add(call.peek("value"), is_state),
            (PIECE, _) if is_given(call, "state") => gifts.add(call.peek("state"), is_state),
            ("rules.play.moves.nonDecision.effect.Flip", _) => {
                is_read = true;
                let flips = components.iter().filter_map(|component| component.flips);
                flips.for_each(|(a, b)| gifts.numbers.extend([a, b]));
            }
            _ => is_read |= is_state(call),
        });
        let (given, meaning) = gifts.told();
        Self { is_read, given, meaning, born: BTreeMap::new() }
    }

    /// What the rules do with the value.
    pub(super) fn value(game: &Call, components: &[Component]) -> Self {
        let mut gifts = Gifts::default();
        let (mut is_read, mut decides) = (false, false);
        game.visit(&mut |call| match (call.path(), call.word()) {
            (SET, "Value") if is_given(call, "at") => gifts.add(call.peek("value"), is_value),
            _ => is_read |= is_value(call),
        });
        visit_choices(game, &mut |call| decides |= is_value(call));
        // A value that is worked out and used up within one move is the author's note, and says
        // nothing about the piece.
        let is_note = !decides && gifts.is_worked_out && !gifts.changes;
        let (given, meaning) = gifts.told();
        Self { is_read: is_read && !is_note, given, meaning, born: born(game, components) }
    }
}

fn is_given(call: &Call, name: &str) -> bool {
    *call.peek(name) != Arg::Missing
}

/// Whether a rule asks for the local state of pieces.
fn is_state(call: &Call) -> bool {
    match call.path() {
        "functions.ints.state.State" => true,
        "functions.ints.board.where.Where" => is_given(call, "state"),
        "functions.region.sites.Sites" => call.word() == "State",
        _ => false,
    }
}

/// Whether a rule asks for the value of pieces.
fn is_value(call: &Call) -> bool {
    match call.path() {
        "functions.ints.value.Value" => call.word() == "Piece",
        "rules.play.moves.nonDecision.effect.requirement.max.Max" => {
            !matches!(call.peek("withValue"), Arg::Missing | Arg::Bool(false))
        }
        _ => false,
    }
}

/// Visits the rules that decide what can be done, and not those about what then follows.
fn visit_choices<'a>(call: &'a Call, see: &mut impl FnMut(&'a Call)) {
    if matches!(call.path(), THEN | APPLY) {
        return;
    }
    see(call);
    let mut left: Vec<&Arg> = call.args.iter().collect();
    while let Some(arg) = left.pop() {
        match arg {
            Arg::Call(call) => visit_choices(call, see),
            Arg::List(items) => left.extend(items),
            _ => {}
        }
    }
}

/// The numbers that moves give to pieces, as far as they have been looked at.
#[derive(Default)]
struct Gifts {
    numbers: BTreeSet<i32>,
    is_player: bool,
    is_site: bool,
    /// Whether one of them is worked out from anything else.
    is_worked_out: bool,
    /// Whether one of them depends on what the piece had before.
    changes: bool,
}

impl Gifts {
    /// Looks at one more number. `reads` finds the rules that ask for a number of the same sort.
    fn add(&mut self, number: &Arg, reads: fn(&Call) -> bool) {
        let call = match number {
            Arg::Int(number) => return self.numbers.extend([*number]),
            Arg::Call(call) => call,
            _ => return self.is_worked_out = true,
        };
        call.visit(&mut |part| self.changes |= reads(part));
        match call.path() {
            // A copy of what another piece has.
            _ if reads(call) => {}
            "functions.ints.math.If" => {
                self.add(call.peek("valueA"), reads);
                self.add(call.peek("valueB"), reads);
            }
            "functions.ints.state.Mover"
            | "functions.ints.state.Next"
            | "functions.ints.state.Prev"
            | "functions.ints.state.Who"
            | "functions.ints.iterator.Player" => self.is_player = true,
            "functions.ints.last.Last" if matches!(call.word(), "To" | "From") => {
                self.is_site = true;
            }
            "functions.ints.iterator.Site"
            | "functions.ints.iterator.From"
            | "functions.ints.iterator.To"
            | "functions.ints.iterator.Between"
            | "functions.ints.board.HandSite"
            | "functions.ints.board.Coord" => self.is_site = true,
            _ => self.is_worked_out = true,
        }
    }

    /// The numbers, if all of them are known, and what they stand for.
    fn told(self) -> (Option<BTreeSet<i32>>, Meaning) {
        let others = self.is_worked_out || self.numbers.iter().any(|&number| number != 0);
        let meaning = match (self.is_player, self.is_site) {
            (true, false) if !others => Meaning::Player,
            (false, true) if !others => Meaning::Site,
            _ => Meaning::Number,
        };
        let is_known = !self.is_player && !self.is_site && !self.is_worked_out;
        (is_known.then_some(self.numbers), meaning)
    }
}

/// The value of each component that is only made by moves which give it that value at once, such as
/// that of the kings of draughts.
fn born(game: &Call, components: &[Component]) -> BTreeMap<usize, i32> {
    let mut born: BTreeMap<usize, Option<i32>> = BTreeMap::new();
    game.visit(&mut |call| {
        let Arg::Call(made) = call.peek("what") else { return };
        if made.path() != PIECE {
            return;
        }
        let value = value_after(call.peek("then"));
        // The first component stands for no piece.
        for (number, component) in components.iter().enumerate().skip(1) {
            if makes(made, component) {
                let known = born.entry(number).or_insert(value);
                *known = known.filter(|_| *known == value);
            }
        }
    });
    born.into_iter().filter_map(|(number, value)| Some((number, value?))).collect()
}

/// Whether a piece named in the rules can be this component.
fn makes(made: &Call, component: &Component) -> bool {
    let mut is_named = false;
    let mut see = |name: &str| {
        is_named |= name == component.name || Some(name) == component.short_name.as_deref();
    };
    let texts = |call: &Call, see: &mut dyn FnMut(&str)| {
        for arg in &call.args {
            match arg {
                Arg::Text(name) => see(name),
                Arg::List(items) => items.iter().for_each(|item| {
                    if let Arg::Text(name) = item {
                        see(name);
                    }
                }),
                _ => {}
            }
        }
    };
    made.visit(&mut |call| texts(call, &mut see));
    is_named
}

/// The value that the first things after a move give to a piece.
fn value_after(then: &Arg) -> Option<i32> {
    let then = then.call()?.peek("moves").call()?;
    let first = std::iter::once(then).chain(then.args.iter().flat_map(Arg::calls));
    let mut sets = first.filter(|call| call.path() == SET && call.word() == "Value");
    match sets.next()?.peek("value") {
        Arg::Int(value) => Some(*value),
        _ => None,
    }
}
