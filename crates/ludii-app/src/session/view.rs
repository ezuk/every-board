//! What an app shows of a session.

use std::sync::Arc;

use ludii_core::budget::{Budget, CancelFlag};
use ludii_core::chance::Chance;
use ludii_core::error::Error;
use ludii_core::game::Flags;
use ludii_core::play::{Effect, Move, Place, Shift};
use ludii_core::site::OFF;
use serde::Serialize;

use super::token::{Token, tokens};
use super::{Card, Seat, Session};
use crate::scene::picture::Picture;
use crate::scene::shape::{Ink, Shape};
use crate::scene::{Dyes, Look, Marks, Moved, On, Painter, Scene, Sight, When};
use crate::words::Words;

/// Everything an app needs to show a session.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    /// Goes up with every change.
    pub revision: u64,
    /// Whose turn it is, or how the game ended.
    pub status: String,
    /// What the game tells the players after the last move.
    pub notes: Vec<String>,
    /// The player who has to choose now. Nobody once the game is over.
    pub mover: Option<i32>,
    /// The only person at the table, if all others are computers.
    pub you: Option<i32>,
    /// Whether the game is over.
    pub over: bool,
    /// Whether the app has to let the computer think now.
    pub computer: bool,
    /// Why no seat can be given to the computer, if none can.
    pub computer_refusal: Option<String>,
    /// The players, in order.
    pub players: Vec<PlayerView>,
    /// Set when the device has to go to this player before anything secret is shown.
    pub pass_to: Option<i32>,
    /// What to draw.
    pub scene: Scene,
    /// Moves that can be made now by name rather than by touching a place.
    pub choices: Vec<Choice>,
    /// Whether something has been picked and can be let go of.
    pub picked: bool,
    /// Whether there is something to take back.
    pub can_undo: bool,
    /// Whether there is something to do again.
    pub can_redo: bool,
    /// How many decisions have been made.
    pub decisions: usize,
    /// The card of a tutorial.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lesson: Option<Card>,
}

/// One player, as shown next to the board.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerView {
    /// The player's number.
    pub number: i32,
    /// What the player is called.
    pub name: String,
    /// The colour of the player's pieces.
    pub colour: Ink,
    /// A piece of the player as it is drawn, in a square from -0.5 to 0.5. Only given where the
    /// colour is also that of another player, and pieces tell them apart.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<Arc<Vec<Shape>>>,
    /// Who makes the moves.
    pub seat: Seat,
    /// The score, in a game that keeps one and shows it.
    pub score: Option<i32>,
    /// Words that go after the score.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score_suffix: Option<String>,
    /// Whether the player is still in the game.
    pub playing: bool,
    /// The place the player finished in, once it is known. Halves are shared places.
    pub rank: Option<f64>,
}

/// A decision that has been made.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Turn {
    /// Who made it, or 0 for everyone together.
    pub player: i32,
    /// What it did.
    pub label: String,
}

/// A move that is offered by name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Choice {
    /// What to give to [`Session::play`].
    pub number: usize,
    /// What it does.
    pub label: String,
}

impl<C: Chance + Clone> Session<C> {
    /// Shows the session as it is now.
    pub fn view(&mut self) -> View {
        let tokens = self.tokens();
        let trial = &self.now.trial;
        let (mover, over) = (self.mover(), trial.is_over());
        let pass_to = self.pass_to();
        let movers: Vec<i32> = mover.into_iter().collect();
        let status = self.words().status(&movers, trial.standing(), self.you());
        let choices =
            if pass_to.is_some() || self.waits_for_computer() { vec![] } else { self.choices() };
        let (mut players, mut scene) = (self.players(tokens), self.scene());
        if let Some(world) = scene.world {
            let mut dyes = Dyes::new(world);
            for player in &mut players {
                player.colour = dyes.ink(player.colour, On::Piece);
                player.token = player.token.take().map(|token| dyes.piece(&token).into());
            }
            dyes.add_to(&mut scene);
        }
        let lesson = self.card();
        let teaching = lesson.is_some();
        View {
            revision: self.revision,
            status,
            notes: self.notes(),
            mover,
            you: self.you(),
            over,
            // A tutorial moves for the computer itself, when the player asks.
            computer: !teaching && self.waits_for_computer(),
            computer_refusal: self.computer_refusal(),
            players,
            pass_to,
            choices,
            picked: !self.picker.picked().is_empty(),
            can_undo: !teaching && (!self.past.is_empty() || !self.together.is_empty()),
            can_redo: !teaching && !self.undone.is_empty(),
            decisions: self.past.len(),
            scene,
            lesson,
        }
    }

    /// Whether players keep things from each other, so that they cannot all look at once.
    pub(super) fn has_secrets(&self) -> bool {
        let flags = self.game().flags;
        flags.has(Flags::HIDDEN) || flags.has(Flags::SIMULTANEOUS)
    }

    /// The only person who plays.
    pub(super) fn you(&self) -> Option<i32> {
        let players = 1..=self.seats.len() as i32;
        let mut people = players.filter(|&player| self.seat(player) == Seat::Human);
        people.next().filter(|_| people.next().is_none())
    }

    /// The person who has to take the device before the game goes on.
    fn pass_to(&self) -> Option<i32> {
        let people = self.seats.iter().filter(|&&seat| seat == Seat::Human).count();
        let mover = self.mover().filter(|&mover| self.seat(mover) == Seat::Human)?;
        (people > 1 && self.has_secrets() && self.looking != Some(mover)).then_some(mover)
    }

    /// The player whose view is shown. Everyone sees everything in a game without secrets, and once
    /// it is over.
    pub(super) fn viewer(&self) -> Option<usize> {
        if !self.has_secrets() || self.now.trial.is_over() {
            return None;
        }
        let is_person = |player: &i32| self.seat(*player) == Seat::Human;
        let people = (1..=self.seats.len() as i32).filter(is_person);
        let person = self.mover().filter(is_person).or(self.looking).or_else(|| people.min());
        person.and_then(|person| usize::try_from(person).ok())
    }

    /// The scene as it is now. It is painted once after each change.
    pub(super) fn scene(&mut self) -> Scene {
        if let Some(scene) = self.painted.clone() {
            debug_assert!(
                format!("{scene:?}") == format!("{:?}", self.paint()),
                "the scene is out of date"
            );
            return scene;
        }
        let scene = self.paint();
        self.painted = Some(scene.clone());
        scene
    }

    pub(super) fn paint(&mut self) -> Scene {
        let painter = self.painter();
        let trial = &self.now.trial;
        let secret = self.pass_to().is_some();
        let sight = Sight {
            game: self.game(),
            play: trial.play(),
            legal: trial.legal(),
            // Player 0 sees nothing that is kept from any player.
            viewer: if secret { Some(0) } else { self.viewer() },
        };
        let mut marks = Marks::default();
        if !secret && !self.waits_for_computer() && self.marks_moves() {
            let offer = self.offer();
            marks.picked = self.picker.picked().to_vec();
            (marks.open, marks.instead) = (offer.places, offer.instead);
        }
        (marks.recent, marks.moved) = self.last_move(&sight);
        marks.shown = self.shown();
        painter.scene(sight, &marks)
    }

    /// The board as it stands, for a list of games in progress. It has no marks of play. In a game
    /// with secrets between people, it shows what everybody may know.
    pub fn picture(&mut self) -> Option<Picture> {
        let painter = self.painter();
        let trial = &self.now.trial;
        let people = self.seats.iter().filter(|&&seat| seat == Seat::Human).count();
        let secret = people > 1 && self.has_secrets() && !trial.is_over();
        let viewer = if secret { Some(0) } else { self.viewer() };
        let sight = Sight { game: self.game(), play: trial.play(), legal: trial.legal(), viewer };
        painter.scene(sight, &Marks::default()).picture()
    }

    /// Where the last move went, and the pieces that it has just moved, unless that is a secret.
    fn last_move(&self, sight: &Sight<'_>) -> (Vec<Place>, Vec<Moved>) {
        let (Some(before), Some(made)) = (self.past.latest(), &self.now.made) else {
            return Default::default();
        };
        if before.round() != self.now.trial.round() {
            return Default::default();
        }
        let before = Sight { play: before.play(), legal: before.legal(), ..*sight };
        let is_own = sight.viewer.is_some_and(|viewer| viewer > 0 && viewer as i32 == made.player);
        let is_open = |place: &Place| {
            is_own || place.site == OFF || sight.may_mark(&before, place.kind, place.site)
        };
        let mut recent = recent(&made.done);
        recent.retain(is_open);
        let mut moved = if self.has_moved { moved(&made.done) } else { vec![] };
        moved.retain(|moved| is_open(&moved.from) && is_open(&moved.to));
        (recent, moved)
    }

    /// The scene for one viewer with only the last move marked.
    #[cfg(feature = "testing")]
    pub(crate) fn scene_without_marks(&mut self, viewer: Option<usize>) -> Scene {
        let painter = self.painter();
        let trial = &self.now.trial;
        let sight = Sight { game: self.game(), play: trial.play(), legal: trial.legal(), viewer };
        let (recent, _) = self.last_move(&sight);
        painter.scene(sight, &Marks { recent, ..Marks::default() })
    }

    /// How the current round looks.
    pub fn painter(&mut self) -> Arc<Painter> {
        self.painter_of(self.now.trial.round())
    }

    /// How a round looks, given by its number among the games of the match.
    fn painter_of(&mut self, round: usize) -> Arc<Painter> {
        let games = self.loaded.game.games();
        self.painters.resize(games.len(), None);
        let preferences = self.preferences;
        let painters = self.painters.iter_mut().zip(games).zip(&self.loaded.looks).nth(round);
        let ((painter, game), look) = painters.expect("every game of a match has a look");
        painter.get_or_insert_with(|| Arc::new(Painter::new(game, look, preferences))).clone()
    }

    /// What tells the players of the current round apart where their colours do not.
    fn tokens(&mut self) -> Vec<Option<Token>> {
        let round = self.now.trial.round();
        self.tokens.resize(self.loaded.game.games().len(), None);
        let words = self.words_of(round);
        let made = self.tokens[round].clone().unwrap_or_else(|| tokens(words.game, words.look));
        self.tokens[round] = Some(made.clone());
        made
    }

    /// The words for what happens in the current round.
    pub(super) fn words(&self) -> Words<'_> {
        self.words_of(self.now.trial.round())
    }

    fn words_of(&self, round: usize) -> Words<'_> {
        let mut games = self.loaded.game.games().zip(&self.loaded.looks);
        let (game, look) = games.nth(round).expect("every round is one of the games");
        Words { game, look }
    }

    /// The decisions so far, oldest first. In a game with secrets there are none until it is over.
    pub fn history(&self) -> Vec<Turn> {
        if self.has_secrets() && !self.now.trial.is_over() {
            return vec![];
        }
        let after = self.past.made().chain([self.now.made.as_ref()]).skip(1).flatten();
        self.past
            .rounds()
            .zip(after)
            .map(|(round, made)| {
                let words = self.words_of(round);
                Turn { player: made.player, label: words.choice(&made.done) }
            })
            .collect()
    }

    /// The position after a number of decisions, without anything to touch. There is none if the
    /// game has not got that far, or if players still have secrets from each other.
    pub fn recall(&mut self, decisions: usize, budget: &Budget) -> Result<Option<Scene>, Error> {
        let secret = self.has_secrets() && !self.now.trial.is_over();
        if secret || decisions > self.past.len() {
            return Ok(None);
        }
        let earlier = self.past.moment(decisions, &self.loaded, budget)?;
        let round = earlier.as_ref().unwrap_or(&self.now).trial.round();
        let painter = self.painter_of(round);
        let moment = earlier.as_ref().unwrap_or(&self.now);
        let (game, trial) = (self.loaded.game.game(&moment.trial), &moment.trial);
        let sight = Sight { game, play: trial.play(), legal: trial.legal(), viewer: None };
        let is_same_round =
            decisions.checked_sub(1).and_then(|at| self.past.round(at)) == Some(round);
        let made = moment.made.as_ref().filter(|_| is_same_round);
        let recent = made.map(|made| recent(&made.done)).unwrap_or_default();
        Ok(Some(painter.scene(sight, &Marks { recent, ..Marks::default() })))
    }

    /// What the last move told the players, except what only others may read. While the device is
    /// passed on, that is what everybody was told.
    fn notes(&self) -> Vec<String> {
        let actions = self.now.made.iter().flat_map(|made| &made.done.actions);
        let told = actions.filter_map(|action| match &action.effect {
            Effect::Note { message, player } => Some((message, *player)),
            _ => None,
        });
        let viewers: Vec<i32> = match self.pass_to() {
            Some(_) => (1..=self.seats.len() as i32).collect(),
            None => self.viewer().into_iter().map(|viewer| viewer as i32).collect(),
        };
        let is_for_viewers = |message| {
            viewers.iter().all(|&viewer| told.clone().any(|note| note == (message, viewer)))
        };
        let messages = told.clone().map(|(message, _)| message);
        let mut notes: Vec<String> =
            messages.filter(|&message| is_for_viewers(message)).map(ToString::to_string).collect();
        notes.dedup();
        notes
    }

    /// The score of a player as the author wants it shown, with the words that go after it.
    fn score(&self, look: &Look, player: i32, kept: bool) -> (Option<i32>, Option<String>) {
        let trial = &self.now.trial;
        let score = usize::try_from(player).ok().and_then(|at| trial.standing().scores.get(at));
        let Some(wanted) = look.marks.score(player) else {
            return (score.copied().filter(|_| kept), None);
        };
        if wanted.when == When::Never || wanted.when == When::AtEnd && !trial.is_over() {
            return (None, None);
        }
        let score = match &wanted.instead {
            // Counting what other players have would give away what is hidden.
            Some(_) if self.has_secrets() && !trial.is_over() => None,
            Some(number) => {
                let budget = Budget::new(1 << 22, CancelFlag::new());
                Some(number.value(self.game(), trial.play(), &budget))
            }
            None => score.copied(),
        };
        let suffix = Some(wanted.suffix.trim().to_owned()).filter(|suffix| !suffix.is_empty());
        (score, suffix.filter(|_| score.is_some()))
    }

    fn players(&self, mut tokens: Vec<Option<Token>>) -> Vec<PlayerView> {
        tokens.resize(self.seats.len(), None);
        let (game, standing) = (self.game(), self.now.trial.standing());
        let keeps_score = game.flags.has(Flags::SCORE) || self.loaded.game.has_rounds();
        let look = self.words().look;
        let player = |(index, token): (usize, Option<Token>)| {
            let number = index as i32 + 1;
            let (score, score_suffix) = self.score(look, number, keeps_score);
            PlayerView {
                number,
                name: look.players.name(number),
                colour: look.players.colour(number).into(),
                token,
                seat: self.seat(number),
                score,
                score_suffix,
                playing: standing.is_active(number),
                rank: Some(standing.ranks[index + 1]).filter(|&rank| rank > 0.0),
            }
        };
        tokens.into_iter().enumerate().map(player).collect()
    }
}

/// The pieces that a finished move left somewhere else, each with where it started from.
fn moved(m: &Move) -> Vec<Moved> {
    let mut moved: Vec<Moved> = vec![];
    for action in &m.actions {
        let (from, to, stack) = match action.effect {
            Effect::Shift(Shift { from, to, stack, .. }) => (from, to, stack),
            Effect::Copy(Shift { from, to, .. })
            | Effect::ShiftCount { from, to, .. }
            | Effect::ShiftLevels { from, to, .. } => (from, to, false),
            _ => continue,
        };
        // A piece that moves several times is shown going from the first place to the last.
        let carried = moved.iter().position(|m| (m.to.kind, m.to.site) == (from.kind, from.site));
        let start = carried.map_or(from, |at| moved.swap_remove(at).from);
        moved.push(Moved { from: start, to, stack });
    }
    moved
}

/// The places that a finished move went from and to.
fn recent(m: &Move) -> Vec<Place> {
    let places = m
        .actions
        .iter()
        .filter(|action| action.decision)
        .filter_map(|action| action.effect.places().or_else(|| m.chosen_places()));
    let ends = places.flat_map(|(from, to)| [from, to]);
    ends.filter(|place| place.site != OFF).collect()
}
