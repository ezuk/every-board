//! Replays the operations that `tools/oracle/StateProbe.java` applied to Java's state and compares
//! everything it observed. One file per game, whose format is described in that tool.

use std::collections::HashMap;
use std::fmt::{Display, Formatter};
use std::sync::Arc;

use ludii_core::state::{Change, Features, Layout, Location, Piece, SiteType, State};

use super::words::{Words, read_layout};

/// What one file covered.
#[derive(Debug, Default)]
pub(super) struct Tally {
    operations: usize,
    comparisons: usize,
    /// Questions that Java answers with an exception. Ours must answer them somehow.
    refused: usize,
    positions: usize,
    situations: usize,
    /// Sequences that ended early because Java threw.
    threw: usize,
}

impl Display for Tally {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        let Tally { operations, comparisons, refused, positions, situations, threw } = self;
        write!(
            f,
            "{operations} operations, {comparisons} comparisons, {refused} refused by Java, "
        )?;
        write!(f, "{positions} positions, {situations} situations, {threw} threw")
    }
}

/// A list as the probe writes it.
fn list<T: Display>(items: impl IntoIterator<Item = T>) -> String {
    let text = items.into_iter().map(|i| i.to_string()).collect::<Vec<_>>().join(",");
    if text.is_empty() { "-".into() } else { text }
}

fn number(value: impl Display) -> String {
    value.to_string()
}

fn yes(value: bool) -> String {
    number(u8::from(value))
}

/// The answer to one query line.
fn observe(run: &Run<'_>, query: &Words) -> Result<String, String> {
    let state = &run.state;
    let container = || {
        let index = query.get(1)?;
        state.container(index).ok_or_else(|| format!("no container {index}"))
    };
    Ok(match query.text(0)? {
        "g" => {
            let (c, kind, site) = (container()?, query.kind(3)?, query.get(4)?);
            match query.text(2)? {
                "what" => number(c.what(kind, site)),
                "who" => number(c.who(kind, site)),
                "state" => number(c.state(kind, site)),
                "rotation" => number(c.rotation(kind, site)),
                "value" => number(c.value(kind, site)),
                "count" => number(c.count(kind, site)),
                "size" => number(c.stack_size(kind, site)),
                "empty" => yes(c.is_empty(kind, site)),
                other => return Err(format!("unknown field `{other}`")),
            }
        }
        "l" => {
            let (c, kind, site) = (container()?, query.kind(3)?, query.get(4)?);
            let level = query.get(5)?;
            number(match query.text(2)? {
                "what" => c.what_at(kind, site, level),
                "who" => c.who_at(kind, site, level),
                "state" => c.state_at(kind, site, level),
                "rotation" => c.rotation_at(kind, site, level),
                "value" => c.value_at(kind, site, level),
                other => return Err(format!("unknown field `{other}`")),
            })
        }
        "e" => list(container()?.empty_sites(query.kind(2)?)),
        "p" => yes(container()?.is_playable(query.get(2)?)),
        "h" => yes(container()?.is_hidden(
            query.kind(2)?,
            query.get(3)?,
            query.get(4)?,
            query.get(5)?,
            query.secret(6)?,
        )),
        "d" => {
            let kind = query.kind(2)?.ok_or("no site type")?;
            let end: u32 = query.get(4)?;
            list(container()?.values(kind, query.get(3)?).filter(|&v| v < end))
        }
        "resolved" => {
            let kind = query.kind(2)?.ok_or("no site type")?;
            yes(container()?.is_resolved(kind, query.get(3)?))
        }
        "o" => list(state.owned.sites(query.get(1)?)),
        "oc" => list(state.owned.component_sites(query.get(1)?, query.get(2)?)),
        "op" => {
            let locations = state.owned.locations(query.get(1)?, query.get(2)?);
            list(locations.iter().map(|l| format!("{}:{}", l.site, l.level)))
        }
        "ol" => list(state.owned.levels(query.get(1)?, query.get(2)?, query.get(3)?)),
        "t" => {
            let (track, what) = (query.get(1)?, query.get(2)?);
            let at = state.tracks.positions_with(track, what);
            list(at.map(|p| format!("{p}:{}", state.tracks.count(track, what, p))))
        }
        "tl" => {
            let (track, site) = (query.get(1)?, query.get(2)?);
            let all = state.tracks.positions_of(track, site);
            let after = state.tracks.positions_after(track, site, query.get(3)?);
            format!("{}/{}", list(all), list(after))
        }
        "s" => scalar(run, query)?,
        other => return Err(format!("unknown query `{other}`")),
    })
}

fn scalar(run: &Run<'_>, query: &Words) -> Result<String, String> {
    let state = &run.state;
    let (turn, players, memory) = (&state.turn, &state.players, &state.memory);
    let player = || query.get::<usize>(2);
    Ok(match query.text(1)? {
        "mover" => number(turn.mover),
        "next" => number(turn.next),
        "prev" => number(turn.prev),
        "counter" => number(turn.counter),
        "temp" => number(state.temp()),
        "pending" => list(state.pending.values()),
        "ispending" => yes(!state.pending.values().is_empty()),
        "pot" => number(state.pot),
        "allequal" => yes(state.dice.all_equal),
        "passes" => number(turn.passes),
        "numturn" => number(turn.number),
        "sameturn" => number(turn.same_player_turns),
        "trump" => number(state.trump),
        "decided" => number(memory.decided),
        "votes" => list(&memory.votes),
        "propositions" => list(&memory.propositions),
        "remember" => list(memory.values()),
        "names" => list(memory.names()),
        "named" => list(memory.named(query.text(2)?)),
        "mapvalue" => number(memory.named_value(query.text(2)?)),
        "note" => memory.note(query.get(2)?, query.get(3)?).unwrap_or("-").into(),
        "dominoes" => list(&memory.dominoes),
        "toremove" => list(memory.to_remove()),
        "changed" => yes(players.order_has_changed()),
        "active" => yes(run.active >> player()? & 1 != 0),
        "triggered" => yes(players.is_triggered(player()?)),
        "stalemated" => yes(players.is_stalemated(player()?)),
        "amount" => number(players.amount(player()?)),
        "phase" => number(players.phase(player()?)),
        "value" => number(players.value(player()?)),
        "order" => number(players.current_order(player()?)),
        "original" => players.original_order(player()?).map_or("!".into(), number),
        "agent" => players.agent(player()?).map_or("-1".into(), number),
        "team" => players.team(player()?).map_or("-1".into(), number),
        "sum" => number(state.dice.sum.get(player()?).copied().unwrap_or(0)),
        "die" => list(state.dice.current.get(player()?).into_iter().flatten()),
        "visited" => yes(memory.is_visited(query.get(2)?)),
        other => return Err(format!("unknown value `{other}`")),
    })
}

fn change(op: &Words, from: usize) -> Result<Change, String> {
    Ok(Change {
        who: op.get(from)?,
        what: op.get(from + 1)?,
        count: op.get(from + 2)?,
        state: op.get(from + 3)?,
        rotation: op.get(from + 4)?,
        value: op.get(from + 5)?,
    })
}

/// Applies an operation to one container and returns what Java's method returned.
fn apply_to_container(state: &mut State, op: &Words) -> Result<Option<i32>, String> {
    let name = op.text(1)?;
    let index = op.get(2)?;
    let c = state.container_mut(index).ok_or_else(|| format!("no container {index}"))?;
    match name {
        "set" => c.set_site(op.kind(3)?, op.get(4)?, change(op, 5)?),
        "setl" => c.set_level(op.get(3)?, op.get(4)?, change(op, 5)?),
        "add" => c.add(op.kind(3)?, op.get(4)?, op.get(5)?, op.get(6)?),
        "addp" => c.add_piece(
            op.kind(3)?,
            op.get(4)?,
            Piece {
                what: op.get(5)?,
                who: op.get(6)?,
                state: op.get(7)?,
                rotation: op.get(8)?,
                value: op.get(9)?,
            },
        ),
        "insert" => c.insert(
            op.kind(3)?,
            op.get(4)?,
            op.get(5)?,
            Piece {
                what: op.get(6)?,
                who: op.get(7)?,
                state: op.get(8)?,
                rotation: op.get(9)?,
                value: op.get(10)?,
            },
        ),
        "rem" => return Ok(Some(c.remove(op.kind(3)?, op.get(4)?))),
        "remat" => return Ok(Some(c.remove_at(op.kind(3)?, op.get(4)?, op.get(5)?))),
        "remc" => return Ok(Some(c.remove_shifting(op.get(3)?, op.get(4)?))),
        "remstack" => c.remove_stack(op.kind(3)?, op.get(4)?),
        "setcount" => c.set_count(op.get(3)?, op.get(4)?),
        "setvalue" => c.set_value(op.get(3)?, op.get(4)?),
        "playable" => c.set_playable(op.get(3)?, op.flag(4)?),
        "empty" => c.set_empty(op.kind(3)?, op.get(4)?, op.flag(5)?),
        "hide" => c.set_hidden(
            op.kind(3)?,
            op.get(4)?,
            op.get(5)?,
            op.get(6)?,
            op.secret(7)?,
            op.flag(8)?,
        ),
        "decide" | "toggle" | "reset" => {
            let kind = op.kind(3)?.ok_or("no site type")?;
            let (var, value) = (op.get(4)?, op.get(5)?);
            match name {
                "decide" => c.decide(kind, var, value),
                "toggle" => c.toggle(kind, var, value),
                _ => c.reset_variable(kind, var, value),
            }
        }
        other => return Err(format!("unknown operation `{other}`")),
    }
    Ok(None)
}

/// Applies the operation on an `op` line.
fn apply(run: &mut Run<'_>, op: &Words) -> Result<Option<i32>, String> {
    let Run { state, active, scores, .. } = run;
    let name = op.text(1)?;
    let location = || -> Result<Location, String> {
        let kind = op.kind(6)?.unwrap_or(SiteType::Cell);
        Ok(Location { site: op.get(4)?, level: op.get::<i32>(5)?.max(0), kind })
    };
    match name {
        "oadd" => state.owned.add(op.get(2)?, op.get(3)?, location()?),
        "orem" => state.owned.remove(op.get(2)?, op.get(3)?, op.get(4)?, op.kind(6)?),
        "oremat" => {
            state.owned.remove_at(op.get(2)?, op.get(3)?, op.get(4)?, op.get(5)?, op.kind(6)?);
        }
        "oremq" => state.owned.remove_at_quietly(
            op.get(2)?,
            op.get(3)?,
            op.get(4)?,
            op.get(5)?,
            op.kind(6)?,
        ),
        "tadd" => state.tracks.add(op.get(2)?, op.get(3)?, op.get(4)?, op.get(5)?),
        "trem" => state.tracks.add(op.get(2)?, op.get(3)?, -op.get::<i32>(4)?, op.get(5)?),
        "mover" => state.turn.mover = op.get(2)?,
        "next" => state.turn.next = op.get(2)?,
        "prev" => state.turn.prev = op.get(2)?,
        "active" => {
            let player = 1u32.checked_shl(op.get(2)?).ok_or("no such player")?;
            *active = if op.flag(3)? { *active | player } else { *active & !player };
        }
        "inactive" => *active = 0,
        "trigger" => state.players.set_triggered(op.get(2)?, op.flag(3)?),
        "cleartriggers" => state.players.clear_triggers(),
        "stalemate" => state.players.set_stalemated(op.get(2)?, op.flag(3)?),
        "clearstalemates" => state.players.clear_stalemates(),
        "temp" => state.set_temp(op.get(2)?),
        "pending" => state.pending.set(op.get(2)?),
        "unpend" => state.pending.remove(op.get(2)?),
        "reboot" => state.pending.clear(),
        "restore" => {
            state.pending.clear();
            let (first, second) = (op.get(2)?, op.get(3)?);
            state.pending.set(first);
            if second != first {
                state.pending.set(second);
            }
        }
        "pot" => state.pot = op.get(2)?,
        "trump" => state.trump = op.get(2)?,
        "amount" => state.players.set_amount(op.get(2)?, op.get(3)?),
        "counter" => state.turn.counter = op.get(2)?,
        "countup" => state.turn.counter += 1,
        "countdown" => state.turn.counter -= 1,
        "phase" => state.players.set_phase(op.get(2)?, op.get(3)?),
        "value" => state.players.set_value(op.get(2)?, op.get(3)?),
        "mapvalue" => state.memory.set_named_value(op.text(2)?, op.get(3)?),
        "note" => state.memory.add_note(op.get(2)?, op.get(3)?, op.text(4)?),
        "visit" => state.memory.set_visited(op.get(2)?, true),
        "unvisit" => state.memory.set_visited(op.get(2)?, false),
        "clearvisited" => state.memory.clear_visited(),
        "toremove" => state.memory.add_to_remove(op.get(2)?),
        "keep" => state.memory.keep(op.get(2)?),
        "cleartoremove" => state.memory.clear_to_remove(),
        "team" => state.players.set_team(op.get(2)?, op.get(3)?),
        "swap" => state.players.swap_order(op.get(2)?, op.get(3)?),
        "numturn" => state.turn.number = op.get(2)?,
        "sameturn" => state.turn.same_player_again(),
        "sameturn0" => state.turn.new_turn(),
        "pass" => state.turn.count_pass(op.flag(2)?),
        "sumdice" => {
            let hand: usize = op.get(3)?;
            *state.dice.sum.get_mut(hand).ok_or("no such dice hand")? += op.get::<i32>(2)?;
        }
        "die" => {
            let (die, hand): (usize, usize) = (op.get(3)?, op.get(4)?);
            let faces = state.dice.current.get_mut(hand).ok_or("no such dice hand")?;
            *faces.get_mut(die).ok_or("no such die")? = op.get(2)?;
        }
        "allequal" => state.dice.all_equal = op.flag(2)?,
        "vote" => state.memory.votes.push(op.get(2)?),
        "propose" => state.memory.propositions.push(op.get(2)?),
        "clearvotes" => {
            state.memory.votes.clear();
            state.memory.propositions.clear();
        }
        "decided" => state.memory.decided = op.get(2)?,
        "remember" => state.memory.remember(None, op.get(2)?),
        "forget" => state.memory.forget(None, op.get(2)?),
        "rememberin" => state.memory.remember(Some(op.text(2)?), op.get(3)?),
        "forgetin" => state.memory.forget(Some(op.text(2)?), op.get(3)?),
        "score" => {
            let player: usize = op.get(2)?;
            *scores.get_mut(player).ok_or("no such player")? = op.get(3)?;
        }
        "store" => state.store_position(),
        _ => return apply_to_container(state, op),
    }
    Ok(None)
}

/// Java hashes and our keys, to be matched one to one.
#[derive(Default)]
struct Pairs {
    ours: HashMap<i64, u64>,
    java: HashMap<u64, i64>,
}

impl Pairs {
    fn matches(&mut self, java: i64, ours: u64) -> Result<(), String> {
        let known = *self.ours.entry(java).or_insert(ours);
        if known != ours {
            return Err("Java says this equals an earlier one, we say it differs".into());
        }
        if *self.java.entry(ours).or_insert(java) != java {
            return Err("we say this equals an earlier one, Java says it differs".into());
        }
        Ok(())
    }
}

/// The state of one sequence, with what Java last said about each query.
#[derive(Clone)]
struct Run<'a> {
    state: State,
    /// A bit for each player still in the game.
    active: u32,
    scores: Vec<i32>,
    java: Vec<&'a str>,
}

/// The progress through one probe file.
#[derive(Default)]
struct Replay<'a> {
    features: Features,
    layout: Option<Arc<Layout>>,
    queries: Vec<Words<'a>>,
    run: Option<Run<'a>>,
    saved: Vec<Run<'a>>,
    returned: Option<i32>,
    /// Whether Java's results for the last step have not all been read yet.
    open: bool,
    ended: bool,
    positions: Pairs,
    situations: Pairs,
    tally: Tally,
    /// Where we are, for messages.
    sequence: usize,
    step: usize,
    steps: usize,
    last: &'a str,
}

impl<'a> Replay<'a> {
    fn line(&mut self, line: &'a str) -> Result<(), String> {
        let words = Words::of(line);
        let first = words.text(0)?;
        if self.ended || (self.open && matches!(first, "seq" | "op" | "end")) {
            return Err(format!("unexpected `{line}`"));
        }
        match first {
            "game" => {}
            "layout" => read_layout(&mut self.features, &words)?,
            "q" => self.queries.push(Words(words.0[1..].to_vec())),
            "seq" => self.start()?,
            "op" => self.operate(line, &words)?,
            "r" => {
                let (ours, java) = (self.returned.take(), words.get(1)?);
                if ours != Some(java) {
                    return Err(format!("returned {ours:?}, Java {java}"));
                }
            }
            "v" => {
                let run = self.run.as_mut().ok_or("value before a sequence")?;
                let query: usize = words.get(1)?;
                *run.java.get_mut(query).ok_or("no such query")? = words.text(2)?;
            }
            "H" => {
                self.compare(&words)?;
                self.open = false;
            }
            "threw" => {
                self.tally.threw += 1;
                (self.open, self.returned) = (false, None);
            }
            "end" => {
                if (words.get(1)?, words.get(2)?) != (self.sequence, self.steps) {
                    return Err(format!("{} sequences of {} steps", self.sequence, self.steps));
                }
                self.ended = true;
            }
            other => return Err(format!("unknown line `{other}`")),
        }
        Ok(())
    }

    fn start(&mut self) -> Result<(), String> {
        let layout = match &self.layout {
            Some(layout) => layout,
            None => {
                let made = Layout::new(self.features.clone()).map_err(|e| e.to_string())?;
                self.layout.insert(Arc::new(made))
            }
        };
        self.run = Some(Run {
            state: State::new(Arc::clone(layout)),
            active: (1..=self.features.players).fold(0, |players, player| players | 1 << player),
            scores: vec![0; self.features.players + 1],
            java: vec![""; self.queries.len()],
        });
        self.saved.clear();
        self.sequence += 1;
        self.open = true;
        (self.step, self.last) = (0, "start");
        Ok(())
    }

    fn operate(&mut self, line: &'a str, words: &Words) -> Result<(), String> {
        let run = self.run.as_mut().ok_or("operation before a sequence")?;
        (self.step, self.steps, self.last) = (self.step + 1, self.steps + 1, line);
        self.open = true;
        self.returned = None;
        match words.text(1)? {
            "fork" => self.saved.push(run.clone()),
            "back" => *run = self.saved.pop().ok_or("nothing to go back to")?,
            _ => {
                self.returned = apply(run, words)?;
                self.tally.operations += 1;
            }
        }
        Ok(())
    }

    /// Compares everything once Java's lines for a step have all been read.
    fn compare(&mut self, words: &Words) -> Result<(), String> {
        let run = self.run.as_ref().ok_or("hash before a sequence")?;
        if let Some(ours) = self.returned {
            return Err(format!("returned {ours}, Java nothing"));
        }
        for (query, &java) in self.queries.iter().zip(&run.java) {
            let ours = observe(run, query)?;
            if java == "!" {
                self.tally.refused += 1;
                continue;
            }
            self.tally.comparisons += 1;
            if ours != java {
                return Err(format!("`{}` ours {ours}, Java {java}", query.0.join(" ")));
            }
        }
        let state = &run.state;
        self.positions
            .matches(words.get(1)?, state.positional_key())
            .map_err(|e| format!("position: {e}"))?;
        self.situations
            .matches(words.get(2)?, state.situational_key(run.active, &run.scores))
            .map_err(|e| format!("situation: {e}"))?;
        // Java stores a hash of 0 both before anything is stored and for some stored positions.
        let java: i64 = words.get(3)?;
        let known = self.positions.ours.get(&java).copied();
        let ours = state.memory.stored_key;
        if known != Some(ours) && !(java == 0 && ours == 0) {
            return Err("the stored position differs".into());
        }
        Ok(())
    }
}

/// Replays one probe file and reports the first difference.
pub(super) fn replay(text: &str) -> Result<Tally, String> {
    let mut replay = Replay::default();
    for (index, line) in text.lines().enumerate() {
        replay.line(line).map_err(|problem| {
            let Replay { sequence, step, last, .. } = replay;
            format!("line {}, sequence {sequence} step {step} `{last}`: {problem}", index + 1)
        })?;
    }
    if !replay.ended {
        return Err("the file has no end".into());
    }
    replay.tally.positions = replay.positions.ours.len();
    replay.tally.situations = replay.situations.ours.len();
    Ok(replay.tally)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reference;

    /// Replays the sample of Java's behaviour kept in the repository.
    #[test]
    fn matches_the_java_sample() {
        let folder = reference::root().join("fixtures/state");
        let mut files = 0;
        for entry in std::fs::read_dir(&folder).expect("the folder is there") {
            let path = entry.expect("the file is there").path();
            let text = reference::read(&path).unwrap();
            let tally = replay(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            assert!(tally.operations > 0);
            files += 1;
        }
        assert!(files > 0);
    }
}
