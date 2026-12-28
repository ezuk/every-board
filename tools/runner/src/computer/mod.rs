//! Tries the computer opponent: in matches against random play, and in every game that compiles.

mod check;
mod duel;
mod refusals;
mod sharp;

use std::time::{Duration, Instant};

use ludii_ai::Search;
use ludii_app::chance::Dice;
use ludii_core::budget::{Budget, CancelFlag};
use ludii_core::chance::Chance;
use ludii_core::game::{Flags, Match, MatchTrial};
use ludii_core::text::{Library, Selection};

use crate::{pack, reference};

pub(crate) use check::check;
pub(crate) use duel::duel;
pub(crate) use refusals::run as list;

/// The six games that show most of what the rules can do.
const CORE: [&str; 6] = [
    "board/space/line/Tic-Tac-Toe",
    "board/space/connection/Hex",
    "board/war/leaping/diagonal/English Draughts",
    "board/war/replacement/checkmate/chess/Chess",
    "board/sow/two_rows/Oware",
    "board/race/escape/Backgammon",
];
/// The work of one step, as an app might ask for it.
const STEP: u64 = 100_000;
/// The most decisions of one game.
const LONGEST: usize = 2_000;

fn build(game: &str, library: &Library) -> Result<Match, String> {
    pack::build_match(&pack::load(game, |_| Ok(Selection::default()), library)?, library)
}

/// The full name of a game, given its path or the end of it.
fn named(wanted: &str) -> Result<String, String> {
    let games = reference::games()?;
    let fits = |game: &&String| *game == wanted || game.ends_with(&format!("/{wanted}"));
    games.iter().find(fits).cloned().ok_or_else(|| format!("there is no game {wanted}"))
}

fn players(game: &Match) -> usize {
    game.games().next().map_or(0, |game| game.layout.features().players)
}

/// The player whose turn it is.
fn turn(trial: &MatchTrial) -> i32 {
    i32::try_from(trial.play().state.turn.mover).unwrap_or(0)
}

/// Dice that depend only on a number.
fn dice(number: u64) -> Dice {
    let mut seed = [0x5a; 32];
    seed[..8].copy_from_slice(&number.to_le_bytes());
    Dice::new(seed)
}

/// What thinking has cost.
#[derive(Clone, Copy, Debug, Default)]
struct Effort {
    playouts: u64,
    time: Duration,
    /// The longest step.
    longest: Duration,
}

impl Effort {
    fn add(&mut self, other: Self) {
        self.playouts += other.playouts;
        self.time += other.time;
        self.longest = self.longest.max(other.longest);
    }

    /// Lets a search think in steps and gives its move.
    fn think(
        &mut self,
        game: &Match,
        trial: &MatchTrial,
        search: &mut Search,
        chance: &mut Dice,
        work: u64,
    ) -> Option<usize> {
        let before = search.playouts();
        for _ in 0..work.div_ceil(STEP) {
            let start = Instant::now();
            search.think(game, trial, chance, STEP, &CancelFlag::new());
            let took = start.elapsed();
            self.time += took;
            self.longest = self.longest.max(took);
        }
        self.playouts += u64::from(search.playouts() - before);
        search.best(game, trial)
    }
}

/// A position in which the computer or chance decides.
struct Board<'a> {
    game: &'a Match,
    trial: MatchTrial,
    /// The dice of the game.
    dice: Dice,
}

impl<'a> Board<'a> {
    fn start(game: &'a Match, seed: u64) -> Result<Self, String> {
        let mut dice = dice(seed);
        let trial = game.start(&mut dice, &Budget::unlimited()).map_err(|e| e.to_string())?;
        Ok(Self { game, trial, dice })
    }

    fn is_together(&self) -> bool {
        self.game.game(&self.trial).flags.has(Flags::SIMULTANEOUS)
    }

    /// The players who decide now, as a session asks them.
    fn movers(&self) -> Vec<i32> {
        let standing = &self.trial.play().standing;
        if self.is_together() && standing.any_active() {
            standing.active_players().collect()
        } else {
            vec![turn(&self.trial)]
        }
    }

    /// Whether a player can choose a move. Where players take turns, all moves are for the one
    /// whose turn it is, even if they name another one.
    fn is_open_to(&self, player: i32, choice: usize) -> bool {
        self.trial.legal().get(choice).is_some_and(|m| !self.is_together() || m.mover == player)
    }

    /// Any of the moves of a player.
    fn any(&self, player: i32, chance: &mut Dice) -> Option<usize> {
        let all = 0..self.trial.legal().len();
        let theirs: Vec<usize> = all.filter(|&at| self.is_open_to(player, at)).collect();
        let bound = u32::try_from(theirs.len()).ok().filter(|&n| n > 0)?;
        Some(theirs[chance.below(bound) as usize])
    }

    fn make(&mut self, choices: &[usize], budget: &Budget) -> Result<(), String> {
        let made = match *choices {
            [choice] => self.game.apply(&mut self.trial, choice, &mut self.dice, budget),
            _ => self.game.apply_together(&mut self.trial, choices, &mut self.dice, budget),
        };
        made.map(drop).map_err(|e| e.to_string())
    }
}
