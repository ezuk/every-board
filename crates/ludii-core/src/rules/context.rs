//! What rules see while they are evaluated.

use std::sync::Arc;

use crate::board::Topology;
use crate::budget::Budget;
use crate::chance::{Chance, Later};
use crate::game::Game;
use crate::play::{Action, Effect, Made, Move, Notes, Place, Play};
use crate::region::Region;
use crate::rules::moves::Rests;
use crate::rules::steps::KnownSteps;
use crate::site::{OFF, SiteType};
use crate::state::Owned;

/// Everything a rule can read and change.
pub struct Context<'a> {
    /// The game itself, which never changes.
    pub game: &'a Game,
    /// The game in progress.
    pub play: &'a mut Play,
    /// Where random numbers come from.
    pub chance: &'a mut dyn Chance,
    /// How much work is still allowed. Rules end early once it has run out.
    pub budget: &'a Budget,
    /// What enclosing rules are looking at.
    pub vars: Vars,
}

/// The variables that rules set for the rules inside them. They are [`OFF`] when not set.
#[derive(Clone, Debug, PartialEq)]
#[expect(missing_docs, reason = "the names are those of the language")]
pub struct Vars {
    pub from: i32,
    pub to: i32,
    pub between: i32,
    pub level: i32,
    pub site: i32,
    pub value: i32,
    pub player: i32,
    pub track: i32,
    pub edge: i32,
    pub hint: i32,
    pub pips: i32,
    pub region: Option<Arc<Region>>,
    pub team: Option<Arc<[i32]>>,
    /// Whether the consequences of the last move are being worked out a second time.
    pub replaying: bool,
    /// Whether a rule is already checking if the next player can move.
    pub looking_for_moves: bool,
    /// Whether a rule is already checking if a piece is under threat.
    pub testing_threats: bool,
    /// Whether nothing is done the long way first, to compare it with a shorter one.
    pub(crate) unrehearsed: bool,
    /// How long turns can still go on after the moves of the last rule that asked.
    pub(crate) rests: Option<Arc<Rests>>,
    /// How many named regions are being worked out, one for the sake of the other.
    pub inside_regions: u32,
    /// How many rules are looking for winning moves, one inside the other.
    pub inside_wins: u32,
    /// The variables of a puzzle that count as 0 while they are open.
    pub(crate) zeros: Option<Arc<Region>>,
    /// Steps of walks over the position as it is, while someone is keeping them.
    pub(crate) steps: Option<KnownSteps>,
    /// Where all pieces were after the first move that was tried and taken back since a rule began
    /// to go through the pieces of a player.
    pub outdated: Option<Owned>,
}

impl Default for Vars {
    fn default() -> Self {
        Self {
            from: OFF,
            to: OFF,
            between: OFF,
            level: OFF,
            site: OFF,
            value: OFF,
            player: OFF,
            track: OFF,
            edge: OFF,
            hint: OFF,
            pips: OFF,
            region: None,
            team: None,
            replaying: false,
            looking_for_moves: false,
            testing_threats: false,
            unrehearsed: false,
            rests: None,
            inside_regions: 0,
            inside_wins: 0,
            zeros: None,
            steps: None,
            outdated: None,
        }
    }
}

impl Vars {
    /// The variables that rules can see, without what is kept to save work.
    pub(crate) fn without_what_is_known(&self) -> Self {
        Self { steps: None, rests: None, ..self.clone() }
    }
}

impl<'a> Context<'a> {
    /// The sites of the board, and what lies between them.
    pub fn board(&self) -> &'a Topology {
        &self.game.equipment.board.topology
    }

    /// How many players the game has.
    pub fn players(&self) -> i32 {
        self.play.standing.players()
    }

    /// What kind of site a number means when nothing else says so.
    pub fn kind_of(&self, site: i32) -> SiteType {
        self.play.state.layout().kind_at(self.game.default_site, site)
    }

    /// The player whose turn it is.
    pub fn mover(&self) -> i32 {
        self.play.state.turn.mover as i32
    }

    /// Whether rules can leave out what does not matter for their answer. Where chance plays a part,
    /// the random numbers that they would draw matter too, except while looking for a threat.
    pub(crate) fn can_skip(&self) -> bool {
        self.vars.testing_threats || !self.game.random
    }

    /// Evaluates something as if it were another player's turn.
    pub fn as_player<T>(
        &mut self,
        player: i32,
        previous: i32,
        next: i32,
        look: impl FnOnce(&mut Self) -> T,
    ) -> T {
        let turn = &mut self.play.state.turn;
        let before = (turn.mover, turn.next, turn.prev);
        let number = |player: i32| usize::try_from(player).unwrap_or(0);
        turn.mover = number(player);
        turn.next = number(next);
        turn.prev = number(previous);
        let seen = self.changed_for_a_while(look);
        let turn = &mut self.play.state.turn;
        (turn.mover, turn.next, turn.prev) = before;
        seen
    }

    /// The sites of a hand of dice.
    pub fn dice_sites(&self, hand: usize) -> Option<std::ops::Range<i32>> {
        let container = *self.game.dice.containers.get(hand)?;
        let shape = self.play.state.layout().features().containers.get(container)?;
        let first = shape.first_site as i32;
        Some(first..first + shape.sites as i32)
    }

    /// The changes that show the same face on every die that has it.
    pub fn dice_showing(&self, face: i32) -> Vec<Effect> {
        let hands = self.game.dice.sides.iter().enumerate();
        let hands = hands.filter(|&(_, &sides)| face < sides);
        let sites = hands.filter_map(|(hand, _)| self.dice_sites(hand)).flatten();
        sites.map(|site| Effect::RollDie { site, state: face }).collect()
    }

    /// Whether there is a site with this number. Cells can also be in hands.
    pub(crate) fn has_site(&self, kind: SiteType, site: i32) -> bool {
        let state = &self.play.state;
        let beyond = match kind {
            SiteType::Cell => {
                let last = state.layout().features().containers.last();
                last.map_or(0, |container| container.first_site + container.sites)
            }
            kind => state.board_sites(kind),
        };
        usize::try_from(site).is_ok_and(|site| site < beyond)
    }

    /// The value of a puzzle variable, if it has only one left or counts as 0.
    pub(crate) fn settled(&self, kind: SiteType, site: i32) -> Option<i32> {
        let board = self.play.state.container(0)?;
        if board.is_resolved(kind, site) {
            return Some(board.what(kind, site));
        }
        let zeros = self.vars.zeros.as_ref().filter(|_| kind == self.game.default_site);
        zeros.is_some_and(|zeros| zeros.contains(site)).then_some(0)
    }

    /// Works on the position as it is, keeping each step that a walk takes for the next walk.
    pub(crate) fn steadily<T>(&mut self, work: impl FnOnce(&mut Self) -> T) -> T {
        let before = self.vars.steps.replace(KnownSteps::new());
        let done = work(self);
        self.vars.steps = before;
        done
    }

    /// Works on a position that has been changed, so that nothing kept about the one before applies.
    pub(crate) fn changed_for_a_while<T>(&mut self, work: impl FnOnce(&mut Self) -> T) -> T {
        let before = (self.vars.steps.take(), self.vars.rests.take());
        let done = work(self);
        (self.vars.steps, self.vars.rests) = before;
        done
    }

    /// Forgets what was kept about the position, which may be another one now.
    pub(crate) fn forget_what_is_known(&mut self) {
        self.vars.rests = None;
        self.vars.steps = self.vars.steps.is_some().then(KnownSteps::new);
    }

    /// Looks ahead. Afterwards the game, its random numbers and the variables are as they were.
    pub fn ahead<T>(&mut self, look: impl FnOnce(&mut Context<'_>) -> T) -> T {
        self.changed_for_a_while(|ctx| {
            let copy = cfg!(debug_assertions).then(|| ctx.play.clone());
            let before = ctx.play.begin();
            let mut ahead = Context {
                play: &mut *ctx.play,
                game: ctx.game,
                chance: &mut Later::new(&*ctx.chance),
                budget: ctx.budget,
                vars: ctx.vars.clone(),
            };
            let seen = ctx.budget.passing(|| look(&mut ahead));
            ctx.play.back(before);
            debug_assert!(copy.is_none_or(|copy| copy == *ctx.play), "something was left behind");
            seen
        })
    }

    /// Makes a move, looks at what it leads to and takes it back, as Java does it on the game itself.
    /// `look` also gets the move with every change it led to. All tries of a move share the notes.
    ///
    /// The variables stay as they are then, and so does whatever Java forgets to restore.
    pub(crate) fn try_out<T>(
        &mut self,
        m: &Move,
        notes: &mut Notes,
        look: impl FnOnce(&mut Context<'_>, Arc<Move>) -> T,
    ) -> T {
        // The position may be another one afterwards.
        let steady = self.vars.steps.take().is_some();
        let mut before = self.play.begin();
        let mut trying = Context {
            play: &mut *self.play,
            game: self.game,
            chance: &mut Later::new(&*self.chance),
            budget: self.budget,
            vars: std::mem::take(&mut self.vars),
        };
        notes.start();
        let found = self.budget.passing(|| {
            let made = trying.make_noting(m, true, Some(&mut *notes));
            look(&mut trying, made)
        });
        self.vars = trying.vars;
        self.vars.rests = None;
        self.vars.steps = steady.then(KnownSteps::new);
        self.vars.outdated.get_or_insert_with(|| self.play.state.owned.clone());
        self.play.keep_traces(&mut before, notes);
        self.play.back(before);
        found
    }

    /// Makes a move, with everything that follows from it, and returns all the changes.
    ///
    /// With `record`, it becomes the last move of the game. Rules that follow from it can already
    /// see it there.
    pub fn make(&mut self, m: &Move, record: bool) -> Arc<Move> {
        self.make_noting(m, record, None)
    }

    /// Makes one change, and notes how to take it back if somebody asks for that.
    fn change(&mut self, effect: &Effect, notes: Option<&mut Notes>) {
        if let Some(notes) = notes {
            notes.note(&self.play.state, effect);
        }
        self.play.change(effect, &self.game.dice);
    }

    /// Makes a move, and notes how to take each change back if somebody asks for that.
    fn make_noting(&mut self, m: &Move, record: bool, notes: Option<&mut Notes>) -> Arc<Move> {
        if !self.budget.spend(1) {
            return m.without_changes().into();
        }
        // Without consequences, nothing can look for the move before its changes are all known.
        let shown = record && !m.then.is_empty();
        let mut made = Made::new(m.actions.len(), notes);
        self.make_part(m, shown, &mut made);
        let mut done = Move { actions: made.actions, ..m.without_changes() };
        if !record {
            return done.into();
        }
        self.finish_sequence(&mut done, made.notes);
        let done = Arc::new(done);
        if shown {
            self.play.moves.replace_last(done.clone());
        } else {
            self.play.moves.push(done.clone());
        }
        done
    }

    /// Makes a move that can be part of another one. If it is `shown`, the rules that follow from it
    /// see it as the last move.
    fn make_part(&mut self, m: &Move, shown: bool, made: &mut Made<'_>) {
        let mut own = vec![];
        for action in &m.actions {
            if let Effect::Moves(inner) = &action.effect {
                if self.budget.spend(1) {
                    self.make_part(inner, false, made);
                }
                own.extend(shown.then(|| action.clone()));
                continue;
            }
            let mut changed = action.clone();
            self.play.state.settle(&mut changed.effect);
            self.change(&changed.effect, made.notes.as_deref_mut());
            own.extend(shown.then(|| changed.clone()));
            made.push(action, changed);
        }
        if shown {
            self.play.moves.push(Arc::new(Move { actions: own, ..m.clone() }));
        }
        let lasting = made.notes.as_ref().is_some_and(|notes| notes.lasting);
        for then in &m.then {
            self.budget.passing(|| {
                let moves = then.moves.generate(self);
                if let Some(notes) = &mut made.notes {
                    notes.lasting = lasting && then.moves.are_made();
                }
                made.apart(|made| self.follow(&moves, made));
            });
        }
        if let Some(notes) = &mut made.notes {
            notes.lasting = lasting;
        }
    }

    /// Makes the moves that follow from another one.
    fn follow(&mut self, moves: &[Move], made: &mut Made<'_>) {
        let mut twin = None;
        for m in moves {
            let start = made.actions.len();
            if self.budget.spend(1) {
                self.make_part(m, false, made);
            }
            if m.copies == 1 {
                continue;
            }
            // In Java these two are one move, so what its actions note the second time replaces
            // what they noted the first time.
            match twin.take() {
                None => twin = Some(start),
                Some(first) => {
                    let (before, again) = made.actions.split_at_mut(start);
                    let noted = before[first..].iter_mut().zip(again).take(m.actions.len());
                    noted.for_each(|(old, new)| old.clone_from(new));
                }
            }
        }
    }

    /// Clears the sites that were captured during the turn, once the turn is over.
    fn finish_sequence(&mut self, done: &mut Move, notes: Option<&mut Notes>) {
        let features = self.play.state.layout().features();
        let goes_on = |m: &Move| {
            m.actions.iter().any(|action| matches!(action.effect, Effect::SetNextPlayer(_)))
        };
        if !features.flags.sequence_capture || goes_on(done) {
            return;
        }
        let kind = self.game.default_site;
        let mut removals = notes.is_some().then(Notes::default);
        let mut sites = self.play.state.memory.to_remove().to_vec();
        if self.play.state.layout().is_stacking() {
            sites.sort_unstable();
            for same in sites.chunk_by(|a, b| a == b) {
                let height = self.play.state.stack_size(kind, same[0]);
                for level in (0..same.len().min(height)).rev() {
                    let at = Place::at_level(kind, same[0], level as i32);
                    self.change(&Effect::Remove(at), removals.as_mut());
                    done.actions.insert(0, Effect::Remove(at).follows());
                }
            }
        } else {
            for site in sites {
                let removal = Effect::Remove(Place::new(kind, site)).follows();
                // Java does not compare the levels of two removals.
                let same = |other: &Action| match other.effect {
                    Effect::Remove(at) => !other.decision && (at.kind, at.site) == (kind, site),
                    _ => false,
                };
                if !done.actions.iter().any(same) {
                    self.change(&removal.effect, removals.as_mut());
                    done.actions.insert(0, removal);
                }
            }
        }
        self.play.state.memory.clear_to_remove();
        // Java puts these before the rest of the move, so they are the last to be taken back.
        if let (Some(notes), Some(removals)) = (notes, removals) {
            notes.put_last(removals);
        }
    }
}
