//! One game being played: whose turn it is, what has been picked, undo, redo and saves.
//!
//! Every command either changes the session and gives a new [`View`], or leaves it exactly as it
//! was and gives an [`Error`].

mod choices;
mod history;
mod lesson;
mod save;
#[cfg(test)]
mod tests;
mod token;
mod view;

use std::sync::Arc;

use ludii_core::board::BoardKind;
use ludii_core::budget::Budget;
use ludii_core::chance::Chance;
use ludii_core::error::{Error, ErrorKind, Stage};
use ludii_core::game::{Flags, Game, MatchTrial};
use ludii_core::play::{Move, Place, notation};

use crate::chance::Dice;
use crate::load::Loaded;
use crate::picker::{Choices, Offer, Picked, Picker};
use crate::scene::shape::Pos;
use crate::scene::{Painter, Preferences, Scene};
use history::History;
use token::Token;

pub use lesson::{Act, Button, Card, Goal, Quote};
pub use save::{Save, Saved};
pub use view::{Choice, PlayerView, Turn, View};

/// Who makes the moves of a player.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Seat {
    /// Someone at the device.
    #[default]
    Human,
    /// The computer.
    Computer,
}

/// A game in progress, as both apps play it.
///
/// All chance in it comes from a `C`. Players get [`Dice`], and tests use the dice of recorded games.
#[derive(Clone, Debug)]
pub struct Session<C = Dice> {
    loaded: Arc<Loaded>,
    /// How each round of a match looks, worked out when it is first needed.
    painters: Vec<Option<Arc<Painter>>>,
    /// What tells the players of each round apart where their colours do not, worked out when it is
    /// first needed.
    tokens: Vec<Option<Vec<Option<Token>>>>,
    preferences: Preferences,
    /// The dice as they were before the game was set up.
    start: C,
    /// Who made the moves of each player at first. Players can swap sides, see [`Self::seat`].
    seats: Vec<Seat>,
    now: Moment<C>,
    /// What came before, oldest first.
    past: History<C>,
    /// The choices that were undone, the next to redo last.
    undone: Vec<Vec<usize>>,
    picker: Picker,
    /// The moves already chosen this turn in a game where everyone moves together.
    together: Vec<usize>,
    /// The player who was told that they may look, in a game with secrets.
    looking: Option<i32>,
    /// Whether the last change was a new decision, whose pieces can be shown moving.
    has_moved: bool,
    /// Goes up with every change, so that late answers can be told apart.
    revision: u64,
    /// The scene as it is now, once it has been painted.
    painted: Option<Scene>,
    /// The tutorial, if this game is one.
    lesson: Option<Box<lesson::Lesson<C>>>,
}

/// The game at one point in time.
#[derive(Clone, Debug)]
struct Moment<C> {
    trial: MatchTrial,
    dice: C,
    /// What led here, except at the start.
    made: Option<Made>,
}

/// A decision that was carried out.
#[derive(Clone, Debug)]
struct Made {
    /// The number of the move among the legal ones, or one for each player who moved.
    choices: Vec<usize>,
    /// The moves in the notation of recorded games.
    notation: String,
    /// The player who made it, or 0 for everyone together.
    player: i32,
    /// The player that whoever made it was at first.
    seat: i32,
    /// Every change it led to.
    done: Move,
}

fn illegal(message: &str) -> Error {
    Error::new(ErrorKind::IllegalDecision, Stage::Playing, message)
}

impl<C: Chance + Clone> Session<C> {
    /// Starts a game with some dice. Seats that are not given are for people.
    pub fn new(
        loaded: Arc<Loaded>,
        seats: Vec<Seat>,
        dice: C,
        budget: &Budget,
    ) -> Result<Self, Error> {
        let now = Moment::start(&loaded, &dice, budget)?;
        Ok(Self::at(loaded, seats, dice, now))
    }

    fn at(loaded: Arc<Loaded>, mut seats: Vec<Seat>, start: C, now: Moment<C>) -> Self {
        let players = loaded.game.game(&now.trial).layout.features().players;
        seats.resize(players, Seat::Human);
        if ludii_ai::can_play(&loaded.game).is_err() {
            seats.fill(Seat::Human);
        }
        Self {
            loaded,
            painters: vec![],
            tokens: vec![],
            preferences: Preferences::default(),
            start,
            seats,
            now,
            past: History::default(),
            undone: vec![],
            picker: Picker::default(),
            together: vec![],
            looking: None,
            has_moved: false,
            revision: 0,
            painted: None,
            lesson: None,
        }
    }

    /// The game being played.
    pub fn loaded(&self) -> &Arc<Loaded> {
        &self.loaded
    }

    /// The current position.
    pub fn trial(&self) -> &MatchTrial {
        &self.now.trial
    }

    /// The last decision with every change it led to. There is none at the start.
    pub fn last_decision(&self) -> Option<&Move> {
        self.now.made.as_ref().map(|made| &made.done)
    }

    /// The moves that were chosen last, as the legal ones were written.
    #[cfg(feature = "testing")]
    pub(crate) fn last_choice(&self) -> &str {
        self.now.made.as_ref().map_or("", |made| &made.notation)
    }

    /// The dice as they were before the game was set up.
    pub(crate) fn first_dice(&self) -> &C {
        &self.start
    }

    /// The dice as they are now.
    pub fn dice(&self) -> &C {
        &self.now.dice
    }

    /// Goes up with every change.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Who made the moves of each player at first, the first player first. They stay the same when
    /// players swap sides.
    pub fn seats(&self) -> &[Seat] {
        &self.seats
    }

    fn game(&self) -> &Game {
        self.loaded.game.game(&self.now.trial)
    }

    /// Whether everyone chooses a move before any of them is made.
    fn is_together(&self) -> bool {
        self.game().flags.has(Flags::SIMULTANEOUS)
    }

    /// The player who has to choose now. Nobody once the game is over.
    pub fn mover(&self) -> Option<i32> {
        self.mover_at(&self.now.trial, self.together.len())
    }

    /// Who chooses at some point, once some players who move together have chosen.
    fn mover_at(&self, trial: &MatchTrial, chosen: usize) -> Option<i32> {
        if trial.is_over() {
            return None;
        }
        let play = trial.play();
        let is_together = self.loaded.game.game(trial).flags.has(Flags::SIMULTANEOUS);
        // Between two rounds of a match nobody is active, and one player goes on for everyone.
        if is_together && play.standing.any_active() {
            return play.standing.active_players().nth(chosen);
        }
        i32::try_from(play.state.turn.mover).ok()
    }

    /// Whether the player who has to choose now is a computer.
    pub fn waits_for_computer(&self) -> bool {
        self.mover().is_some_and(|mover| self.seat(mover) == Seat::Computer)
    }

    /// Why the computer cannot play this game, if it cannot. All seats are then for people.
    pub fn computer_refusal(&self) -> Option<String> {
        ludii_ai::can_play(&self.loaded.game).err().map(|reason| reason.to_string())
    }

    /// Who makes the moves of a player now.
    fn seat(&self, player: i32) -> Seat {
        self.seat_at(self.now.trial.seat_of(player))
    }

    fn seat_at(&self, number: i32) -> Seat {
        let index = usize::try_from(number - 1).unwrap_or(usize::MAX);
        self.seats.get(index).copied().unwrap_or_default()
    }

    /// Says who makes the moves of each player from now on.
    pub fn set_seats(&mut self, seats: &[Seat]) {
        // A tutorial seats its players itself.
        if self.lesson.is_some() {
            return;
        }
        let refused = self.computer_refusal().is_some();
        for (player, &new) in (1..).zip(seats) {
            let index = usize::try_from(self.now.trial.seat_of(player) - 1).unwrap_or(usize::MAX);
            if let Some(seat) = self.seats.get_mut(index) {
                *seat = if refused { Seat::Human } else { new };
            }
        }
        self.changed();
    }

    /// Changes what the player has chosen to see. It changes nothing about the game, so the
    /// revision stays as it is.
    pub fn prefer(&mut self, preferences: Preferences) {
        if preferences != self.preferences {
            self.preferences = preferences;
            self.painters.clear();
            self.painted = None;
        }
    }

    /// Handles a touch on a panel. Positions are those of the panel in the latest [`View`].
    pub fn touch(&mut self, panel: usize, at: Pos, budget: &Budget) -> Result<(), Error> {
        self.touch_within(panel, at, 0.0, budget)
    }

    /// Like [`touch`](Self::touch), for a finger that covers `reach` units around the position.
    pub fn touch_within(
        &mut self,
        panel: usize,
        at: Pos,
        reach: f32,
        budget: &Budget,
    ) -> Result<(), Error> {
        let offer = self.offer();
        let usable = [self.picker.picked(), &offer.places, &offer.instead].concat();
        // Without a board, a panel shows only the part around the pieces.
        let at = match self.game().equipment.board.kind {
            BoardKind::Boardless => {
                self.scene().panels.get(panel).map_or(at, |shown| shown.whole(at))
            }
            _ => at,
        };
        let painter = self.painter();
        let state = &self.now.trial.play().state;
        let has_piece = |place: Place| state.what(place.kind, place.site) != 0;
        let usable = painter.uncovered(panel, at, usable, has_piece);
        match painter.touched(panel, at, reach, &usable) {
            Some(place) => self.pick(place, budget),
            None => {
                self.picker.clear();
                self.changed();
                Ok(())
            }
        }
    }

    /// The panel that shows a place, and where on it.
    pub fn locate(&mut self, place: Place) -> Option<(usize, Pos)> {
        let (panel, at) = self.painter().locate(place)?;
        let scene = self.scene();
        Some((panel, scene.panels.get(panel)?.part(at)))
    }

    /// What can be picked or chosen next.
    pub fn offer(&self) -> Offer {
        self.picker.offer(&Choices::new(self.now.trial.legal(), self.chooser()))
    }

    /// Picks one of the spots of a panel, as a keyboard or screen reader does.
    pub fn touch_spot(&mut self, panel: usize, spot: usize, budget: &Budget) -> Result<(), Error> {
        let scene = self.scene();
        let spot = scene.panels.get(panel).and_then(|panel| panel.spots.get(spot));
        let place = spot.ok_or_else(|| illegal("There is no such place"))?.place;
        self.pick(place, budget)
    }

    /// Picks a place.
    pub fn pick(&mut self, place: Place, budget: &Budget) -> Result<(), Error> {
        // In a tutorial the computer's turn waits for a button, and touching does nothing.
        if self.lesson.is_some() && self.waits_for_computer() {
            return Ok(());
        }
        let player = self.chooser();
        let mut picker = self.picker.clone();
        let picked = picker.pick(place, &Choices::new(self.now.trial.legal(), player));
        if let Picked::Move(choice) = picked {
            return self.play(choice, budget);
        }
        self.picker = picker;
        self.changed();
        Ok(())
    }

    /// The player whose moves can be picked, if not everyone's.
    pub fn chooser(&self) -> Option<i32> {
        if self.is_together() { self.mover() } else { None }
    }

    /// Makes a move, given by its number in the list of legal moves. The [`View`] offers the
    /// numbers that go with what has been picked.
    pub fn play(&mut self, choice: usize, budget: &Budget) -> Result<(), Error> {
        if self.lesson.is_none() {
            return self.choose(choice, budget);
        }
        if self.waits_for_computer() {
            return Err(illegal("It is not your turn"));
        }
        // A tutorial does more than make the move, and all of it happens or none.
        let mut next = self.clone();
        next.choose(choice, budget)?;
        next.learnt(self.past.len(), budget)?;
        *self = next;
        Ok(())
    }

    /// Carries out one player's choice.
    fn choose(&mut self, choice: usize, budget: &Budget) -> Result<(), Error> {
        let legal = self.now.trial.legal();
        let m = legal.get(choice).ok_or_else(|| illegal("That move is not a legal one"))?;
        let mut choices = vec![choice];
        if let Some(mover) = self.chooser() {
            if m.mover != mover {
                return Err(illegal("That move belongs to another player"));
            }
            choices = self.together.iter().copied().chain([choice]).collect();
            let active = self.now.trial.play().standing.active_count();
            if choices.len() < active as usize {
                self.together = choices;
                self.picker.clear();
                self.changed();
                return Ok(());
            }
        }
        let next = self.now.after(&self.loaded, choices, budget)?;
        self.past.push(std::mem::replace(&mut self.now, next));
        self.undone.clear();
        self.settle();
        self.has_moved = true;
        Ok(())
    }

    /// Takes back the last decision, and those of the computer that followed the last one made by
    /// a person.
    pub fn undo(&mut self, budget: &Budget) -> Result<(), Error> {
        self.outside_tutorials()?;
        if !self.together.is_empty() {
            self.together.clear();
            self.settle();
            return Ok(());
        }
        let by_person =
            |made: Option<&Made>| made.is_some_and(|made| self.seat_at(made.seat) == Seat::Human);
        // What led to each point after the start, the latest first.
        let decided = [self.now.made.as_ref()].into_iter().chain(self.past.made().rev());
        let decided: Vec<_> = decided.take(self.past.len()).collect();
        let back =
            decided.iter().position(|&made| by_person(made)).map_or(1, |computer| computer + 1);
        let left = self.past.len().saturating_sub(back);
        let taken: Vec<_> = decided
            .into_iter()
            .take(back)
            .map(|made| made.map(|made| made.choices.clone()).unwrap_or_default())
            .collect();
        let before = self.past.back_to(left, &self.loaded, budget)?;
        let before = before.ok_or_else(|| illegal("There is nothing to take back"))?;
        self.undone.extend(taken);
        self.now = before;
        self.settle();
        Ok(())
    }

    /// Makes the decision again that was taken back last, with the same dice, and those of the
    /// computer that followed it.
    pub fn redo(&mut self, budget: &Budget) -> Result<(), Error> {
        self.outside_tutorials()?;
        let mut again: Vec<Moment<C>> = vec![];
        for choices in self.undone.iter().rev() {
            let from = again.last().unwrap_or(&self.now);
            let next = from.after(&self.loaded, choices.clone(), budget)?;
            let mover = self.mover_at(&next.trial, 0);
            again.push(next);
            if !mover.is_some_and(|mover| self.seat(mover) == Seat::Computer) {
                break;
            }
        }
        if again.is_empty() {
            return Err(illegal("There is nothing to do again"));
        }
        self.undone.truncate(self.undone.len() - again.len());
        for next in again {
            self.past.push(std::mem::replace(&mut self.now, next));
        }
        self.settle();
        self.has_moved = true;
        Ok(())
    }

    /// Starts the same game again with new dice.
    pub fn restart(&mut self, dice: C, budget: &Budget) -> Result<(), Error> {
        self.outside_tutorials()?;
        let now = Moment::start(&self.loaded, &dice, budget)?;
        let revision = self.revision;
        let painters = std::mem::take(&mut self.painters);
        let tokens = std::mem::take(&mut self.tokens);
        let preferences = self.preferences;
        *self = Self::at(self.loaded.clone(), std::mem::take(&mut self.seats), dice, now);
        (self.revision, self.painters, self.preferences) = (revision, painters, preferences);
        self.tokens = tokens;
        self.changed();
        Ok(())
    }

    /// Lets the player who has to choose now look at what only they may see.
    pub fn look(&mut self) {
        self.looking = self.mover();
        self.changed();
    }

    /// Refuses what a tutorial does not allow.
    fn outside_tutorials(&self) -> Result<(), Error> {
        match self.lesson {
            Some(_) => Err(illegal("That cannot be done in a tutorial")),
            None => Ok(()),
        }
    }

    /// Forgets what belonged to the position before.
    fn settle(&mut self) {
        self.picker.clear();
        self.together.clear();
        self.changed();
    }

    fn changed(&mut self) {
        self.has_moved = false;
        self.revision += 1;
        self.painted = None;
    }
}

impl<C: Chance + Clone> Moment<C> {
    fn start(loaded: &Loaded, dice: &C, budget: &Budget) -> Result<Self, Error> {
        let mut dice = dice.clone();
        let trial = loaded.game.start(&mut dice, budget)?;
        Ok(Self { trial, dice, made: None })
    }

    /// The moment after one decision, or after one of every player.
    fn after(&self, loaded: &Loaded, choices: Vec<usize>, budget: &Budget) -> Result<Self, Error> {
        let (mut trial, mut dice) = (self.trial.clone(), self.dice.clone());
        let legal = self.trial.legal();
        let written = choices.iter().filter_map(|&at| legal.get(at)).map(notation::write_move);
        let notation = written.collect::<Vec<_>>().join("\n");
        let game = &loaded.game;
        let (player, done) = match choices[..] {
            [choice] if !game.game(&self.trial).flags.has(Flags::SIMULTANEOUS) => {
                // The move itself may name another player, or nobody.
                let player = i32::try_from(self.trial.play().state.turn.mover).unwrap_or(0);
                (player, game.apply(&mut trial, choice, &mut dice, budget)?)
            }
            _ => (0, game.apply_together(&mut trial, &choices, &mut dice, budget)?),
        };
        let seat = self.trial.seat_of(player);
        Ok(Self { trial, dice, made: Some(Made { choices, notation, player, seat, done }) })
    }
}
