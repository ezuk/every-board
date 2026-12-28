//! A whole play in short: the choice of every turn, the number of legal moves, a digest of every
//! change and the result. Java's traces and our own searches are both written down this way.

use std::fmt::Write;
use std::path::Path;

use ludii_core::budget::{Budget, CancelFlag};
use ludii_core::game::{Match, MatchTrial};
use ludii_core::play::{Move, notation};
use ludii_core::rules::Mode;
use ludii_core::text::Library;

use crate::chance::JavaChance;
use crate::replay::ending_name;
use crate::trace::{Chosen, Line, Position, Trace};
use crate::{pack, reference};

/// Far more work than any single move needs.
const WORK: u64 = 1 << 32;

pub(super) fn budget() -> Budget {
    Budget::new(WORK, CancelFlag::new())
}

/// Makes the move of one turn, or of all players where everyone moves at once.
pub(super) fn apply(
    game: &Match,
    trial: &mut MatchTrial,
    chance: &mut JavaChance,
    choices: &[usize],
) -> Result<Move, String> {
    let together = game.game(trial).mode == Mode::Simultaneous;
    let done = match *choices {
        [choice] if !together => game.apply(trial, choice, chance, &budget()),
        _ => game.apply_together(trial, choices, chance, &budget()),
    };
    done.map_err(|e| e.to_string())
}

/// One turn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Turn {
    legal: usize,
    /// The place of the move among the legal ones, or one place for each player.
    pub(super) choices: Vec<usize>,
    /// The digest of the text of the move with all that follows from it.
    changes: String,
}

impl Turn {
    fn read(text: &str) -> Option<Self> {
        let mut parts = text.split(' ');
        let legal = parts.next()?.parse().ok()?;
        let choices = parts.next()?.split(',').map(str::parse).collect::<Result<_, _>>().ok()?;
        let changes = parts.next()?.to_owned();
        parts.next().is_none().then_some(Self { legal, choices, changes })
    }
}

fn write_choices(choices: &[usize]) -> String {
    choices.iter().map(usize::to_string).collect::<Vec<_>>().join(",")
}

/// How a play ends.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct End {
    /// The player who wins, or 0.
    pub(super) winner: i32,
    /// What brought the end about, in Java's words.
    pub(super) how: String,
    ranks: Vec<String>,
    chance: [u8; 8],
}

impl End {
    fn of(position: &Position) -> Option<Self> {
        let field = |name| position.fields().find(|(key, _)| *key == name).map(|(_, value)| value);
        Some(Self {
            winner: i32::try_from(field("winner")?.number()?).ok()?,
            how: field("endType")?.text()?.to_owned(),
            ranks: field("ranking")?.list().iter().map(ToString::to_string).collect(),
            chance: position.chance()?,
        })
    }

    /// How a match has ended, if it is over.
    pub(super) fn reached(trial: &MatchTrial, chance: &JavaChance) -> Option<Self> {
        let standing = trial.standing();
        let outcome = standing.outcome.filter(|_| trial.is_over())?;
        Some(Self {
            winner: outcome.winner,
            how: ending_name(outcome.ending).into(),
            ranks: standing.ranks[1..].iter().map(ToString::to_string).collect(),
            chance: chance.state(),
        })
    }

    /// Whether a player wins, or all of them together. Java names no winner then, but ranks each of
    /// them first.
    pub(super) fn is_won(&self) -> bool {
        self.winner > 0 || self.ranks.len() > 1 && self.ranks.iter().all(|rank| rank == "1")
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Play {
    pub(super) game: String,
    /// The option or ruleset it is played with, or `default`.
    pub(super) choice: String,
    /// The state of the dice before the setup.
    chance: [u8; 8],
    /// The digest of the moves of the setup.
    setup: String,
    pub(super) turns: Vec<Turn>,
    pub(super) end: End,
}

fn digest(moves: &[String]) -> String {
    reference::digest(moves.join("\n").as_bytes())
}

fn write_bytes(bytes: [u8; 8]) -> String {
    bytes.map(|b| b.cast_signed().to_string()).join(",")
}

fn read_bytes(text: &str) -> Option<[u8; 8]> {
    let bytes = text.split(',').map(|b| b.parse::<i8>().map(i8::cast_unsigned));
    bytes.collect::<Result<Vec<_>, _>>().ok()?.try_into().ok()
}

impl Play {
    pub(super) fn load(path: &Path) -> Result<Self, String> {
        Self::read(&reference::read(path)?).map_err(|e| format!("{}: {e}", path.display()))
    }

    pub(super) fn text(&self) -> String {
        let mut text = format!(
            "game={}\nchoice={}\nrng={}\nsetup={}\n",
            self.game,
            self.choice,
            write_bytes(self.chance),
            self.setup
        );
        for turn in &self.turns {
            let _ = writeln!(
                text,
                "turn={} {} {}",
                turn.legal,
                write_choices(&turn.choices),
                turn.changes
            );
        }
        let End { winner, how, ranks, chance } = &self.end;
        let _ = writeln!(text, "winner={winner}\nendtype={how}\nrankings={}", ranks.join(","));
        let _ = writeln!(text, "rng_after={}", write_bytes(*chance));
        text
    }

    pub(super) fn read(text: &str) -> Result<Self, String> {
        let mut play = Self::default();
        for line in text.lines() {
            let bad = || format!("cannot read {line:.80}");
            let (key, value) = line.split_once('=').ok_or_else(bad)?;
            match key {
                "game" => value.clone_into(&mut play.game),
                "choice" => value.clone_into(&mut play.choice),
                "rng" => play.chance = read_bytes(value).ok_or_else(bad)?,
                "setup" => value.clone_into(&mut play.setup),
                "turn" => play.turns.push(Turn::read(value).ok_or_else(bad)?),
                "winner" => play.end.winner = value.parse().map_err(|_| bad())?,
                "endtype" => value.clone_into(&mut play.end.how),
                "rankings" => play.end.ranks = value.split(',').map(str::to_owned).collect(),
                "rng_after" => play.end.chance = read_bytes(value).ok_or_else(bad)?,
                _ => return Err(bad()),
            }
        }
        Ok(play)
    }

    /// Takes down a trace that Java wrote.
    pub(super) fn of(trace: Trace) -> Result<Self, String> {
        let header = &trace.header;
        let mut play = Self {
            game: header.game.clone(),
            choice: header.choice.clone(),
            chance: header.chance,
            setup: digest(&header.setup),
            ..Self::default()
        };
        for line in trace {
            match line? {
                Line::Turn(turn) => {
                    let legal = turn.position.legal().len();
                    let choices = match turn.chosen {
                        Chosen::One(choice) => vec![choice],
                        Chosen::Together(choices) => choices,
                    };
                    play.turns.push(Turn { legal, choices, changes: digest(&[turn.result]) });
                }
                Line::End(position) => {
                    play.end = End::of(&position).ok_or("an end without a result")?;
                    return Ok(play);
                }
                Line::Stopped(why) => return Err(format!("Java stopped: {why}")),
            }
        }
        Err("the trace has no end".into())
    }

    /// Makes these choices with our engine.
    pub(super) fn made(
        game: &str,
        choice: &str,
        built: &Match,
        chance: [u8; 8],
        choices: impl IntoIterator<Item = Vec<usize>>,
    ) -> Result<Self, String> {
        let mut table = Replay::start(built, chance)?;
        let setup = table.setup();
        let turns = choices.into_iter().map(|choices| table.turn(choices));
        let turns = turns.collect::<Result<_, _>>()?;
        let end = table.end()?;
        Ok(Self { game: game.into(), choice: choice.into(), chance, setup, turns, end })
    }

    /// The game with the options it is played with.
    pub(super) fn build(&self, library: &Library) -> Result<Match, String> {
        built(&self.game, &self.choice, library)
    }

    /// Plays it with our engine, which has to come to the same at every turn.
    pub(super) fn replay(&self, game: &Match) -> Result<(), String> {
        let mut table = Replay::start(game, self.chance)?;
        same("the setup", &table.setup(), &self.setup)?;
        for (at, java) in self.turns.iter().enumerate() {
            let name = format!("turn {}", at + 1);
            let ours = table.turn(java.choices.clone()).map_err(|e| format!("{name}: {e}"))?;
            same(&name, &ours, java)?;
        }
        same("the end", &table.end()?, &self.end)
    }

    /// The line that tells Java to make the same choices and to write a trace of them.
    pub(super) fn job(&self, trace: &Path) -> String {
        let choices: Vec<_> = self.turns.iter().map(|turn| turn.choices.clone()).collect();
        job(&self.game, &self.choice, self.chance, &choices, trace)
    }
}

/// The line that tells Java to make these choices and to write a trace of them.
pub(super) fn job(
    game: &str,
    choice: &str,
    chance: [u8; 8],
    choices: &[Vec<usize>],
    trace: &Path,
) -> String {
    let written: Vec<_> = choices.iter().map(|turn| write_choices(turn)).collect();
    let fields = [
        "play".into(),
        reference::ludii().join("Common/res/lud").display().to_string(),
        game.into(),
        choice.into(),
        i64::from_le_bytes(chance).to_string(),
        // One more than there are, so that Java does not say that it was cut short.
        (choices.len() + 1).to_string(),
        format!("choices:{}", written.join(" ")),
        trace.display().to_string(),
    ];
    fields.join("\t") + "\n"
}

/// Builds a game with an option or a ruleset, or as it is by `default`.
pub(super) fn built(game: &str, choice: &str, library: &Library) -> Result<Match, String> {
    let loaded = pack::load(game, |menu| pack::selection(menu, choice), library)?;
    pack::build_match(&loaded, library)
}

fn same<T: PartialEq + std::fmt::Debug>(what: &str, ours: &T, java: &T) -> Result<(), String> {
    match ours == java {
        true => Ok(()),
        false => Err(format!("{what} is {ours:?}, but Java has {java:?}")),
    }
}

/// A play being made again by our engine.
struct Replay<'a> {
    game: &'a Match,
    trial: MatchTrial,
    chance: JavaChance,
}

impl<'a> Replay<'a> {
    fn start(game: &'a Match, chance: [u8; 8]) -> Result<Self, String> {
        let mut chance = JavaChance::restore(chance);
        let trial = game.start(&mut chance, &budget()).map_err(|e| e.to_string())?;
        Ok(Self { game, trial, chance })
    }

    fn setup(&self) -> String {
        let moves = self.trial.play().moves.iter();
        let mut moves: Vec<String> = moves.map(|m| notation::write_move(m)).collect();
        // Java lists the setup moves of a match backwards.
        if self.game.has_rounds() {
            moves.reverse();
        }
        digest(&moves)
    }

    fn turn(&mut self, choices: Vec<usize>) -> Result<Turn, String> {
        let legal = self.trial.legal().len();
        let done = apply(self.game, &mut self.trial, &mut self.chance, &choices)?;
        Ok(Turn { legal, choices, changes: digest(&[notation::write_move(&done)]) })
    }

    fn end(&self) -> Result<End, String> {
        End::reached(&self.trial, &self.chance).ok_or_else(|| "the game goes on".into())
    }
}
