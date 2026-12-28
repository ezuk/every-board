//! Making moves while searching, and counting what that costs.

use std::cell::Cell;
use std::rc::Rc;

use ludii_core::budget::{Budget, CancelFlag, Stop};
use ludii_core::chance::Chance;
use ludii_core::error::Error;
use ludii_core::game::{Match, MatchTrial};
use ludii_core::rules::Mode;

use crate::guess;

/// The most work that one move may take, so that no step of the search takes long. In some games
/// the moves after it can take a hundred times as much to list as usual.
const LARGEST: u64 = 1 << 22;

/// Makes moves for a search. Each move is made whole, so that any amount of work gets on.
pub(crate) struct Plies<'a> {
    pub(crate) game: &'a Match,
    pub(crate) chance: &'a mut dyn Chance,
    cancel: &'a CancelFlag,
    spent: u64,
    lucky: bool,
    given_up: bool,
}

impl<'a> Plies<'a> {
    pub(crate) fn new(game: &'a Match, chance: &'a mut dyn Chance, cancel: &'a CancelFlag) -> Self {
        Self { game, chance, cancel, spent: 0, lucky: false, given_up: false }
    }

    /// Makes one move, or one of every player. `false` leaves the trial as it was: the move was
    /// cancelled, takes too much work or cannot be carried out.
    pub(crate) fn make(&mut self, trial: &mut MatchTrial, choices: &[usize]) -> bool {
        let together = self.game.game(trial).mode == Mode::Simultaneous;
        self.carry_out(trial, |game, trial, chance, budget| match *choices {
            [choice] if !together => game.apply(trial, choice, chance, budget).map(drop),
            _ => game.apply_together(trial, choices, chance, budget).map(drop),
        })
    }

    /// Makes up what a player cannot see, and the moves that can be made then. `false` leaves the
    /// trial as it was.
    pub(crate) fn imagine(&mut self, trial: &mut MatchTrial, player: i32) -> bool {
        let mut play = trial.play().clone();
        let work = guess::deal(self.game.game(trial), &mut play, player, self.chance);
        self.charge(work);
        self.carry_out(trial, |game, trial, chance, budget| {
            game.imagine(trial, play, chance, budget)
        })
    }

    /// Whether chance had a say in the last change.
    pub(crate) fn was_lucky(&self) -> bool {
        self.lucky
    }

    /// Whether the last change was left out because it takes too much work.
    pub(crate) fn has_given_up(&self) -> bool {
        self.given_up
    }

    /// Changes a trial, counts the work and notes whether chance was asked.
    fn carry_out(
        &mut self,
        trial: &mut MatchTrial,
        change: impl FnOnce(&Match, &mut MatchTrial, &mut dyn Chance, &Budget) -> Result<(), Error>,
    ) -> bool {
        let budget = Budget::new(LARGEST, self.cancel.clone());
        let asked = Rc::new(Cell::new(false));
        let mut chance = Watched { chance: &mut *self.chance, asked: asked.clone() };
        let done = change(self.game, trial, &mut chance, &budget);
        self.lucky = asked.get();
        self.given_up = budget.stopped() == Some(Stop::OutOfBudget);
        // Copying and listing moves costs something even where the rules do not.
        let cost = LARGEST - budget.left();
        self.charge(1 + cost + trial.legal().len() as u64);
        done.is_ok()
    }

    /// Counts work that was done apart from the rules.
    pub(crate) fn charge(&mut self, work: u64) {
        self.spent = self.spent.saturating_add(work);
    }

    /// Whether the last failure came from the caller.
    pub(crate) fn is_cancelled(&self) -> bool {
        self.cancel.is_cancelled()
    }

    /// All the work done so far.
    pub(crate) fn spent(&self) -> u64 {
        self.spent
    }
}

/// Chance that notes when it is asked, also while the rules look ahead with a copy of it.
struct Watched<C> {
    chance: C,
    asked: Rc<Cell<bool>>,
}

impl<C: Chance> Chance for Watched<C> {
    fn below(&mut self, bound: u32) -> u32 {
        self.asked.set(self.asked.get() || bound > 1);
        self.chance.below(bound)
    }

    fn unit(&mut self) -> f64 {
        self.asked.set(true);
        self.chance.unit()
    }

    fn fork(&self) -> Box<dyn Chance> {
        Box::new(Watched { chance: self.chance.fork(), asked: self.asked.clone() })
    }
}
