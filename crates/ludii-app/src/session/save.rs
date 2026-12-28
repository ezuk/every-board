//! Saved games. A save holds the decisions, not the position, so it stays small and can be checked.

use std::sync::Arc;

use ludii_core::budget::Budget;
use ludii_core::chance::Chance;
use ludii_core::error::{Error, ErrorKind, Stage};
use ludii_core::text::Selection;
use serde::{Deserialize, Serialize};

use super::history::History;
use super::{Moment, Seat, Session};
use crate::chance::Dice;
use crate::load::{Loaded, Origin};

/// The number of the format. It goes up when older versions could not read what is written.
const VERSION: u32 = 1;

/// A game in progress in a form that can be stored and sent to another device.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Save {
    /// The number of the format.
    pub version: u32,
    /// The name of the game.
    pub name: String,
    /// Where the game comes from. A file of the player's own is kept with the save.
    pub game: Origin,
    /// The options that were chosen, by heading and item.
    pub options: Vec<String>,
    /// The number of the ruleset that was chosen.
    pub ruleset: Option<u32>,
    /// Who made the moves of each player at first, before any players swapped sides.
    pub seats: Vec<Seat>,
    /// What drew the map, in the few games that make a new one each time.
    pub map: Dice,
    /// The dice as they were before the game was set up.
    pub dice: Dice,
    /// The decisions so far.
    pub decisions: Vec<Saved>,
}

/// One decision.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Saved {
    /// The numbers of the moves among the legal ones: one, or one for each player.
    pub choices: Vec<u32>,
    /// The moves in the notation of recorded games, to make sure that they still mean the same.
    pub notation: String,
}

impl Save {
    /// The options and the ruleset that were chosen.
    pub fn selection(&self) -> Selection {
        Selection { options: self.options.clone(), ruleset: self.ruleset.map(long) }
    }

    /// Makes sure that this version can read the save.
    pub fn check(&self) -> Result<(), Error> {
        if self.version == VERSION {
            return Ok(());
        }
        let message = format!("This save has format {}, which cannot be read", self.version);
        Err(Error::new(ErrorKind::Invalid, Stage::Playing, message))
    }
}

impl Session {
    /// Writes the session down.
    pub fn save(&self) -> Save {
        self.save_with(&self.start)
    }
}

impl<C: Chance + Clone + From<Dice>> Session<C> {
    /// Writes the session down, with the dice it began with.
    pub(crate) fn save_with(&self, start: &Dice) -> Save {
        let made = self.past.made().chain([self.now.made.as_ref()]).flatten();
        let decisions = made.map(|made| Saved {
            choices: made.choices.iter().map(|&choice| short(choice)).collect(),
            notation: made.notation.clone(),
        });
        Save {
            version: VERSION,
            name: self.loaded.name.clone(),
            game: self.loaded.origin.clone(),
            options: self.loaded.selection.options.clone(),
            ruleset: self.loaded.selection.ruleset.map(short),
            seats: self.seats.clone(),
            map: self.loaded.map.clone(),
            dice: start.clone(),
            decisions: decisions.collect(),
        }
    }

    /// Plays a saved game again up to where it was left.
    ///
    /// `loaded` has to be the same game with the same options. If the rules have changed since, so
    /// that a decision no longer means what it did, nothing is restored.
    pub fn restore(loaded: Arc<Loaded>, save: &Save, budget: &Budget) -> Result<Self, Error> {
        let refuse = |why: String| Error::new(ErrorKind::Invalid, Stage::Playing, why);
        save.check()?;
        if save.game != loaded.origin {
            return Err(refuse(format!("This save belongs to {}", save.name)));
        }
        let dice = C::from(save.dice.clone());
        let mut now = Moment::start(&loaded, &dice, budget)?;
        let mut past = History::default();
        for (number, saved) in save.decisions.iter().enumerate() {
            let changed = || {
                let number = number + 1;
                refuse(format!("Decision {number} of this save does not fit the game any more"))
            };
            let legal = now.trial.legal().len();
            let choices: Vec<usize> = saved.choices.iter().copied().map(long).collect();
            if choices.is_empty() || choices.iter().any(|&choice| choice >= legal) {
                return Err(changed());
            }
            let next = now.after(&loaded, choices, budget)?;
            if next.made.as_ref().is_none_or(|made| made.notation != saved.notation) {
                return Err(changed());
            }
            past.push(std::mem::replace(&mut now, next));
        }
        let mut session = Self::at(loaded, save.seats.clone(), dice, now);
        session.past = past;
        Ok(session)
    }
}

/// A place in a list, as a save holds it. No list of a game comes near the largest one.
fn short(number: usize) -> u32 {
    u32::try_from(number).unwrap_or(u32::MAX)
}

/// The place in a list that a save holds.
fn long(number: u32) -> usize {
    usize::try_from(number).unwrap_or(usize::MAX)
}
