//! A tutorial: a real game against a gentle computer, with a card that says what to do and what
//! has happened.

use std::sync::Arc;

use ludii_core::budget::{Budget, CancelFlag, Stop};
use ludii_core::chance::Chance;
use ludii_core::equipment::{Component, ContainerKind};
use ludii_core::error::{Error, Stage};
use ludii_core::game::Flags;
use ludii_core::play::{Effect, Move, Place};
use ludii_core::site::{OFF, SiteType};
use serde::{Deserialize, Serialize};

use super::history::History;
use super::{Moment, Seat, Session, illegal};
use crate::chance::Dice;
use crate::picker::{self, Choices, Picker};
use crate::scene::Sight;
use crate::tutor::{Area, Change, Facts, Outcome, Story, tell};

/// How many kinds of piece are looked at, and how many cards are shown of them.
const KINDS: usize = 32;
const CARDS: usize = 8;
/// How many decisions the computer makes before it hands back.
const ANSWER: usize = 40;
/// How many moves the computer tries so as not to end the game.
const TRIED: usize = 12;
/// How long one game may get while an ending is looked for.
const LONGEST: usize = 400;
/// How many moves of each turn are tried for a win while an ending is looked for, and how many
/// legal moves a turn has when trying more than one costs too much.
const SAMPLED: usize = 3;
const WIDE: usize = 60;
/// How many games are played while an ending is looked for.
const GAMES: usize = 200;
/// How much may be spent on looking for an ending, counted in legal moves met.
const SEARCHED: u64 = 200_000;
/// The work that looking for an ending may cost, in the units of a budget.
const WORK: u64 = 3_000_000;
/// After how many turns everyone passes, in a game that is decided by counting.
const QUICK: usize = 30;
/// The learner of a move that nobody at the table made. No piece or hand is owned by it.
const NOBODY: i32 = -1;
/// After how many of the player's moves the ending is offered even if the turn goes on.
const LONG_TURN: u32 = 4;

/// What an app shows next to the board in a tutorial.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Card {
    /// Which part of the tutorial this is.
    pub step: &'static str,
    /// A short title.
    pub heading: String,
    /// What to read.
    pub lines: Vec<String>,
    /// Words from the game's own texts.
    pub quote: Option<Quote>,
    /// What can be done with the card.
    pub buttons: Vec<Button>,
    /// What the player has seen so far.
    pub goals: Vec<Goal>,
}

/// Words that are quoted as they stand.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Quote {
    /// The words.
    pub text: String,
    /// What it is taken from.
    pub from: &'static str,
}

/// A button of a card. The app handles `play` and `leave`, and sends every other back.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Button {
    /// What it does, such as `next`.
    pub act: &'static str,
    /// What is written on it.
    pub label: String,
    /// Whether it is the way onwards.
    pub main: bool,
}

/// One thing that the tutorial wants the player to have seen.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Goal {
    /// What it is.
    pub label: &'static str,
    /// Whether the player has seen it.
    pub done: bool,
}

/// A button of a card that the engine answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Act {
    /// Goes on.
    Next,
    /// Goes on to how the game ends.
    Ending,
    /// Sets up the winning position again.
    Again,
    /// Makes the winning move.
    Reveal,
}

#[derive(Clone, Debug)]
pub(super) struct Lesson<C> {
    facts: Arc<Facts>,
    /// The chance that the computer plays with.
    dice: Dice,
    step: Step<C>,
    /// The kinds of piece that are shown, those that are told alike together, as numbers of
    /// components.
    pieces: Vec<Vec<usize>>,
    /// What has happened since the player last pressed a button or moved.
    told: Vec<String>,
    /// Remarks that are made once, when something first happens.
    remarks: Vec<&'static str>,
    /// How many moves the player has made.
    moved: u32,
    saw_turn: bool,
    saw_pieces: bool,
    saw_end: bool,
}

#[derive(Clone, Debug)]
enum Step<C> {
    Welcome,
    /// One kind of piece.
    Piece(usize),
    /// The game is played.
    Play,
    /// How the game ends, in words.
    Ends,
    /// A position that can be won at once.
    Win(Box<Winning<C>>),
    Missed(Box<Winning<C>>),
    Won,
    /// A finished game, where none could be set up to be won.
    Shown,
    Done,
}

/// What is said of a kind of piece: how it moves, whether there is more, and the rules' words.
type Told = (Vec<String>, bool, Option<String>);

/// A position that was found by playing a game to its end.
enum Found<C> {
    /// One that the player can win.
    Win(Winning<C>),
    /// One whose last move shows an end.
    End(Winning<C>),
}

/// A position from which one decision wins.
#[derive(Clone, Debug)]
struct Winning<C> {
    before: Moment<C>,
    /// The position before that, for the marks of the last move.
    prior: Option<Moment<C>>,
    answer: usize,
    winner: i32,
}

impl<C: Chance + Clone> Session<C> {
    /// Turns a new game into a tutorial. Whoever is first at the table is the player.
    pub(crate) fn teach(&mut self, facts: Arc<Facts>, dice: Dice) {
        let players = self.seats.len();
        self.seats = vec![Seat::Computer; players];
        if let Some(first) = self.seats.first_mut() {
            *first = Seat::Human;
        }
        let pieces = self.grouped(self.kinds(), &facts);
        self.lesson = Some(Box::new(Lesson {
            facts,
            dice,
            step: Step::Welcome,
            pieces,
            told: vec![],
            remarks: vec![],
            moved: 0,
            saw_turn: false,
            saw_pieces: false,
            saw_end: false,
        }));
        self.changed();
    }

    /// Carries out a button of the tutorial's card. If it fails, nothing has changed.
    pub fn coach(&mut self, act: Act, budget: &Budget) -> Result<(), Error> {
        let mut next = self.clone();
        next.press(act, budget)?;
        *self = next;
        Ok(())
    }

    fn press(&mut self, act: Act, budget: &Budget) -> Result<(), Error> {
        let no_lesson = || illegal("This game is not a tutorial");
        let step = self.lesson.as_ref().ok_or_else(no_lesson)?.step.clone();
        let computer = self.waits_for_computer();
        let over = self.now.trial.is_over();
        match (act, step) {
            (Act::Next, Step::Welcome) => self.show_piece(0),
            (Act::Next, Step::Piece(at)) => self.show_piece(at + 1),
            (Act::Next, Step::Play) if over => self.explain_end(),
            (Act::Next, Step::Play) if computer => self.answer(budget)?,
            (Act::Ending, Step::Welcome | Step::Piece(_) | Step::Play) => self.explain_end(),
            (Act::Next, Step::Ends) if self.has_won() || !self.can_show_win() => {
                if let Some(lesson) = &mut self.lesson {
                    lesson.told.clear();
                    lesson.step = Step::Done;
                }
            }
            (Act::Next, Step::Ends) => self.set_win(budget)?,
            (Act::Again, Step::Missed(winning)) => self.set_up(*winning),
            (Act::Reveal, Step::Win(winning) | Step::Missed(winning)) => {
                let answer = winning.answer;
                self.set_up(*winning);
                self.decide(answer, budget)?;
                self.go(Step::Won);
            }
            (Act::Next, Step::Won | Step::Shown) => {
                if let Some(lesson) = &mut self.lesson {
                    lesson.told.clear();
                    lesson.step = Step::Done;
                }
            }
            _ => return Err(illegal("The tutorial cannot do that now")),
        }
        self.changed();
        Ok(())
    }

    fn go(&mut self, step: Step<C>) {
        if let Some(lesson) = &mut self.lesson {
            lesson.step = step;
        }
    }

    /// Goes to a kind of piece, or on to play once there is none left.
    fn show_piece(&mut self, at: usize) {
        let Some(lesson) = &mut self.lesson else { return };
        let Some(kinds) = lesson.pieces.get(at).cloned() else {
            lesson.step = Step::Play;
            lesson.saw_pieces = true;
            lesson.told.clear();
            self.picker.clear();
            return;
        };
        lesson.step = Step::Piece(at);
        lesson.saw_pieces |= at + 1 == lesson.pieces.len();
        // One that can move is picked, so that the places it can go to show.
        self.picker.clear();
        if self.waits_for_computer() {
            return;
        }
        let legal = self.now.trial.legal();
        let state = &self.now.trial.play().state;
        let is_shown = |from: Place| {
            let what = usize::try_from(state.what(from.kind, from.site));
            what.is_ok_and(|what| kinds.contains(&what))
        };
        let from = legal.iter().find_map(|m| match picker::places(m)[..] {
            [from, _] if is_shown(from) => Some(from),
            _ => None,
        });
        if let Some(from) = from {
            let mut picker = Picker::default();
            picker.pick(from, &Choices::new(legal, self.chooser()));
            self.picker = picker;
        }
    }

    fn explain_end(&mut self) {
        self.picker.clear();
        if let Some(lesson) = &mut self.lesson {
            lesson.step = Step::Ends;
            lesson.saw_end = true;
        }
    }

    /// The kinds of piece that the player starts with or can put down.
    fn kinds(&self) -> Vec<usize> {
        let trial = &self.now.trial;
        let game = self.game();
        let learner = trial.player_at(1);
        let sight = Sight {
            game,
            play: trial.play(),
            legal: trial.legal(),
            viewer: usize::try_from(learner).ok().filter(|_| self.has_secrets()),
        };
        let board = game.equipment.board.default_site;
        let on_board = 0..game.equipment.board.topology.elements(board).len() as i32;
        let beside = game.equipment.containers.iter().skip(1).flat_map(|c| c.numbers());
        let places =
            on_board.map(|site| (board, site)).chain(beside.map(|site| (SiteType::Cell, site)));
        let mut here: Vec<usize> =
            places.filter_map(|(kind, site)| sight.levels(kind, site).last()?.1.what).collect();
        let added = trial.legal().iter().flat_map(|m| &m.actions);
        here.extend(added.filter_map(|action| match action.effect {
            Effect::Add { what, .. } => usize::try_from(what).ok(),
            _ => None,
        }));
        let components = &game.equipment.components;
        let owner = |what: usize| components.get(what).map(|c| c.owner);
        let players = self.seats.len() as i32;
        let own = here.iter().any(|&what| owner(what) == Some(learner));
        let mut kinds: Vec<usize> = vec![];
        for what in here {
            let owner = owner(what);
            let shared = owner.is_some_and(|owner| !(1..=players).contains(&owner));
            let wanted = if own { owner == Some(learner) } else { shared };
            let die = components.get(what).is_none_or(|c| c.is_die());
            if wanted && !die && !kinds.contains(&what) && kinds.len() < KINDS {
                kinds.push(what);
            }
        }
        kinds
    }

    /// Puts together the kinds of piece of which the same is to be said.
    fn grouped(&self, mut kinds: Vec<usize>, facts: &Facts) -> Vec<Vec<usize>> {
        kinds.sort_unstable();
        let words = self.words();
        let components = &self.game().equipment.components;
        let mut groups: Vec<(Told, Vec<usize>)> = vec![];
        for kind in kinds {
            let Some(component) = components.get(kind) else { continue };
            let (ways, more) = movement(facts, component);
            let quote = facts.quotes.about_piece(&words.component(component));
            let key = (ways, more, quote);
            match groups.iter_mut().find(|(other, _)| *other == key) {
                Some((_, group)) => group.push(kind),
                None => groups.push((key, vec![kind])),
            }
        }
        groups.into_iter().take(CARDS).map(|(_, group)| group).collect()
    }

    /// Whether the game is over and the player has won it.
    fn has_won(&self) -> bool {
        let trial = &self.now.trial;
        trial.is_over() && trial.standing().winners.contains(&trial.player_at(1))
    }

    /// Makes one decision and notes what it did.
    fn decide(&mut self, choice: usize, budget: &Budget) -> Result<(), Error> {
        self.choose(choice, budget)?;
        self.observe();
        Ok(())
    }

    /// Lets the computer play until the player has to choose again.
    fn answer(&mut self, budget: &Budget) -> Result<(), Error> {
        if let Some(lesson) = &mut self.lesson {
            lesson.told.clear();
        }
        let mut last = None;
        for _ in 0..ANSWER {
            if !self.waits_for_computer() {
                break;
            }
            let mover = self.mover();
            if mover != last
                && let Some(dice) = self.dice_shown()
            {
                let name = self.words().player(mover.unwrap_or(0));
                if let Some(lesson) = &mut self.lesson {
                    lesson.told.push(format!("{name} rolled {dice}."));
                }
            }
            last = mover;
            let Some(choice) = self.gentle(budget) else { break };
            self.decide(choice, budget)?;
        }
        if let Some(lesson) = &mut self.lesson {
            lesson.saw_turn |= lesson.moved > 0;
        }
        Ok(())
    }

    /// The player's own decision, after the session has carried it out.
    pub(super) fn learnt(&mut self, before: usize, budget: &Budget) -> Result<(), Error> {
        if self.lesson.is_none() {
            return Ok(());
        }
        // Everyone who chooses at the same time as the player does so now.
        while !self.together.is_empty() && self.waits_for_computer() {
            let Some(choice) = self.gentle(budget) else { break };
            self.choose(choice, budget)?;
        }
        if self.past.len() == before {
            return Ok(());
        }
        if let Some(lesson) = &mut self.lesson {
            lesson.told.clear();
        }
        self.observe();
        let over = self.now.trial.is_over();
        let mover = self.now.made.as_ref().map_or(0, |made| made.player);
        let won = over && self.now.trial.standing().winners.contains(&mover);
        let alone = self.seats.len() < 2;
        let Some(lesson) = &mut self.lesson else { return Ok(()) };
        lesson.moved += 1;
        lesson.saw_turn |= alone;
        lesson.step = match std::mem::replace(&mut lesson.step, Step::Play) {
            Step::Win(_) if won => Step::Won,
            // The position to be won is kept, whatever is played after a miss.
            Step::Win(winning) | Step::Missed(winning) => Step::Missed(winning),
            _ => Step::Play,
        };
        Ok(())
    }

    /// Adds what the last decision did to what the player is told.
    fn observe(&mut self) {
        let Some(story) = self.story(self.now.trial.player_at(1)) else { return };
        let over = self.now.trial.is_over();
        let again = !over && !self.waits_for_computer();
        let scores = self.changed_scores();
        let Some(lesson) = &mut self.lesson else { return };
        lesson.told.extend(story.lines);
        lesson.told.extend(scores);
        let remarks = [
            (story.took, "A piece that is taken leaves the board."),
            (story.promoted, "In this game a piece can turn into another kind."),
            (story.passed, "When there is nothing to do, a turn is passed."),
            (story.swapped, "This game lets a player swap sides instead of moving."),
            (story.turned, "Pieces can be turned over in this game."),
        ];
        for (seen, remark) in remarks {
            if seen && !lesson.remarks.contains(&remark) {
                lesson.remarks.push(remark);
                lesson.told.push(remark.to_owned());
            }
        }
        let player_again = "It is still your turn.";
        if again && lesson.told.last().is_some_and(|line| line != player_again) {
            let mover = self.now.made.as_ref().map(|made| made.player);
            let learner = self.now.trial.player_at(1);
            if mover == Some(learner) {
                lesson.told.push(player_again.to_owned());
            }
        }
    }

    /// What the last decision did, told to a player, or to [`NOBODY`].
    fn story(&self, learner: i32) -> Option<Story> {
        let lesson = self.lesson.as_ref()?;
        let (before, made) = (self.past.latest()?, self.now.made.as_ref()?);
        if before.round() != self.now.trial.round() {
            let line = "That game of the match is over.".to_owned();
            return Some(Story { lines: vec![line], ..Story::default() });
        }
        let viewer = usize::try_from(self.now.trial.player_at(1)).ok();
        let viewer = viewer.filter(|_| self.has_secrets());
        let game = self.game();
        let earlier = Sight { game, play: before.play(), legal: before.legal(), viewer };
        let trial = &self.now.trial;
        let now = Sight { game, play: trial.play(), legal: trial.legal(), viewer };
        Some(tell(&Change {
            words: self.words(),
            before: earlier,
            after: now,
            done: &made.done,
            mover: made.player,
            learner,
            sows: lesson.facts.told.sows,
        }))
    }

    /// The scores, if the last decision changed any.
    fn changed_scores(&self) -> Option<String> {
        let before = self.past.latest()?;
        if !self.game().flags.has(Flags::SCORE) || before.round() != self.now.trial.round() {
            return None;
        }
        let (was, is) = (&before.standing().scores, &self.now.trial.standing().scores);
        if was == is {
            return None;
        }
        let words = self.words();
        let told = is.iter().enumerate().skip(1);
        let told = told.map(|(player, score)| format!("{} {score}", words.player(player as i32)));
        Some(format!("The score is now {}.", told.collect::<Vec<_>>().join(", ")))
    }

    /// A move for the computer: a simple one that shows something, and does not end the game if
    /// another will do.
    fn gentle(&mut self, budget: &Budget) -> Option<usize> {
        let takes = |m: &Move| m.actions.iter().any(is_taking);
        let mut moves = self.sensible(&self.now);
        let lesson = self.lesson.as_mut()?;
        shuffle(&mut moves, &mut lesson.dice);
        if !lesson.remarks.iter().any(|remark| remark.starts_with("A piece that is taken")) {
            let legal = self.now.trial.legal();
            moves.sort_by_key(|&choice| !legal.get(choice).is_some_and(takes));
        }
        if self.is_together() {
            return moves.first().copied();
        }
        let goes_on = |choice: &&usize| {
            let next = self.now.after(&self.loaded, vec![**choice], budget);
            next.is_ok_and(|next| !next.trial.is_over())
        };
        moves.iter().take(TRIED).find(goes_on).or_else(|| moves.first()).copied()
    }

    /// The legal moves without those that swap sides, and without passing unless there is nothing
    /// else.
    fn sensible(&self, moment: &Moment<C>) -> Vec<usize> {
        let legal = moment.trial.legal();
        let mover = if self.is_together() { self.mover() } else { None };
        let is = |m: &Move, wanted: fn(&Effect) -> bool| {
            m.actions.iter().any(|action| action.decision && wanted(&action.effect))
        };
        let mine =
            (0..legal.len()).filter(|&at| mover.is_none_or(|mover| legal[at].mover == mover));
        let mine: Vec<usize> = mine
            .filter(|&at| !is(&legal[at], |e| matches!(e, Effect::SwapPlayers { .. })))
            .collect();
        let moving: Vec<usize> = mine
            .iter()
            .copied()
            .filter(|&at| !is(&legal[at], |e| matches!(e, Effect::Pass { .. })))
            .collect();
        if moving.is_empty() { mine } else { moving }
    }

    /// Whether the tutorial can set up a position to be won.
    fn can_show_win(&self) -> bool {
        let flags = self.game().flags;
        self.seats.len() > 1 && !flags.has(Flags::HIDDEN) && !flags.has(Flags::SIMULTANEOUS)
    }

    fn set_win(&mut self, budget: &Budget) -> Result<(), Error> {
        let found = if self.can_show_win() { self.find_end(budget)? } else { None };
        match found {
            Some(Found::Win(winning)) => self.set_up(winning),
            Some(Found::End(last)) => {
                self.put_on_board(&last);
                self.choose(last.answer, budget)?;
                // Nobody at the table made this move, so it is told of by name.
                let story = self.story(NOBODY);
                if let Some(lesson) = &mut self.lesson {
                    lesson.told = story.map(|story| story.lines).unwrap_or_default();
                    lesson.step = Step::Shown;
                }
            }
            None => {
                if let Some(lesson) = &mut self.lesson {
                    lesson.told = vec!["No ending could be set up to show you here.".into()];
                    lesson.step = Step::Done;
                }
            }
        }
        Ok(())
    }

    /// Puts a winning position on the board, with the player on the side that wins.
    fn set_up(&mut self, winning: Winning<C>) {
        let seat = self.now.trial.seat_of(winning.winner);
        for (number, player) in (1..).zip(&mut self.seats) {
            *player = if number == seat { Seat::Human } else { Seat::Computer };
        }
        self.put_on_board(&winning);
        self.go(Step::Win(Box::new(winning)));
    }

    /// Puts a position that was found on the board.
    fn put_on_board(&mut self, winning: &Winning<C>) {
        self.past = History::default();
        if let Some(prior) = &winning.prior {
            self.past.push(prior.clone());
        }
        self.now = winning.before.clone();
        self.undone.clear();
        self.settle();
        if let Some(lesson) = &mut self.lesson {
            lesson.told.clear();
        }
    }

    /// Plays games until one can be won by the next decision. A win of the player's own side is
    /// best. Failing that, any game that was played to its end will do to show one.
    fn find_end(&mut self, budget: &Budget) -> Result<Option<Found<C>>, Error> {
        // A game from its beginning, whatever has been played here.
        let start = Moment::start(&self.loaded, &self.start, budget)?;
        let learner = start.trial.player_at(1);
        let Some(lesson) = self.lesson.as_ref() else { return Ok(None) };
        let mut dice = lesson.dice.clone();
        let counted = lesson.facts.told.endings.iter().any(|ending| ending.counted);
        let (mut theirs, mut shown, mut spent) = (None, None, 0);
        let allowed = budget.left();
        'games: for game in 0..GAMES {
            // Every other game is cut short early, after few moves.
            let quick = if game % 2 == 0 { QUICK } else { 1 + game / 2 };
            let (mut moment, mut prior) = (start.clone(), None);
            for turn in 0..LONGEST {
                if spent > SEARCHED || allowed - budget.left() > WORK || budget.is_spent() {
                    break 'games;
                }
                if moment.trial.is_over() {
                    break;
                }
                let mut moves = self.sensible(&moment);
                let late = spent > SEARCHED * 2 / 3 || allowed - budget.left() > WORK * 2 / 3;
                if counted && (turn >= quick || late) {
                    let passes = |m: &Move| {
                        m.actions.iter().any(|a| matches!(a.effect, Effect::Pass { .. }))
                    };
                    if let Some(pass) = moment.trial.legal().iter().position(passes) {
                        moves = vec![pass];
                    }
                }
                shuffle(&mut moves, &mut dice);
                let mover = i32::try_from(moment.trial.play().state.turn.mover).unwrap_or(0);
                let mut next = None;
                let sampled = if moment.trial.legal().len() > WIDE { 1 } else { SAMPLED };
                for &choice in moves.iter().take(sampled) {
                    spent += moment.trial.legal().len() as u64 + 4;
                    // Work that runs out ends the search, and so does being told to stop.
                    let Ok(tried) = moment.after(&self.loaded, vec![choice], budget) else {
                        break 'games;
                    };
                    if !tried.trial.is_over() {
                        // The player's side takes the move that leaves the others fewest replies.
                        let replies = match tried.trial.play().state.turn.mover {
                            after
                                if mover == learner
                                    && after != moment.trial.play().state.turn.mover =>
                            {
                                tried.trial.legal().len()
                            }
                            _ => usize::MAX,
                        };
                        if next.as_ref().is_none_or(|(least, _)| replies < *least) {
                            next = Some((replies, tried));
                        }
                        continue;
                    }
                    let winners = &tried.trial.standing().winners;
                    if winners.is_empty() {
                        continue;
                    }
                    let end = Winning {
                        before: moment.clone(),
                        prior: prior.clone(),
                        answer: choice,
                        winner: mover,
                    };
                    if winners.contains(&mover) && moves.len() > 2 {
                        if mover == learner {
                            return Ok(Some(Found::Win(end)));
                        }
                        theirs.get_or_insert(end);
                    } else {
                        shown.get_or_insert(end);
                        // Where the count decides, one finished game is enough.
                        if counted {
                            break 'games;
                        }
                    }
                }
                let Some((_, next)) = next else { break };
                prior = Some(std::mem::replace(&mut moment, next));
            }
        }
        if budget.stopped() == Some(Stop::Cancelled) {
            budget.check(Stage::Playing)?;
        }
        Ok(theirs.map(Found::Win).or(shown.map(Found::End)))
    }

    /// Whether the board is to mark where the player can touch. While there is only something to
    /// read it is not.
    pub(super) fn marks_moves(&self) -> bool {
        match self.lesson.as_ref().map(|lesson| &lesson.step) {
            None | Some(Step::Play | Step::Win(_)) => true,
            Some(Step::Piece(_)) => !self.picker.picked().is_empty(),
            Some(_) => false,
        }
    }

    /// The places that the card speaks of.
    pub(super) fn shown(&self) -> Vec<Place> {
        let Some(lesson) = &self.lesson else { return vec![] };
        match &lesson.step {
            Step::Piece(at) => {
                let kinds = lesson.pieces.get(*at).into_iter().flatten();
                kinds.flat_map(|&kind| self.places_of(kind)).collect()
            }
            Step::Ends => {
                let endings = lesson.facts.told.endings.iter();
                let areas = endings.filter(|e| e.words.is_some()).filter_map(|e| e.area.as_ref());
                areas.flat_map(|area| self.places_in(area)).collect()
            }
            _ => vec![],
        }
    }

    /// Where the player sees pieces of a kind.
    fn places_of(&self, what: usize) -> Vec<Place> {
        let game = self.game();
        let trial = &self.now.trial;
        let viewer = usize::try_from(trial.player_at(1)).ok().filter(|_| self.has_secrets());
        let sight = Sight { game, play: trial.play(), legal: trial.legal(), viewer };
        let board = game.equipment.board.default_site;
        let on_board = 0..game.equipment.board.topology.elements(board).len() as i32;
        let beside = game.equipment.containers.iter().skip(1).flat_map(|c| c.numbers());
        let places = on_board
            .map(|site| Place::new(board, site))
            .chain(beside.map(|site| Place::new(SiteType::Cell, site)));
        places
            .filter(|at| {
                sight.levels(at.kind, at.site).last().is_some_and(|(_, p)| p.what == Some(what))
            })
            .collect()
    }

    /// The sites that an end rule speaks of.
    fn places_in(&self, area: &Area) -> Vec<Place> {
        let game = self.game();
        let trial = &self.now.trial;
        let learner = trial.player_at(1);
        let players = self.seats.len() as i32;
        let owner = if area.next { learner % players.max(1) + 1 } else { learner };
        let wanted = |name: &str, who: i32| {
            who == owner && area.name.as_deref().is_none_or(|wanted| name == wanted)
        };
        let budget = Budget::new(1 << 22, CancelFlag::new());
        let regions = game.region_sites(wanted, false, trial.play(), &budget);
        let kind = game.default_site;
        regions.iter().flat_map(|(_, sites)| sites.iter()).map(|s| Place::new(kind, s)).collect()
    }

    /// The card of the tutorial, if this game is one.
    pub(super) fn card(&self) -> Option<Card> {
        let lesson = self.lesson.as_ref()?;
        let goal = |label, done| Goal { label, done };
        let goals = vec![
            goal("A turn", lesson.saw_turn),
            goal("The pieces", lesson.saw_pieces),
            goal("How it ends", lesson.saw_end),
        ];
        let mut card = Card {
            step: "play",
            heading: String::new(),
            lines: vec![],
            quote: None,
            buttons: vec![],
            goals,
        };
        match &lesson.step {
            Step::Welcome => self.welcome(lesson, &mut card),
            Step::Piece(at) => self.piece_card(lesson, *at, &mut card),
            Step::Play => self.play_card(lesson, &mut card),
            Step::Ends => self.ends_card(lesson, &mut card),
            Step::Win(_) => self.win_card(&mut card),
            Step::Missed(_) => {
                card.step = "missed";
                card.heading = "Not that one".into();
                card.lines = lesson.told.clone();
                card.lines.push("That move does not win from here.".into());
                card.buttons = vec![button("again", "Try again"), other("reveal", "Show me")];
            }
            Step::Shown => {
                card.step = "shown";
                card.heading = "This is how it ends".into();
                card.lines.push("This game was played out just now. Its last move:".into());
                card.lines.extend(lesson.told.clone());
                let status = self.words().status(&[], self.now.trial.standing(), self.you());
                card.lines.push(format!("{status}."));
                card.lines.extend(self.final_scores());
                card.buttons = vec![button("next", "Finish")];
            }
            Step::Won => {
                card.step = "won";
                card.heading = "That wins".into();
                card.lines = lesson.told.clone();
                card.lines.extend(self.only_way(lesson));
                card.buttons = vec![button("next", "Finish")];
            }
            Step::Done => {
                card.step = "done";
                card.heading = "That is the game".into();
                card.lines = lesson.told.clone();
                let seen: Vec<String> = card
                    .goals
                    .iter()
                    .filter(|goal| goal.done)
                    .map(|goal| goal.label.to_lowercase())
                    .collect();
                if !seen.is_empty() {
                    card.lines.push(format!("You have seen: {}.", seen.join(", ")));
                }
                card.lines.push("Play a game of your own now.".into());
                card.buttons = vec![button("play", "Play a game"), other("leave", "Back")];
            }
        }
        Some(card)
    }

    fn welcome(&self, lesson: &Lesson<C>, card: &mut Card) {
        let facts = &lesson.facts;
        let terms = &facts.terms;
        card.step = "welcome";
        card.heading = format!("Learn to play {}", facts.title);
        card.lines
            .push("We will go through a turn, what the pieces do and how the game ends.".into());
        let name = |at: usize| terms.names.get(at).cloned().unwrap_or_default();
        card.lines.push(match terms.players {
            1 => "This is a game for one player.".into(),
            2 => format!("You are {}. The computer is {}, and plays simply.", name(0), name(1)),
            n => format!("You are {}. The computer plays the other {}, simply.", name(0), n - 1),
        });
        if facts.rounds > 1 {
            let rounds = facts.rounds;
            card.lines
                .push(format!("This is a match of {rounds} games. The tutorial covers the first."));
        }
        card.quote = Some(facts.summary.clone())
            .filter(|summary| !summary.is_empty())
            .map(|text| Quote { text, from: "About the game" });
        card.buttons = vec![button("next", "Show me")];
    }

    fn piece_card(&self, lesson: &Lesson<C>, at: usize, card: &mut Card) {
        card.step = "piece";
        card.buttons = vec![button("next", "Next")];
        let Some(kinds) = lesson.pieces.get(at) else { return };
        let components = &self.game().equipment.components;
        let shown: Vec<_> = kinds.iter().filter_map(|&kind| components.get(kind)).collect();
        let Some(&first) = shown.first() else { return };
        let words = self.words();
        // Kinds that differ only by a number are spoken of as one.
        let mut names: Vec<String> = vec![];
        for component in &shown {
            let name = words.component(component);
            let name = name.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end().to_owned();
            if !names.contains(&name) {
                names.push(name);
            }
        }
        let learner = self.now.trial.player_at(1);
        let whose = if first.owner == learner { "Your" } else { "The" };
        card.heading = format!("{whose} {}", listed(&names));
        let (ways, more) = movement(&lesson.facts, first);
        let told = !ways.is_empty();
        if told && names.len() > 1 {
            card.lines.push("These all move in the same way.".into());
        }
        if !told && lesson.facts.told.sows {
            let sown = "Pieces are sown here: those in a hole are picked up and dropped into the \
                        holes that follow.";
            card.lines.push(sown.into());
        }
        card.lines.extend(ways);
        if told && more {
            card.lines.push("There is more to it, which is not covered here.".into());
        }
        let quotes = &lesson.facts.quotes;
        // Where nothing can be told, what the rules say of moving stands in, but only once.
        let by_name = match &names[..] {
            [_] => quotes.about_piece(&words.component(first)),
            _ => None,
        };
        let general = || (!told && at == 0).then(|| quotes.about_moving()).flatten();
        let text = by_name.filter(|_| !told || more).or_else(general);
        card.quote = text.map(|text| Quote { text, from: "The game’s rules" });
        let added = self.now.trial.legal().iter().flat_map(|m| &m.actions).any(|action| {
            matches!(action.effect, Effect::Add { what, .. }
                if usize::try_from(what).is_ok_and(|what| kinds.contains(&what)))
        });
        if kinds.iter().any(|&kind| !self.places_of(kind).is_empty()) {
            card.lines.push("They are ringed.".into());
        } else if added {
            card.lines.push("You put these on the board.".into());
        } else {
            card.lines.push("None are on the board yet.".into());
        }
        if !self.picker.picked().is_empty() {
            card.lines.push("The marks show where one of them can go now.".into());
        }
    }

    fn play_card(&self, lesson: &Lesson<C>, card: &mut Card) {
        card.lines = lesson.told.clone();
        if self.now.trial.is_over() {
            card.step = "over";
            let words = self.words();
            card.heading = words.status(&[], self.now.trial.standing(), self.you());
            card.buttons = vec![button("next", "How the game ends")];
            return;
        }
        if self.waits_for_computer() {
            card.step = "waiting";
            let mover = self.mover().unwrap_or(0);
            let name = self.words().player(mover);
            let quiet = lesson.told.is_empty();
            card.heading = if quiet { format!("{name} moves") } else { "What happened".into() };
            if lesson.told.is_empty() {
                card.lines.push("Watch what happens.".into());
            }
            let label = if self.seats.len() > 2 {
                "Let the others play".to_owned()
            } else {
                format!("{name}’s turn")
            };
            card.buttons = vec![Button { act: "next", label, main: true }];
            return;
        }
        card.heading = "Your turn".into();
        card.lines.extend(self.hints(lesson));
        if !lesson.saw_turn {
            // The ending is offered during a long turn.
            if lesson.moved >= LONG_TURN {
                card.buttons = vec![other("ending", "How does it end?")];
            }
            let quotes = &lesson.facts.quotes;
            let sowing = lesson.facts.told.sows.then(|| quotes.about_sowing()).flatten();
            let text = sowing.or_else(|| quotes.about_turns());
            card.quote = text.map(|text| Quote { text, from: "The game’s rules" });
        } else {
            card.buttons = vec![other("ending", "How does it end?")];
        }
    }

    /// What the player can do now, as the legal moves have it.
    fn hints(&self, lesson: &Lesson<C>) -> Vec<String> {
        let legal = self.now.trial.legal();
        let mover = self.chooser();
        let moves: Vec<&Move> =
            legal.iter().filter(|m| mover.is_none_or(|mover| m.mover == mover)).collect();
        let is_pass = |m: &&Move| {
            m.actions.iter().any(|a| a.decision && matches!(a.effect, Effect::Pass { .. }))
        };
        let others: Vec<&Move> = moves.iter().copied().filter(|m| !is_pass(m)).collect();
        if others.is_empty() {
            return vec!["There is nothing to move this time. Press Pass.".into()];
        }
        let mut lines = vec![];
        let (mut pieces, mut hand, mut put, mut pick, mut named) = (0, 0, 0, 0, 0);
        let board = self.game().equipment.board.default_site;
        let on_board = self.game().equipment.board.topology.elements(board).len() as i32;
        for m in &others {
            match picker::places(m)[..] {
                [from, _] if from.kind == board && from.site < on_board => pieces += 1,
                [_, _] => hand += 1,
                [_] if m.actions.iter().any(|a| {
                    a.decision && matches!(a.effect, Effect::Add { .. } | Effect::Insert { .. })
                }) =>
                {
                    put += 1;
                }
                [_] => pick += 1,
                _ => named += 1,
            }
        }
        let terms = &lesson.facts.terms;
        let place = terms.place;
        let most = [pieces, hand, put, pick, named].into_iter().max().unwrap_or(0);
        lines.push(if !self.picker.picked().is_empty() {
            "Now tap where it should go.".into()
        } else if most == pieces {
            "Tap one of your ringed pieces, then where it should go.".into()
        } else if most == hand {
            format!("Tap a ringed piece beside the board, then the {place} for it.")
        } else if most == put {
            format!("Tap a marked {place} to put a piece there.")
        } else if most == pick && lesson.facts.told.sows {
            "Tap a ringed hole to sow what is in it.".into()
        } else if most == pick {
            format!("Tap one of the marked {}.", terms.places)
        } else {
            "Choose with one of the buttons.".into()
        });
        if moves.len() > others.len() {
            lines.push("You may also pass.".into());
        }
        let player = i32::try_from(self.now.trial.play().state.turn.mover).unwrap_or(0);
        let takes = |m: &&Move| m.actions.iter().any(|a| self.takes_from_another(a, player));
        let taking = others.iter().filter(|m| takes(m)).count();
        if taking == others.len() {
            lines.push("Every move you have now takes a piece.".into());
            if lesson.facts.told.must_take {
                lines.push("In this game you must take when you can.".into());
            }
        } else if taking > 0 {
            lines.push("You can take a piece this turn.".into());
        }
        lines.extend(self.dice_shown().map(|dice| format!("The dice show {dice}.")));
        lines
    }

    fn takes_from_another(&self, action: &ludii_core::play::Action, mover: i32) -> bool {
        let state = &self.now.trial.play().state;
        let at = match action.effect {
            Effect::Remove(at) => at,
            Effect::RemoveLater { kind, site } => {
                Place::new(kind.unwrap_or(self.game().default_site), site)
            }
            _ => return false,
        };
        at.site != OFF && state.what(at.kind, at.site) != 0 && state.who(at.kind, at.site) != mover
    }

    fn dice_shown(&self) -> Option<String> {
        let game = self.game();
        let trial = &self.now.trial;
        let sight = Sight { game, play: trial.play(), legal: trial.legal(), viewer: None };
        let dice = game.equipment.containers.iter();
        let dice = dice.filter(|c| matches!(c.kind, ContainerKind::Dice { .. }));
        let shown: Vec<String> = dice
            .flat_map(|hand| hand.numbers())
            .filter(|&site| !sight.is_used_die(site))
            .filter_map(|site| {
                let piece = sight.piece(SiteType::Cell, site, 0)?;
                let die = game.equipment.components.get(piece.what?)?;
                let face = die.faces().get(usize::try_from(piece.state?).ok()?)?;
                Some(face.to_string())
            })
            .collect();
        (!shown.is_empty()).then(|| shown.join(" and "))
    }

    /// The scores, in a game that keeps them.
    fn final_scores(&self) -> Option<String> {
        if !self.game().flags.has(Flags::SCORE) {
            return None;
        }
        let words = self.words();
        let scores = self.now.trial.standing().scores.iter().enumerate().skip(1);
        let told = scores.map(|(player, score)| format!("{} {score}", words.player(player as i32)));
        Some(format!("The final score is {}.", told.collect::<Vec<_>>().join(", ")))
    }

    fn ends_card(&self, lesson: &Lesson<C>, card: &mut Card) {
        card.step = "ends";
        card.heading = "How the game ends".into();
        let endings = &lesson.facts.told.endings;
        card.lines = endings.iter().filter_map(|ending| ending.words.clone()).collect();
        let unknown = endings.iter().any(|ending| ending.words.is_none() || ending.partial);
        if card.lines.is_empty() {
            card.lines.push("This game’s way of ending cannot be put into words here.".into());
        } else if unknown {
            card.lines.push("There are other ways for this game to end too.".into());
        }
        if endings.iter().any(|ending| ending.counted) && self.game().flags.has(Flags::SCORE) {
            card.lines.push("The score is shown beside the board.".into());
        }
        if !self.shown().is_empty() {
            card.lines.push("The places it speaks of are ringed.".into());
        }
        card.quote = lesson
            .facts
            .quotes
            .about_winning()
            .map(|text| Quote { text, from: "The game’s rules" });
        let label = if self.can_show_win() && !self.has_won() { "Show me a win" } else { "Finish" };
        card.buttons = vec![button("next", label)];
    }

    fn win_card(&self, card: &mut Card) {
        card.step = "win";
        card.heading = "Now win it".into();
        let learner = self.mover().unwrap_or(0);
        let name = self.words().player(learner);
        card.lines = vec![
            "This position is from a game that was played just now.".into(),
            format!("You are {name}. Find a move that wins."),
        ];
        card.lines.extend(self.dice_shown().map(|dice| format!("The dice show {dice}.")));
        card.buttons = vec![other("reveal", "Show me")];
    }

    /// The end rule that was just used, if the game has only one way to be won.
    fn only_way(&self, lesson: &Lesson<C>) -> Option<String> {
        match &lesson.facts.told.endings[..] {
            [only] if only.result == Outcome::MoverWins => only.words.clone(),
            _ => None,
        }
    }
}

/// How a piece moves, as far as the rules are understood, and whether there is more to it.
fn movement(facts: &Facts, component: &Component) -> (Vec<String>, bool) {
    let is_this =
        |piece: &str| component.short_name.as_deref() == Some(piece) || component.name == piece;
    let movements = facts.told.movements.iter().filter(|movement| {
        is_this(&movement.piece)
            && movement.owner.is_none_or(|owner| owner as i32 == component.owner)
    });
    let (mut ways, mut more) = (vec![], false);
    for movement in movements {
        ways.extend(movement.ways.iter().cloned());
        more |= movement.more;
    }
    (ways, more)
}

/// Names as they are listed in a heading.
fn listed(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [first, second] => format!("{first} and {second}"),
        [first, second, third] => format!("{first}, {second} and {third}"),
        [first, second, rest @ ..] => format!("{first}, {second} and {} more", rest.len()),
    }
}

fn button(act: &'static str, label: &str) -> Button {
    Button { act, label: label.to_owned(), main: true }
}

fn other(act: &'static str, label: &str) -> Button {
    Button { act, label: label.to_owned(), main: false }
}

fn is_taking(action: &ludii_core::play::Action) -> bool {
    matches!(action.effect, Effect::Remove(_) | Effect::RemoveLater { .. })
}

fn shuffle(items: &mut [usize], dice: &mut Dice) {
    for last in (1..items.len()).rev() {
        let at = dice.below(last as u32 + 1) as usize;
        items.swap(at, last);
    }
}
