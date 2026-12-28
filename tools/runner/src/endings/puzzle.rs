//! `ludii endings solved`: finds solutions of the deduction puzzles, and writes plays that come to them
//! after wrong values, values ruled out and allowed again, and entries that are taken back.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use ludii_core::chance::Chance;
use ludii_core::game::{Match, MatchTrial};
use ludii_core::play::{Effect, Move};
use ludii_core::text::Library;

use super::play::{Play, apply, budget, built};
use super::{Need, choices, kept};
use crate::chance::JavaChance;
use crate::{pack, reference, suite};

/// The nodes of the first search. Each new search gets half as many again.
const FIRST_NODES: usize = 2_000;

/// A value for each of some sites.
type Values = BTreeMap<i32, i32>;

/// A puzzle as it starts.
struct Puzzle {
    game: Match,
    start: MatchTrial,
}

impl Puzzle {
    fn load(name: &str, choice: &str, library: &Library) -> Result<Self, String> {
        let game = built(name, choice, library)?;
        let mut chance = JavaChance::restore([0; 8]);
        let start = game.start(&mut chance, &budget()).map_err(|e| e.to_string())?;
        Ok(Self { game, start })
    }

    fn apply(&self, trial: &mut MatchTrial, choice: usize) -> Result<(), String> {
        apply(&self.game, trial, &mut JavaChance::restore([0; 8]), &[choice]).map(drop)
    }
}

/// The site and value that a move settles.
fn settles(m: &Move) -> Option<(i32, i32)> {
    match m.actions.first()?.effect {
        Effect::Solve { at, value } => Some((at.site, value)),
        _ => None,
    }
}

/// The site and value that a move rules in or out.
fn toggles(m: &Move) -> Option<(i32, i32)> {
    match m.actions.first()?.effect {
        Effect::Toggle { at, value } => Some((at.site, value)),
        _ => None,
    }
}

fn below(chance: &mut JavaChance, bound: usize) -> usize {
    chance.below(u32::try_from(bound).unwrap_or(u32::MAX)) as usize
}

fn pick<T: Copy>(chance: &mut JavaChance, from: &[T]) -> Option<T> {
    (!from.is_empty()).then(|| from[below(chance, from.len())])
}

fn shuffle<T>(chance: &mut JavaChance, items: &mut [T]) {
    for last in (1..items.len()).rev() {
        items.swap(last, below(chance, last + 1));
    }
}

/// A position of the search, and the moves still to try from it.
struct Node {
    trial: MatchTrial,
    choices: Vec<usize>,
}

/// The legal moves that settle the open site with the fewest of them. There are none if some open
/// site has no value left, or if no site is open.
fn narrowest(trial: &MatchTrial, settled: &Values, chance: &mut JavaChance) -> Vec<usize> {
    let mut open: BTreeMap<i32, Vec<usize>> = BTreeMap::new();
    for (at, m) in trial.legal().iter().enumerate() {
        if let Some((site, _)) = settles(m) {
            open.entry(site).or_default().push(at);
        } else if let Some((site, _)) = toggles(m) {
            open.entry(site).or_default();
        }
    }
    open.retain(|site, _| !settled.contains_key(site));
    let Some(fewest) = open.values().map(Vec::len).min() else {
        return vec![];
    };
    let narrow: Vec<&Vec<usize>> = open.values().filter(|moves| moves.len() == fewest).collect();
    let mut choices = narrow[below(chance, narrow.len())].clone();
    shuffle(chance, &mut choices);
    choices
}

/// Searches depth first until the puzzle says that it is solved, or the nodes run out.
fn search(
    puzzle: &Puzzle,
    nodes: usize,
    chance: &mut JavaChance,
) -> Result<Option<Values>, String> {
    let mut settled = Values::new();
    let choices = narrowest(&puzzle.start, &settled, chance);
    let mut stack = vec![Node { trial: puzzle.start.clone(), choices }];
    // The sites settled on the way to the node on top.
    let mut path = vec![];
    let mut visited = 0;
    while let Some(node) = stack.last_mut() {
        let Some(choice) = node.choices.pop() else {
            stack.pop();
            if let Some(site) = path.pop() {
                settled.remove(&site);
            }
            continue;
        };
        visited += 1;
        if visited > nodes {
            break;
        }
        let mut trial = node.trial.clone();
        let Some((site, value)) = trial.legal().get(choice).and_then(settles) else {
            continue;
        };
        puzzle.apply(&mut trial, choice)?;
        settled.insert(site, value);
        if trial.standing().winners == [1] {
            return Ok(Some(settled));
        }
        path.push(site);
        let choices = narrowest(&trial, &settled, chance);
        stack.push(Node { trial, choices });
    }
    Ok(None)
}

/// Searches again and again in another order, with more nodes each time, for about so many seconds.
fn solve(puzzle: &Puzzle, seconds: u64) -> Result<Option<Values>, String> {
    let start = std::time::Instant::now();
    let mut nodes = FIRST_NODES;
    for seed in 1_u64.. {
        let mut chance = JavaChance::restore(seed.to_le_bytes());
        if let Some(values) = search(puzzle, nodes, &mut chance)? {
            return Ok(Some(values));
        }
        if start.elapsed().as_secs() >= seconds {
            break;
        }
        nodes += nodes / 2;
    }
    Ok(None)
}

/// The most values for which Java keeps room for those below the lowest one.
const MOST_WITH_LOW_VALUES: i32 = 31;

/// The values that each site still allows, as the player has left them.
struct Entries(BTreeMap<i32, BTreeSet<i32>>);

impl Entries {
    fn new(start: &MatchTrial) -> Self {
        let mut allowed: BTreeMap<i32, BTreeSet<i32>> = BTreeMap::new();
        for (site, value) in start.legal().iter().filter_map(toggles) {
            allowed.entry(site).or_default().insert(value);
        }
        // Unless there are many values, a site also starts with those from 0 to below the lowest,
        // which no move can rule out. Such a site only shows a value that was entered.
        for values in allowed.values_mut() {
            if let (Some(&lowest), Some(&highest)) = (values.first(), values.last())
                && highest - lowest < MOST_WITH_LOW_VALUES
            {
                values.extend(0..lowest);
            }
        }
        Self(allowed)
    }

    /// The value that a site shows.
    fn shown(&self, site: i32) -> Option<i32> {
        let allowed = self.0.get(&site)?;
        allowed.first().copied().filter(|_| allowed.len() == 1)
    }

    fn allows(&self, site: i32, value: i32) -> bool {
        self.0.get(&site).is_some_and(|allowed| allowed.contains(&value))
    }

    fn settle(&mut self, site: i32, value: i32) {
        self.0.insert(site, BTreeSet::from([value]));
    }

    fn toggle(&mut self, site: i32, value: i32) {
        let allowed = self.0.entry(site).or_default();
        if !allowed.remove(&value) {
            allowed.insert(value);
        }
    }
}

/// The place of one of the moves that are wanted, picked by chance.
fn one_of(
    chance: &mut JavaChance,
    legal: &[Move],
    wanted: impl Fn(&Move) -> bool,
) -> Option<usize> {
    let found: Vec<usize> = (0..legal.len()).filter(|&at| wanted(&legal[at])).collect();
    pick(chance, &found)
}

/// Whether a value is not the one that the solution has at a site. A site without a value in the
/// solution may show 0, which is what the puzzle takes it for.
fn is_wrong(solution: &Values, site: i32, value: i32) -> bool {
    solution.get(&site).copied().unwrap_or(0) != value
}

/// A player who knows the solution, but takes wrong turns on the way to it.
struct Player<'a> {
    solution: &'a Values,
    entries: Entries,
    chance: JavaChance,
    /// How many more wrong values it may enter, and how many more values it may rule in or out.
    mistakes: usize,
    notes: usize,
    /// Values ruled out that it will allow again.
    ruled_out: Vec<(i32, i32)>,
}

impl Player<'_> {
    /// The place of the next move in the legal list.
    fn choose(&mut self, legal: &[Move]) -> Option<usize> {
        let roll = below(&mut self.chance, 100);
        if roll < 15 && self.mistakes > 0 {
            let solution = self.solution;
            let found = one_of(&mut self.chance, legal, |m| {
                settles(m).is_some_and(|(site, value)| is_wrong(solution, site, value))
            });
            if found.is_some() {
                self.mistakes -= 1;
                return found;
            }
        }
        if (15..30).contains(&roll)
            && self.notes > 0
            && let Some(found) = self.note(legal)
        {
            self.notes -= 1;
            return Some(found);
        }
        let right = one_of(&mut self.chance, legal, |m| {
            settles(m).is_some_and(|(site, value)| {
                self.solution.get(&site) == Some(&value) && self.entries.shown(site) != Some(value)
            })
        });
        right.or_else(|| self.erase(legal)).or_else(|| self.narrow(legal))
    }

    /// Allows a value again that was ruled out before, or rules another one out.
    fn note(&mut self, legal: &[Move]) -> Option<usize> {
        if !self.ruled_out.is_empty() && below(&mut self.chance, 2) == 0 {
            let at = below(&mut self.chance, self.ruled_out.len());
            let again = self.ruled_out.swap_remove(at);
            let found = legal.iter().position(|m| toggles(m) == Some(again));
            if found.is_some() {
                return found;
            }
        }
        let found = one_of(&mut self.chance, legal, |m| toggles(m).is_some())?;
        self.ruled_out.extend(toggles(&legal[found]));
        Some(found)
    }

    /// Takes a wrong value back, by allowing a second one beside it.
    fn erase(&mut self, legal: &[Move]) -> Option<usize> {
        let mut chance = self.chance.clone();
        let found = one_of(&mut chance, legal, |m| {
            toggles(m).is_some_and(|(site, value)| {
                let shown = self.entries.shown(site);
                shown.is_some_and(|shown| shown != value && is_wrong(self.solution, site, shown))
            })
        });
        self.chance = chance;
        found
    }

    /// Rules out a wrong value, or allows the right one again, where the solution is not shown
    /// yet. The rules always allow that, also when they refuse to enter the right value.
    fn narrow(&mut self, legal: &[Move]) -> Option<usize> {
        let mut chance = self.chance.clone();
        let found = one_of(&mut chance, legal, |m| {
            toggles(m).is_some_and(|(site, value)| {
                self.solution
                    .get(&site)
                    .is_some_and(|&right| self.entries.allows(site, value) != (value == right))
            })
        });
        self.chance = chance;
        found
    }

    /// Plays until the puzzle is solved and gives the choice of every turn.
    fn play(mut self, puzzle: &Puzzle) -> Result<Vec<Vec<usize>>, String> {
        let mut trial = puzzle.start.clone();
        let mut moves = vec![];
        let most = 20 * self.entries.0.len() + 100;
        while !trial.is_over() {
            let found = self.choose(trial.legal());
            let at = found.ok_or_else(|| format!("stuck after {} moves", moves.len()))?;
            if let Some((site, value)) = settles(&trial.legal()[at]) {
                self.entries.settle(site, value);
            } else if let Some((site, value)) = toggles(&trial.legal()[at]) {
                self.entries.toggle(site, value);
            }
            puzzle.apply(&mut trial, at)?;
            moves.push(vec![at]);
            if moves.len() > most {
                return Err("the play does not come to an end".into());
            }
        }
        match trial.standing().winners == [1] {
            true => Ok(moves),
            false => Err("the game ends without the puzzle solved".into()),
        }
    }
}

/// The values that `tools/oracle/puzzle-solutions.tsv` gives for a choice, if it has them.
fn known_solution(game: &str, choice: &str) -> Result<Option<Values>, String> {
    let key = match choice {
        "default" => game.to_owned(),
        _ => format!("{game}|{choice}"),
    };
    let rows = reference::rows(&reference::root().join("tools/oracle/puzzle-solutions.tsv"))?;
    let row = rows.iter().find(|row| row.first() == Some(&key));
    let value = |pair: &str| {
        let (site, value) = pair.split_once('=')?;
        Some((site.parse().ok()?, value.parse().ok()?))
    };
    let read = |pair: &str| value(pair).ok_or_else(|| format!("{key}: {pair} is not site=value"));
    row.map(|row| row.iter().skip(1).flat_map(|text| text.split(',')).map(read).collect())
        .transpose()
}

/// Solves one choice of a puzzle and writes two plays that come to the solution.
fn write_plays(
    game: &str,
    choice: &str,
    seconds: u64,
    out: &Path,
    library: &Library,
) -> Result<(), String> {
    let puzzle = Puzzle::load(game, choice, library)?;
    let solution = match known_solution(game, choice)? {
        Some(values) => values,
        None => solve(&puzzle, seconds)?.ok_or("no solution found")?,
    };
    let label = choice.trim_start_matches("option ").replace('/', " ");
    for seed in [1, 2_u64] {
        let entries = Entries::new(&puzzle.start);
        let sites = entries.0.len();
        let player = Player {
            solution: &solution,
            entries,
            chance: JavaChance::restore(seed.to_le_bytes()),
            mistakes: 3 + sites / 8,
            notes: 6 + sites / 6,
            ruled_out: vec![],
        };
        let turns = player.play(&puzzle)?;
        let play = Play::made(game, choice, &puzzle.game, seed.to_le_bytes(), turns)?;
        kept::write(&out.join(game).join(format!("{label} {seed}.txt")), &play.text())?;
    }
    Ok(())
}

/// Writes two plays of every choice of the puzzles that has one of these texts in `game|choice`, with
/// the jobs that let Java make them. A search for a solution may take so many seconds.
pub(crate) fn solved(out: &str, seconds: &str, wanted: &[&str]) -> Result<bool, String> {
    let seconds = seconds.parse().map_err(|_| format!("{seconds} is not a number"))?;
    let out = std::path::absolute(out).map_err(|e| e.to_string())?;
    let mut all = vec![];
    for game in reference::games()? {
        if Need::of(&game)? == Some(Need::Solved) {
            all.extend(choices(&game)?.into_iter().map(|choice| (game.clone(), choice)));
        }
    }
    let title = |(game, choice): &(String, String)| format!("{game}|{choice}");
    all.retain(|puzzle| wanted.iter().any(|text| title(puzzle).contains(text)));
    let library = pack::library()?;
    let made = suite::run("solved", &all, title, |(game, choice)| {
        write_plays(game, choice, seconds, &out, &library)
    })?;
    kept::write_jobs(&out, &out).map(|()| made)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_play_solves_the_puzzle_with_wrong_turns_on_the_way() {
        let library = pack::library().unwrap();
        let puzzle = Puzzle::load("puzzle/deduction/Sudoku", "default", &library).unwrap();
        let solution = solve(&puzzle, 60).unwrap().expect("a solution");
        let player = Player {
            solution: &solution,
            entries: Entries::new(&puzzle.start),
            chance: JavaChance::restore([1; 8]),
            mistakes: 8,
            notes: 10,
            ruled_out: vec![],
        };
        let moves = player.play(&puzzle).unwrap();
        assert!(moves.len() > solution.len());
    }
}
