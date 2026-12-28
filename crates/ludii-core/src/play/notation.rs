//! Moves as text, in the form that Ludii's recorded games use.
//!
//! For example `[Move:mover=1,from=4,to=4,actions=[Add:type=Cell,to=4,what=1,decision=true]]`.

use std::fmt::Write;
use std::sync::Arc;

use super::{Action, Effect, Move, Place, Shift};
use crate::site::{OFF, SiteType};
use crate::state::Secret;

/// Nested moves deeper than this are refused.
const MAX_DEPTH: usize = 32;

/// Writes a move.
pub fn write_move(m: &Move) -> String {
    let mut out = String::new();
    put_move(m, &mut out);
    out
}

/// Writes an action.
pub fn write_action(action: &Action) -> String {
    let mut out = String::new();
    put_action(action, &mut out);
    out
}

/// Reads a move, or says what is wrong with the text.
pub fn read_move(text: &str) -> Result<Move, String> {
    let (inside, rest) = brackets(text)?;
    if rest.is_empty() { take_move(inside, 0) } else { Err(format!("unexpected text: {rest:.60}")) }
}

/// The fields of an action, in order. Writing appends each one, and reading fills it in, so one
/// description serves both.
trait Fields {
    /// A number that is always written.
    fn number(&mut self, key: &str, value: &mut i32);
    /// A number that is left out when it equals `usual`.
    fn unless(&mut self, key: &str, usual: i32, value: &mut i32);
    /// True or false, always written.
    fn truth(&mut self, key: &str, value: &mut bool);
    /// True or false, left out when it equals `usual`.
    fn flag(&mut self, key: &str, usual: bool, value: &mut bool);
    /// Words. They may contain commas.
    fn text(&mut self, key: &str, value: &mut Arc<str>);
    /// A kind of site.
    fn kind(&mut self, key: &str, value: &mut SiteType);
    /// Whether an optional group of fields that starts with `key` is there.
    fn group(&mut self, key: &str, present: bool) -> bool;
}

/// The word before the colon.
fn tag(effect: &Effect) -> &'static str {
    match effect {
        Effect::Moves(_) | Effect::Shift(_) | Effect::ShiftCount { .. } => "Move",
        Effect::ShiftLevels { .. } => "StackMove",
        Effect::Copy(_) => "Copy",
        Effect::Add { .. } => "Add",
        Effect::Insert { .. } => "Insert",
        Effect::Remove(_) | Effect::RemoveLater { .. } => "Remove",
        Effect::Promote { .. } => "Promote",
        Effect::Select { .. } => "Select",
        Effect::SetState { .. } => "SetState",
        Effect::SetValue { .. } => "SetValue",
        Effect::SetRotation { .. } => "SetRotation",
        Effect::SetCount { .. } => "SetCount",
        Effect::SetCost { .. } => "SetCost",
        Effect::SetPhase { .. } => "SetPhase",
        Effect::Hide { secret, .. } => match secret {
            Secret::All => "SetHidden",
            Secret::Count => "SetHiddenCount",
            Secret::Rotation => "SetHiddenRotation",
            Secret::State => "SetHiddenState",
            Secret::Value => "SetHiddenValue",
            Secret::What => "SetHiddenWhat",
            Secret::Who => "SetHiddenWho",
        },
        Effect::Solve { .. } => "Set",
        Effect::Toggle { .. } => "Toggle",
        Effect::Reset { .. } => "Reset",
        Effect::Pass { .. } => "Pass",
        Effect::NextInstance => "NextInstance",
        Effect::Note { .. } => "Note",
        Effect::Propose { .. } => "Propose",
        Effect::Vote { .. } => "Vote",
        Effect::Bet { .. } => "Bet",
        Effect::SwapPlayers { .. } => "Swap",
        Effect::SetNextPlayer(_) => "SetNextPlayer",
        Effect::SetCounter(_) => "SetCounter",
        Effect::SetTemp(_) => "SetTemp",
        Effect::SetPot(_) => "SetPot",
        Effect::SetPending(_) => "SetPending",
        Effect::SetTrump(_) => "SetTrumpSuit",
        Effect::SetAmount { .. } => "SetAmount",
        Effect::SetScore { .. } => "SetScore",
        Effect::SetPlayerValue { .. } => "SetValueOfPlayer",
        Effect::JoinTeam { .. } => "AddPlayerToTeam",
        Effect::SetVar { .. } => "SetVar",
        Effect::Remember { .. } => "RememberValue",
        Effect::Forget { .. } => "ForgetValue",
        Effect::StorePosition => "StoreStateInContext",
        Effect::Trigger { .. } => "Trigger",
        Effect::RollDie { .. } => "SetStateAndUpdateDice",
        Effect::UseDie { .. } => "UseDie",
        Effect::SetDiceEqual(_) => "SetDiceAllEqual",
    }
}

/// An effect with this tag whose fields are still to be filled in.
fn blank(tag: &str, fields: &str) -> Option<Effect> {
    let at = Place::new(SiteType::Cell, OFF);
    let [from, to] = [at, at];
    let shift = Shift::new(from, to);
    let hide = |secret| Effect::Hide { secret, at, player: 0, hidden: false };
    let text = || Arc::from("");
    Some(match tag {
        "Move" if fields.contains("count=") => Effect::ShiftCount { from, to, count: 1 },
        "Move" => Effect::Shift(shift),
        "StackMove" => Effect::ShiftLevels { from, to, levels: 1 },
        "Copy" => Effect::Copy(shift),
        "Add" => {
            let [state, rotation, value] = [OFF; 3];
            Effect::Add { at, what: 0, count: 1, state, rotation, value, stack: false }
        }
        "Insert" => Effect::Insert { at, what: 0, state: OFF },
        "Remove" if fields.contains("applied=false") => {
            Effect::RemoveLater { kind: None, site: OFF }
        }
        "Remove" => Effect::Remove(at),
        "Promote" => Effect::Promote { at, what: 0 },
        "Select" => Effect::Select { from, to: None },
        "SetState" => Effect::SetState { at, state: 0 },
        "SetValue" => Effect::SetValue { at, value: 0 },
        "SetRotation" => Effect::SetRotation { at, rotation: 0 },
        "SetCount" => Effect::SetCount { at, what: 0, count: 0 },
        "SetCost" => Effect::SetCost { at, cost: 0 },
        "SetPhase" => Effect::SetPhase { at, phase: 0 },
        "SetHidden" => hide(Secret::All),
        "SetHiddenCount" => hide(Secret::Count),
        "SetHiddenRotation" => hide(Secret::Rotation),
        "SetHiddenState" => hide(Secret::State),
        "SetHiddenValue" => hide(Secret::Value),
        "SetHiddenWhat" => hide(Secret::What),
        "SetHiddenWho" => hide(Secret::Who),
        "Set" => Effect::Solve { at, value: 0 },
        "Toggle" => Effect::Toggle { at, value: 0 },
        "Reset" => Effect::Reset { at, values: 0 },
        "Pass" => Effect::Pass { forced: false },
        "NextInstance" => Effect::NextInstance,
        "Note" => Effect::Note { message: text(), player: 0 },
        "Propose" => Effect::Propose { text: text(), number: 0 },
        "Vote" => Effect::Vote { text: text(), number: 0 },
        "Bet" => Effect::Bet { player: 0, amount: 0 },
        "Swap" => Effect::SwapPlayers { first: 0, second: 0 },
        "SetNextPlayer" => Effect::SetNextPlayer(0),
        "SetCounter" => Effect::SetCounter(0),
        "SetTemp" => Effect::SetTemp(0),
        "SetPot" => Effect::SetPot(0),
        "SetPending" => Effect::SetPending(OFF),
        "SetTrumpSuit" => Effect::SetTrump(0),
        "SetAmount" => Effect::SetAmount { player: 0, amount: 0 },
        "SetScore" => Effect::SetScore { player: 0, score: 0, add: false },
        "SetValueOfPlayer" => Effect::SetPlayerValue { player: 0, value: 0 },
        "AddPlayerToTeam" => Effect::JoinTeam { team: 0, player: 0 },
        "SetVar" => Effect::SetVar { name: text(), value: 0 },
        "RememberValue" => Effect::Remember { name: None, value: 0 },
        "ForgetValue" => Effect::Forget { name: None, value: 0 },
        "StoreStateInContext" => Effect::StorePosition,
        "Trigger" => Effect::Trigger { event: text(), player: 0 },
        "SetStateAndUpdateDice" => Effect::RollDie { site: 0, state: 0 },
        "UseDie" => Effect::UseDie { hand: 0, die: 0, site: 0 },
        "SetDiceAllEqual" => Effect::SetDiceEqual(false),
        _ => return None,
    })
}

/// Goes through the fields of an effect in the order that recordings have them.
fn fields(effect: &mut Effect, f: &mut impl Fields) {
    match effect {
        Effect::Moves(_) | Effect::NextInstance | Effect::StorePosition | Effect::Pass { .. } => {}
        Effect::Shift(shift) | Effect::Copy(shift) => {
            two_places(&mut shift.from, &mut shift.to, f);
            f.unless("state", OFF, &mut shift.state);
            f.unless("rotation", OFF, &mut shift.rotation);
            f.unless("value", OFF, &mut shift.value);
            f.flag("stack", false, &mut shift.stack);
        }
        Effect::ShiftCount { from, to, count } => {
            two_places(from, to, f);
            f.number("count", count);
        }
        Effect::ShiftLevels { from, to, levels } => {
            // Recordings leave out the levels.
            two_sites(from, to, f);
            f.number("numLevel", levels);
        }
        Effect::Select { from, to } => {
            f.kind("typeFrom", &mut from.kind);
            f.number("from", &mut from.site);
            f.unless("levelFrom", OFF, &mut from.level);
            if f.group("typeTo", to.is_some()) {
                let to = to.get_or_insert(Place::new(from.kind, from.site));
                f.kind("typeTo", &mut to.kind);
                f.number("to", &mut to.site);
                f.unless("levelTo", OFF, &mut to.level);
            }
        }
        Effect::Add { at, what, count, state, rotation, value, stack } => {
            place(at, f);
            f.number("what", what);
            // Java leaves out zero and negative counts as well.
            f.unless("count", (*count).min(1), count);
            f.unless("state", OFF, state);
            f.unless("rotation", OFF, rotation);
            f.unless("value", OFF, value);
            f.flag("stack", false, stack);
        }
        Effect::Insert { at, what, state } => {
            place(at, f);
            f.number("what", what);
            f.unless("state", OFF, state);
        }
        Effect::Remove(at) => place(at, f),
        Effect::RemoveLater { kind, site } => {
            if f.group("type", kind.is_some()) {
                f.kind("type", kind.get_or_insert(SiteType::Cell));
            }
            f.number("to", site);
            f.flag("applied", true, &mut false);
        }
        Effect::Promote { at, what } => {
            place(at, f);
            f.number("what", what);
        }
        Effect::SetState { at, state } => {
            place(at, f);
            f.number("state", state);
        }
        Effect::SetValue { at, value } => {
            place(at, f);
            f.number("value", value);
        }
        Effect::SetRotation { at, rotation } => {
            place(at, f);
            f.number("rotation", rotation);
        }
        Effect::SetCount { at, what, count } => {
            place(at, f);
            f.number("what", what);
            f.number("count", count);
        }
        Effect::SetCost { at, cost } => {
            place(at, f);
            f.number("cost", cost);
        }
        Effect::SetPhase { at, phase } => {
            place(at, f);
            f.number("phase", phase);
        }
        Effect::Hide { at, player, hidden, .. } => {
            place(at, f);
            f.number("who", player);
            f.truth("value", hidden);
        }
        Effect::Solve { at, value } | Effect::Toggle { at, value } => {
            f.kind("type", &mut at.kind);
            f.number("var", &mut at.site);
            f.number("value", value);
        }
        Effect::Reset { at, values } => {
            f.kind("type", &mut at.kind);
            f.number("var", &mut at.site);
            f.number("max", values);
        }
        Effect::Note { message, player } => {
            f.text("message", message);
            f.number("to", player);
        }
        Effect::Propose { text, number } => {
            f.text("proposition", text);
            f.number("propositionInt", number);
        }
        Effect::Vote { text, number } => {
            f.text("vote", text);
            f.number("voteInt", number);
        }
        Effect::Bet { player, amount } => {
            f.number("player", player);
            f.number("bet", amount);
        }
        Effect::SwapPlayers { first, second } => {
            f.number("player1", first);
            f.number("player2", second);
        }
        Effect::SetNextPlayer(player) => f.number("player", player),
        Effect::SetCounter(counter) => f.number("counter", counter),
        Effect::SetTemp(value) => f.number("temp", value),
        Effect::SetPot(amount) => f.number("pot", amount),
        Effect::SetPending(value) => f.unless("value", OFF, value),
        Effect::SetTrump(suit) => f.number("trumpSuit", suit),
        Effect::SetAmount { player, amount } => {
            f.number("player", player);
            f.number("amount", amount);
        }
        Effect::SetScore { player, score, add } => {
            f.number("player", player);
            f.number("score", score);
            f.flag("add", false, add);
        }
        Effect::SetPlayerValue { player, value } => {
            f.number("player", player);
            f.number("value", value);
        }
        Effect::JoinTeam { team, player } => {
            f.number("team", team);
            f.number("player", player);
        }
        Effect::SetVar { name, value } => {
            f.text("name", name);
            f.number("value", value);
        }
        Effect::Remember { name, value } | Effect::Forget { name, value } => {
            let mut text = name.clone().unwrap_or_else(|| NO_NAME.into());
            f.text("name", &mut text);
            *name = (*text != *NO_NAME).then_some(text);
            f.number("value", value);
        }
        Effect::Trigger { event, player } => {
            f.text("event", event);
            f.number("player", player);
        }
        Effect::RollDie { site, state } => {
            f.number("site", site);
            f.number("state", state);
        }
        Effect::UseDie { hand, die, site } => {
            f.number("indexHandDice", hand);
            f.number("indexDie", die);
            f.number("site", site);
        }
        Effect::SetDiceEqual(equal) => f.truth("value", equal),
    }
}

/// What recordings write for a list without a name.
const NO_NAME: &str = "null";

fn place(at: &mut Place, f: &mut impl Fields) {
    f.kind("type", &mut at.kind);
    f.number("to", &mut at.site);
    f.unless("level", OFF, &mut at.level);
}

fn two_sites(from: &mut Place, to: &mut Place, f: &mut impl Fields) {
    f.kind("typeFrom", &mut from.kind);
    f.number("from", &mut from.site);
    f.kind("typeTo", &mut to.kind);
    f.number("to", &mut to.site);
}

fn two_places(from: &mut Place, to: &mut Place, f: &mut impl Fields) {
    f.kind("typeFrom", &mut from.kind);
    f.number("from", &mut from.site);
    f.unless("levelFrom", OFF, &mut from.level);
    f.kind("typeTo", &mut to.kind);
    f.number("to", &mut to.site);
    f.unless("levelTo", OFF, &mut to.level);
}

fn put_move(m: &Move, out: &mut String) {
    let mut m = m.clone();
    out.push_str("[Move:");
    let mut writer = Writer::new(out);
    move_fields(&mut m, &mut writer);
    writer.key("actions");
    for (index, action) in m.actions.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        put_action(action, out);
    }
    out.push(']');
}

fn put_action(action: &Action, out: &mut String) {
    if let Effect::Moves(inner) = &action.effect {
        return put_move(inner, out);
    }
    let Action { mut effect, mut decision } = action.clone();
    out.push('[');
    out.push_str(tag(&effect));
    out.push(':');
    let mut writer = Writer::new(out);
    fields(&mut effect, &mut writer);
    writer.flag("decision", false, &mut decision);
    if let Effect::Pass { forced: true } = effect {
        // A comma comes first here even when nothing is before it.
        out.push_str(",forced=true");
    }
    out.push(']');
}

fn move_fields(m: &mut Move, f: &mut impl Fields) {
    f.number("mover", &mut m.mover);
    f.unless("from", OFF, &mut m.from);
    f.unless("to", OFF, &mut m.to);
    f.unless("state", OFF, &mut m.state);
    f.flag("oriented", true, &mut m.oriented);
    f.unless("edge", OFF, &mut m.edge);
    let usual =
        if m.level_min == 0 || m.level_max == 0 { [m.level_min, m.level_max] } else { [0, 0] };
    f.unless("levelMin", usual[0], &mut m.level_min);
    f.unless("levelMax", usual[1], &mut m.level_max);
}

fn take_move(inside: &str, depth: usize) -> Result<Move, String> {
    let header = inside.strip_prefix("Move:").ok_or_else(|| format!("not a move: {inside:.60}"))?;
    let (header, mut rest) = header
        .split_once("actions=")
        .ok_or_else(|| format!("a move without actions: {inside:.60}"))?;
    if depth > MAX_DEPTH {
        return Err("moves are nested too deeply".into());
    }
    let mut m = Move { from: OFF, to: OFF, ..Move::default() };
    let mut reader = Reader::new(header.trim_end_matches(','));
    move_fields(&mut m, &mut reader);
    reader.finish()?;
    while !rest.is_empty() {
        let (action, after) = brackets(rest)?;
        m.actions.push(take_action(action, depth)?);
        rest = after.strip_prefix(',').unwrap_or(after);
    }
    Ok(m)
}

fn take_action(inside: &str, depth: usize) -> Result<Action, String> {
    if inside.starts_with("Move:") && inside.contains("actions=") {
        let effect = Effect::Moves(take_move(inside, depth + 1)?.into());
        return Ok(Action { decision: false, effect });
    }
    let unknown = || format!("unknown action: {inside:.60}");
    let (tag, rest) = inside.split_once(':').ok_or_else(unknown)?;
    let mut effect = blank(tag, rest).ok_or_else(unknown)?;
    let mut decision = false;
    let mut reader = Reader::new(rest.trim_start_matches(','));
    fields(&mut effect, &mut reader);
    reader.flag("decision", false, &mut decision);
    if let Effect::Pass { forced } = &mut effect {
        reader.flag("forced", false, forced);
    }
    reader.finish()?;
    Ok(Action { effect, decision })
}

/// Splits `[...]rest` into what is inside the brackets and what follows them.
fn brackets(text: &str) -> Result<(&str, &str), String> {
    let mut open = 0;
    for (index, c) in text.char_indices() {
        match c {
            '[' => open += 1,
            ']' if open == 1 => return Ok((&text[1..index], &text[index + 1..])),
            ']' => open -= 1,
            _ if open == 0 => break,
            _ => {}
        }
    }
    Err(format!("expected matching brackets: {text:.60}"))
}

struct Writer<'a> {
    out: &'a mut String,
    first: bool,
}

impl<'a> Writer<'a> {
    fn new(out: &'a mut String) -> Self {
        Self { out, first: true }
    }

    fn key(&mut self, key: &str) {
        if !self.first {
            self.out.push(',');
        }
        self.first = false;
        self.out.push_str(key);
        self.out.push('=');
    }

    fn put(&mut self, key: &str, value: impl std::fmt::Display) {
        self.key(key);
        // Writing to a string cannot fail.
        let _ = write!(self.out, "{value}");
    }
}

impl Fields for Writer<'_> {
    fn number(&mut self, key: &str, value: &mut i32) {
        self.put(key, *value);
    }

    fn unless(&mut self, key: &str, usual: i32, value: &mut i32) {
        if *value != usual {
            self.put(key, *value);
        }
    }

    fn truth(&mut self, key: &str, value: &mut bool) {
        self.put(key, *value);
    }

    fn flag(&mut self, key: &str, usual: bool, value: &mut bool) {
        if *value != usual {
            self.put(key, *value);
        }
    }

    fn text(&mut self, key: &str, value: &mut Arc<str>) {
        self.put(key, &**value);
    }

    fn kind(&mut self, key: &str, value: &mut SiteType) {
        self.put(key, value.name());
    }

    fn group(&mut self, _: &str, present: bool) -> bool {
        present
    }
}

/// Reads fields in order. The first problem is kept until [`Reader::finish`].
struct Reader<'a> {
    rest: &'a str,
    problem: Option<String>,
}

impl<'a> Reader<'a> {
    fn new(rest: &'a str) -> Self {
        Self { rest, problem: None }
    }

    /// Takes the value of `key` if it comes next. It ends at a comma that starts another field.
    fn take(&mut self, key: &str) -> Option<&'a str> {
        let value = self.rest.strip_prefix(key)?.strip_prefix('=')?;
        let starts_field = |text: &str| {
            let name = text.trim_start_matches(|c: char| c.is_ascii_alphanumeric());
            name.len() < text.len() && name.starts_with('=')
        };
        let mut commas = value.match_indices(',').map(|(index, _)| index);
        let end = commas.find(|&index| starts_field(&value[index + 1..])).unwrap_or(value.len());
        self.rest = value.get(end + 1..).unwrap_or_default();
        Some(&value[..end])
    }

    fn fail(&mut self, key: &str) {
        let rest = self.rest;
        self.problem.get_or_insert_with(|| format!("no usable {key} before: {rest:.60}"));
    }

    fn parse<T: std::str::FromStr>(&mut self, key: &str, needed: bool, value: &mut T) {
        match self.take(key).map(str::parse) {
            Some(Ok(read)) => *value = read,
            None if !needed => {}
            _ => self.fail(key),
        }
    }

    fn finish(self) -> Result<(), String> {
        match self.problem {
            Some(problem) => Err(problem),
            None if self.rest.is_empty() => Ok(()),
            None => Err(format!("unexpected field: {:.60}", self.rest)),
        }
    }
}

impl Fields for Reader<'_> {
    fn number(&mut self, key: &str, value: &mut i32) {
        self.parse(key, true, value);
    }

    fn unless(&mut self, key: &str, _: i32, value: &mut i32) {
        self.parse(key, false, value);
    }

    fn truth(&mut self, key: &str, value: &mut bool) {
        self.parse(key, true, value);
    }

    fn flag(&mut self, key: &str, _: bool, value: &mut bool) {
        self.parse(key, false, value);
    }

    fn text(&mut self, key: &str, value: &mut Arc<str>) {
        match self.take(key) {
            Some(text) => *value = text.into(),
            None => self.fail(key),
        }
    }

    fn kind(&mut self, key: &str, value: &mut SiteType) {
        match self.take(key).map(SiteType::from_name) {
            Some(Some(kind)) => *value = kind,
            _ => self.fail(key),
        }
    }

    fn group(&mut self, key: &str, _: bool) -> bool {
        self.rest.strip_prefix(key).is_some_and(|rest| rest.starts_with('='))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lines from real recordings and, for actions that none contains, from the Java source.
    const MOVES: &[&str] = &[
        "[Move:mover=1,from=4,to=4,actions=[Add:type=Cell,to=4,what=1,decision=true]]",
        "[Move:mover=0,from=0,to=0,actions=[Add:type=Vertex,to=0,level=1,what=3,stack=true]]",
        "[Move:mover=2,actions=[Pass:decision=true,forced=true]]",
        "[Move:mover=2,actions=[Pass:,forced=true]]",
        "[Move:mover=2,actions=[Pass:]]",
        "[Move:mover=1,from=8,to=9,actions=[Select:typeFrom=Cell,from=8,decision=true]]",
        "[Move:mover=1,from=8,to=9,state=1,oriented=false,edge=3,levelMin=1,levelMax=2,actions=\
         [Move:typeFrom=Cell,from=8,levelFrom=1,typeTo=Cell,to=9,levelTo=0,state=2,decision=true],\
         [Remove:type=Cell,to=5,applied=false],[Remove:to=6,applied=false],[SetPending:]]",
        "[Move:mover=1,from=0,to=0,actions=[Note:message=Pay 1, 2 or 3,to=4],\
         [RememberValue:name=null,value=0],[ForgetValue:name=Rows,value=-1]]",
        "[Move:mover=3,from=0,to=0,actions=[Move:mover=1,from=2,to=2,actions=\
         [Set:type=Cell,var=2,value=9,decision=true]],[SetScore:player=1,score=5,add=true]]",
    ];

    #[test]
    fn writes_what_it_reads() {
        for text in MOVES {
            assert_eq!(read_move(text).map(|m| write_move(&m)).as_deref(), Ok(*text));
        }
    }

    #[test]
    fn explains_bad_text() {
        for (text, problem) in [
            ("", "expected matching brackets"),
            ("[Move:mover=1,actions=[Pass:]", "expected matching brackets"),
            ("[Move:mover=1]", "a move without actions"),
            ("[Move:mover=one,actions=[Pass:]]", "no usable mover"),
            ("[Move:mover=1,actions=[Dance:]]", "unknown action"),
            ("[Move:mover=1,actions=[SetTemp:temp=99999999999]]", "no usable temp"),
            ("[Move:mover=1,actions=[Pass:speed=4]]", "unexpected field"),
        ] {
            let found = read_move(text).expect_err(text);
            assert!(found.contains(problem), "{text}: {found}");
        }
        let deep = "[Move:mover=1,actions=".repeat(50) + &"]".repeat(50);
        assert!(read_move(&deep).is_err());
    }
}
