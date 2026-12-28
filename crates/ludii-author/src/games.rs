//! Plays a game many times and says how it went.

use std::fmt;

use ludii_ai::Search;
use ludii_app::chance::Dice;
use ludii_app::load::Loaded;
use ludii_core::budget::{Budget, CancelFlag};
use ludii_core::error::{Error, ErrorKind};
use ludii_core::play::Ending;
use serde::Serialize;

use crate::playing::{Playing, dice, players};
use crate::position::{is_puzzle, items};
use crate::puzzle;
use crate::scenario;

/// How many games to play, and how much work to put into them.
#[derive(Clone, Copy, Debug)]
pub struct Plan {
    /// Games in which every move is made at random.
    pub random: usize,
    /// Games that the computer opponent plays against itself.
    pub computer: usize,
    /// Decides all chance.
    pub seed: u64,
    /// The work that the games at random may take together. The computer thinks for a sixteenth
    /// of it.
    pub work: u64,
}

/// The work that all of the games may take, unless the author says otherwise.
pub const USUAL_WORK: u64 = 800_000_000;
/// The part of the work that one game may take, if there are enough of them.
const SHARE: u64 = 8;
/// The least work with which the computer thinks about a move.
const LEAST_THOUGHT: u64 = 3_000_000;
/// The most positions that one game goes through.
const MOST_TURNS: usize = 3_000;
/// How many of the last moves are told that led to something.
const TOLD: usize = 6;
/// Stands for the moves before them.
const DOTS: &str = "... ";

impl Default for Plan {
    fn default() -> Self {
        Self { random: 100, computer: 2, seed: 1, work: USUAL_WORK }
    }
}

/// How often something happened, and where it was first seen.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Seen {
    /// How often.
    pub times: usize,
    /// In how many of the games.
    pub games: usize,
    /// The moves that led to the first time, and what happened then.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first: Option<String>,
    /// The position before that, as steps for a scenario.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub setup: Vec<String>,
}

/// What came of several games played in the same way.
#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Results {
    /// How many games were played.
    pub games: usize,
    /// How many of them each player won, with what the player is called.
    pub wins: Vec<(String, usize)>,
    /// How many were a draw, or were lost in a game for one player. A puzzle is lost if no place can
    /// get another answer.
    pub draws: usize,
    /// How many went on until the limit of turns or moves that every game has.
    pub limited: usize,
    /// How many were broken off because they took too much work.
    pub broken_off: usize,
    /// Rules that cannot be carried out, which ended a game.
    pub failed: Seen,
    /// The lengths of the games that came to an end, in moves: shortest, middle and longest.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub length: Option<[usize; 3]>,
    /// How many moves there were to choose from on average.
    pub choices: f64,
    /// The most moves that there were to choose from.
    pub most_choices: usize,
    /// Positions in which a player had no move and had to pass.
    pub no_move: Seen,
    /// Moves other than passes that left everything as it was.
    pub no_change: Seen,
}

/// Collects the results of games.
struct Tally<'a> {
    loaded: &'a Loaded,
    results: Results,
    wins: Vec<usize>,
    lengths: Vec<usize>,
    offered: usize,
    decisions: usize,
}

/// Plays games at random.
pub fn at_random(loaded: &Loaded, plan: Plan) -> Results {
    let mut tally = Tally::new(loaded);
    let mut left = plan.work;
    for number in 0..plan.random {
        let mut luck = dice(plan.seed.wrapping_add(number as u64));
        let mut picks = luck.split();
        let choose = |playing: &Playing<'_>, _: &Budget| {
            if is_puzzle(playing.game()) {
                let open: Vec<usize> = puzzle::open(playing).into_values().flatten().collect();
                let pick = (!open.is_empty()).then(|| open[Playing::pick(&mut picks, open.len())]);
                return Some(pick.into_iter().collect());
            }
            let choices = playing.choices().into_iter().filter(|own| !own.is_empty());
            Some(choices.map(|own| own[Playing::pick(&mut picks, own.len())]).collect())
        };
        let allowed = (left / SHARE).max(plan.work / (4 * plan.random as u64)).min(left);
        left -= tally.play(luck, allowed, choose);
        if left == 0 {
            break;
        }
    }
    tally.finish()
}

/// Lets the computer opponent play against itself. Nothing if it cannot play the game.
pub fn by_computer(loaded: &Loaded, plan: Plan) -> Option<Results> {
    ludii_ai::can_play(&loaded.game).ok()?;
    if loaded.game.games().any(is_puzzle) {
        return None;
    }
    let mut tally = Tally::new(loaded);
    let share = plan.work / 16 / (plan.computer as u64).max(1);
    for number in 0..plan.computer {
        let mut luck = dice(plan.seed.wrapping_add(1_000_003).wrapping_add(number as u64));
        let mut thoughts = luck.split();
        // A sixteenth of what is left goes into each move, but never so little that it is worthless.
        // Once nothing is left, the rest of the game is played at random.
        let mut left = share;
        let choose = |playing: &Playing<'_>, _: &Budget| {
            let choices = playing.choices().into_iter().filter(|own| !own.is_empty());
            let mut chosen = vec![];
            for own in choices {
                if own.len() == 1 || left < LEAST_THOUGHT {
                    chosen.push(own[Playing::pick(&mut thoughts, own.len())]);
                    continue;
                }
                let work = (left / 16).max(LEAST_THOUGHT);
                left -= work;
                let mover = playing.legal()[own[0]].mover;
                let mut search = Search::new(playing.trial.seat_of(mover));
                let cancel = CancelFlag::new();
                // Positions that are only thought about do not show that a rule comes into effect.
                let probes = || loaded.game.games().flat_map(|game| &game.probes);
                let counts: Vec<_> = probes().map(|rule| (rule.asked(), rule.gave())).collect();
                search.think(&loaded.game, &playing.trial, &mut thoughts, work, &cancel);
                let best = search.best(&loaded.game, &playing.trial);
                probes().zip(counts).for_each(|(rule, (asked, gave))| rule.put_back(asked, gave));
                chosen.push(best?);
            }
            Some(chosen)
        };
        tally.play(luck, plan.work, choose);
    }
    Some(tally.finish())
}

impl<'a> Tally<'a> {
    fn new(loaded: &'a Loaded) -> Self {
        let results = Results::default();
        Self { loaded, results, wins: vec![], lengths: vec![], offered: 0, decisions: 0 }
    }

    /// Plays one game and returns the work it took.
    fn play(
        &mut self,
        luck: Dice,
        work: u64,
        mut choose: impl FnMut(&Playing<'_>, &Budget) -> Option<Vec<usize>>,
    ) -> u64 {
        let budget = Budget::new(work, CancelFlag::new());
        let spent = |budget: &Budget| work - if budget.is_spent() { 0 } else { budget.left() };
        self.results.games += 1;
        let mut playing = match Playing::start(self.loaded, luck, &budget) {
            Ok(playing) => playing,
            Err(error) => {
                self.break_off(&error, &[], None);
                return spent(&budget);
            }
        };
        let mut routes: Vec<String> = vec![];
        let (mut had_no_move, mut had_no_change) = (false, false);
        while !playing.trial.is_over() {
            let names = playing.names();
            let choices = playing.choices();
            for own in &choices {
                self.offered += own.len();
                self.decisions += 1;
                self.results.most_choices = self.results.most_choices.max(own.len());
            }
            if playing.must_pass() {
                let who = playing.movers().first().map_or(String::new(), |&who| names.player(who));
                self.results.no_move.count(
                    &mut had_no_move,
                    &routes,
                    &format!("{who} cannot move"),
                    Some(&playing),
                );
            }
            let chosen = choose(&playing, &budget);
            if chosen.as_ref().is_some_and(Vec::is_empty) {
                // No place of a puzzle can get another answer.
                self.results.draws += 1;
                self.lengths.push(routes.len());
                return spent(&budget);
            }
            let before = playing.clone();
            let made = chosen.map(|chosen| (playing.make(&chosen, &budget), chosen));
            let (Some((Ok(_), chosen)), true) = (&made, routes.len() < MOST_TURNS) else {
                match made {
                    Some((Err(error), _)) => self.break_off(&error, &routes, Some(&before)),
                    _ => self.results.broken_off += 1,
                }
                return spent(&budget);
            };
            let route = chosen.iter().map(|&at| names.route(&before.legal()[at]));
            let route = route.collect::<Vec<_>>().join("+");
            if changed_nothing(&before, &playing, chosen) {
                self.results.no_change.count(&mut had_no_change, &routes, &route, Some(&before));
            }
            routes.push(route);
        }
        self.end(&playing, routes.len());
        spent(&budget)
    }

    fn break_off(&mut self, error: &Error, routes: &[String], at: Option<&Playing<'_>>) {
        if *error.kind() == ErrorKind::TooMuchWork {
            self.results.broken_off += 1;
        } else {
            self.results.failed.count(&mut false, routes, error.message(), at);
        }
    }

    fn end(&mut self, playing: &Playing<'_>, length: usize) {
        self.lengths.push(length);
        let standing = playing.trial.standing();
        let Some(outcome) = standing.outcome else { return };
        if outcome.ending != Ending::Natural {
            self.results.limited += 1;
            return;
        }
        match usize::try_from(outcome.winner) {
            Ok(winner) if (1..=players(self.loaded)).contains(&winner) => {
                self.wins.resize(self.wins.len().max(winner + 1), 0);
                self.wins[winner] += 1;
            }
            _ => self.results.draws += 1,
        }
    }

    fn finish(mut self) -> Results {
        self.wins.resize(players(self.loaded) + 1, 0);
        let look = &self.loaded.looks[0];
        let game = self.loaded.game.games().next();
        let name = |number: usize| match game {
            Some(game) => {
                let words = ludii_app::words::Words { game, look };
                words.player(i32::try_from(number).unwrap_or(0))
            }
            None => format!("Player {number}"),
        };
        self.results.wins =
            self.wins.iter().enumerate().skip(1).map(|(n, &wins)| (name(n), wins)).collect();
        self.lengths.sort_unstable();
        if let (Some(&first), Some(&last)) = (self.lengths.first(), self.lengths.last()) {
            self.results.length = Some([first, self.lengths[self.lengths.len() / 2], last]);
        }
        let average = self.offered as f64 / self.decisions.max(1) as f64;
        self.results.choices = (average * 10.0).round() / 10.0;
        self.results
    }
}

/// Whether a move that is no pass has left everything as it was, except whose turn it is.
fn changed_nothing(before: &Playing<'_>, after: &Playing<'_>, chosen: &[usize]) -> bool {
    let is_idle = |&at: &usize| before.legal()[at].is_pass() || before.legal()[at].is_swap();
    if chosen.iter().any(is_idle) || after.trial.is_over() || before.is_together() {
        return false;
    }
    if before.trial.round() != after.trial.round() {
        return false;
    }
    let (old, new) = (&before.trial.play(), &after.trial.play());
    // A turn that has several steps can begin with one that is only remembered.
    let same_turn = old.state.turn.mover == new.state.turn.mover;
    !same_turn
        && items(before.game(), old) == items(after.game(), new)
        && old.standing.scores == new.standing.scores
        && old.state.players.order_has_changed() == new.state.players.order_has_changed()
        && old.state.pot == new.state.pot
        && old.state.turn.counter == new.state.turn.counter
        && (1..=before.game().layout.features().players).all(|player| {
            old.state.players.amount(player) == new.state.players.amount(player)
                && old.state.players.value(player) == new.state.players.value(player)
                && old.state.players.phase(player) == new.state.players.phase(player)
        })
}

impl Seen {
    /// Counts something that happened after some moves. `in_game` says whether this game had it
    /// already.
    fn count(
        &mut self,
        in_game: &mut bool,
        routes: &[String],
        what: &str,
        at: Option<&Playing<'_>>,
    ) {
        self.times += 1;
        self.games += usize::from(!std::mem::replace(in_game, true));
        if self.first.is_none() {
            self.setup = at.map(scenario::setup).unwrap_or_default();
        }
        self.first.get_or_insert_with(|| match routes {
            [] => format!("at the start: {what}"),
            routes => {
                let from = routes.len().saturating_sub(TOLD);
                let dots = if from > 0 { DOTS } else { "" };
                let last = routes[from..].join(", ");
                format!("after {} moves ({dots}{last}): {what}", routes.len())
            }
        });
    }
}

impl Results {
    /// How the games ended, in one line.
    pub fn in_short(&self) -> String {
        let part = |count: usize| format!("{count} ({}%)", count * 100 / self.games.max(1));
        let wins = self.wins.iter().map(|(name, wins)| match self.wins.len() {
            1 => format!("solved {}", part(*wins)),
            _ => format!("{name} won {}", part(*wins)),
        });
        let mut parts: Vec<String> = wins.collect();
        let draws = if self.wins.len() == 1 { "not solved" } else { "draws" };
        parts.push(format!("{draws} {}", part(self.draws)));
        if self.limited > 0 {
            parts.push(format!("stopped by the limit of turns {}", part(self.limited)));
        }
        if self.broken_off > 0 {
            parts.push(format!("broken off as too long {}", part(self.broken_off)));
        }
        if self.failed.times > 0 {
            parts.push(format!("failed {}", part(self.failed.times)));
        }
        parts.join(", ")
    }
}

impl fmt::Display for Results {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "  {}", self.in_short())?;
        if let Some([shortest, middle, longest]) = self.length {
            let length = match shortest == longest {
                true => format!("{shortest} moves long"),
                false => format!("{shortest} to {longest} moves long, half of them up to {middle}"),
            };
            let (choices, most) = (self.choices, self.most_choices);
            writeln!(f, "  {length}; {choices} moves to choose from on average, {most} at most")?;
        }
        for (seen, what) in [
            (&self.no_move, "a player had no move and had to pass"),
            (&self.no_change, "a move changed nothing"),
            (&self.failed, "the rules could not be carried out"),
        ] {
            if let Some(first) = &seen.first {
                writeln!(
                    f,
                    "  {what} {} times, in {} of the games; first {first}",
                    seen.times, seen.games
                )?;
                if first.contains(DOTS) && !seen.setup.is_empty() {
                    writeln!(
                        f,
                        "    --json gives that position as \"setup\", the steps of a scenario"
                    )?;
                }
            }
        }
        Ok(())
    }
}
