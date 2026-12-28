//! Taking turns: which moves are legal, and what happens when one is made.

use std::sync::Arc;

use super::Game;
use crate::budget::Budget;
use crate::chance::{Chance, Shared};
use crate::error::{Error, ErrorKind, Stage};
use crate::play::{Effect, Ending, Move, Notes, Outcome, Play};
use crate::rules::{Context, Mode, Moves, Phase, Repetition, Satisfy, Vars};
use crate::site::OFF;

/// A game in progress, together with the moves that are legal now.
#[derive(Clone, Debug)]
pub struct Trial {
    pub(super) play: Play,
    pub(super) legal: Arc<Vec<Move>>,
    /// What rules left behind in their variables. The next turn can see it, as in Java.
    pub(super) vars: Vars,
}

impl Trial {
    /// The game so far.
    pub fn play(&self) -> &Play {
        &self.play
    }

    /// The moves that can be made now. There are none once the game is over.
    pub fn legal(&self) -> &[Move] {
        &self.legal
    }

    /// Whether the game is over.
    pub fn is_over(&self) -> bool {
        self.play.standing.outcome.is_some()
    }
}

fn illegal() -> Error {
    let message = "That move is not one of the legal ones";
    Error::new(ErrorKind::IllegalDecision, Stage::Playing, message)
}

impl Game {
    /// Works out what can be done in a position, which becomes a trial.
    pub fn resume(
        &self,
        play: Play,
        chance: &mut dyn Chance,
        budget: &Budget,
    ) -> Result<Trial, Error> {
        self.find_moves(play, Vars::default(), chance, budget)
    }

    /// Works out the legal moves once the setup or a move is done.
    pub(super) fn find_moves(
        &self,
        mut play: Play,
        vars: Vars,
        chance: &mut dyn Chance,
        budget: &Budget,
    ) -> Result<Trial, Error> {
        let mut ctx = Context { game: self, play: &mut play, chance, budget, vars };
        let legal = self.legal(&mut ctx).into();
        let vars = ctx.vars;
        budget.check(Stage::Playing)?;
        Ok(Trial { play, legal, vars })
    }

    /// Makes one of the legal moves and returns every change it led to.
    ///
    /// The trial stays as it was if anything goes wrong.
    pub fn apply(
        &self,
        trial: &mut Trial,
        choice: usize,
        chance: &mut dyn Chance,
        budget: &Budget,
    ) -> Result<Move, Error> {
        let chosen = trial.legal.get(choice).ok_or_else(illegal)?.clone();
        self.go_on(trial, &chosen, chance, budget)
    }

    /// Makes one of the legal moves of every player at once, in a game where all move together.
    pub fn apply_together(
        &self,
        trial: &mut Trial,
        choices: &[usize],
        chance: &mut dyn Chance,
        budget: &Budget,
    ) -> Result<Move, Error> {
        let chosen: Option<Vec<&Move>> = choices.iter().map(|&at| trial.legal.get(at)).collect();
        let together =
            Move::together(chosen.ok_or_else(illegal)?, self.layout.features().players as i32);
        self.go_on(trial, &together, chance, budget)
    }

    /// Every change that a move would lead to. The game stays where it is.
    ///
    /// Rules that look ahead use up random numbers here, unlike when the move is made. So a move
    /// that draws after them can show another number than it gets.
    pub fn preview(
        &self,
        trial: &Trial,
        m: &Move,
        chance: &dyn Chance,
        budget: &Budget,
    ) -> Result<Move, Error> {
        // Numbers that copies share would run out faster if anything were done twice.
        let vars = Vars { unrehearsed: self.random, ..trial.vars.clone() };
        let mut play = trial.play.clone();
        let chance = &mut Shared::new(chance.fork());
        let ctx = &mut Context { game: self, play: &mut play, chance, budget, vars };
        let done = self.carry_out(m, ctx);
        budget.check(Stage::Playing)?;
        Ok(Arc::unwrap_or_clone(done))
    }

    fn go_on(
        &self,
        trial: &mut Trial,
        m: &Move,
        chance: &mut dyn Chance,
        budget: &Budget,
    ) -> Result<Move, Error> {
        // A budget can serve many turns, and each has room for as many moves.
        budget.letting_go(|| {
            let mut play = trial.play.clone();
            let vars = trial.vars.clone();
            let mut ctx = Context { game: self, play: &mut play, chance, budget, vars };
            let done = self.advance(m, &mut ctx);
            let vars = ctx.vars;
            *trial = self.find_moves(play, vars, chance, budget)?;
            Ok(Arc::unwrap_or_clone(done))
        })
    }

    /// The phase that a player is in.
    pub(crate) fn phase_of(&self, player: i32, play: &Play) -> &Phase {
        let phase = play.state.players.phase(player as usize);
        self.phases.get(phase).unwrap_or(&self.phases[0])
    }

    /// The constraints that decide whether a deduction puzzle is solved: those of its first phase.
    pub(crate) fn puzzle(&self) -> Option<&Satisfy> {
        self.phases.first()?.moves.satisfy()
    }

    /// The rules for the moves of a player.
    pub(crate) fn moves_of(&self, player: i32, play: &Play) -> &Moves {
        &self.phase_of(player, play).moves
    }

    /// The moves that can be made now, in Java's order.
    pub(crate) fn legal(&self, ctx: &mut Context<'_>) -> Vec<Move> {
        if ctx.play.standing.outcome.is_some() {
            return vec![];
        }
        let mover = ctx.mover();
        let mut notes = vec![];
        let mut legal = match self.mode {
            Mode::Alternating => {
                let mut moves = self.moves_of(mover, ctx.play).generate(ctx);
                moves.extend(self.swap(ctx));
                notes = self.apply_meta(&mut moves, ctx);
                moves
            }
            Mode::Simulation => {
                let moves = self.moves_of(0, ctx.play).generate(ctx);
                let step: Vec<Move> = all_at_once(moves).into_iter().collect();
                if step.is_empty() {
                    ctx.play.standing.outcome =
                        Some(Outcome { winner: 0, ending: Ending::Natural });
                }
                step
            }
            Mode::Simultaneous => {
                let mut all = vec![];
                for player in 1..=ctx.players() {
                    let mut moves = self.moves_of(player, ctx.play).generate(ctx);
                    moves.retain(|m| m.mover == player);
                    if moves.is_empty() && ctx.play.standing.is_active(player) {
                        moves.push(Move::forced_pass(player));
                    }
                    all.extend(moves);
                }
                all
            }
        };
        notes.resize_with(legal.len(), Notes::default);
        // Java fills the gap of a forbidden move with the last one.
        let mut at = 0;
        while let (Some(m), Some(noted)) = (legal.get_mut(at), notes.get_mut(at)) {
            let tried = self.tried(m, noted, ctx);
            if let Some((made, _)) = &tried {
                m.keep_level(made);
            }
            if tried.is_none_or(|(_, is_new)| is_new) {
                at += 1;
            } else {
                legal.swap_remove(at);
                notes.swap_remove(at);
            }
        }
        if self.mode == Mode::Alternating && legal.is_empty() {
            legal.push(Move::forced_pass(mover));
        }
        if ctx.play.standing.any_active() {
            ctx.play.state.players.set_stalemated(mover as usize, legal.is_empty());
        }
        legal
    }

    /// The offer to swap sides, which only the last player gets, before their first move.
    fn swap(&self, ctx: &Context<'_>) -> Option<Move> {
        if !self.can_swap(ctx.play) {
            return None;
        }
        let mover = ctx.mover();
        let second = ctx.play.moves.iter().rev().map(|m| m.mover).find(|&other| other != mover)?;
        let actions = vec![
            Effect::SwapPlayers { first: mover, second }.chosen(),
            Effect::SetNextPlayer(mover).follows(),
        ];
        Some(Move { actions, from: OFF, to: OFF, mover, ..Move::default() })
    }

    fn can_swap(&self, play: &Play) -> bool {
        self.meta.swap && play.move_number() as i32 == play.standing.players() - 1
    }

    /// Whether the rules that apply to every move allow this one.
    pub(crate) fn allows(&self, m: &Move, ctx: &mut Context<'_>) -> bool {
        self.tried(m, &mut Notes::default(), ctx).is_none_or(|(_, is_new)| is_new)
    }

    /// The move with what follows from it, and whether that leads to a new position. None if the
    /// rules for every move do not ask for it.
    fn tried(
        &self,
        m: &Move,
        notes: &mut Notes,
        ctx: &mut Context<'_>,
    ) -> Option<(Arc<Move>, bool)> {
        let repetition = self.meta.no_repeat.filter(|_| !m.is_pass())?;
        Some(ctx.try_out(m, notes, |ahead, made| {
            let play = &ahead.play;
            let key = match repetition {
                Repetition::Positional | Repetition::PositionalInTurn => play.positional_key(),
                Repetition::Situational | Repetition::SituationalInTurn => play.situational_key(),
            };
            let is_new = match repetition {
                Repetition::Positional | Repetition::Situational => {
                    !play.positions.iter().any(|&earlier| earlier == key)
                }
                Repetition::PositionalInTurn | Repetition::SituationalInTurn => {
                    !play.turn_positions.contains(&key)
                }
            };
            (made, is_new)
        }))
    }

    /// Records whether the player to move is unable to.
    pub(crate) fn look_for_stalemate(&self, ctx: &mut Context<'_>) {
        if self.mode != Mode::Alternating || !ctx.play.standing.any_active() {
            return;
        }
        let mover = ctx.mover();
        let free = self.can_swap(ctx.play) || self.moves_of(mover, ctx.play).can_move(ctx);
        ctx.play.state.players.set_stalemated(mover as usize, !free);
    }

    /// Makes a move in a turn, without looking at whether it ends the game.
    pub(crate) fn carry_out(&self, m: &Move, ctx: &mut Context<'_>) -> Arc<Move> {
        if ctx.play.state.memory.decided != OFF {
            ctx.play.state.memory.decided = OFF;
        }
        let mover = ctx.mover();
        if m.is_pass() && !ctx.play.state.players.is_stalemated(mover as usize) {
            self.look_for_stalemate(ctx);
        }
        ctx.play.state.pending.clear();
        ctx.make(m, true)
    }

    /// Makes a move, and then lets the rules end the game, change phases and pass the turn on.
    pub(crate) fn advance(&self, m: &Move, ctx: &mut Context<'_>) -> Arc<Move> {
        let mover = ctx.mover();
        let done = self.carry_out(m, ctx);
        self.judge(mover, ctx);
        ctx.play.record_position(self.history);
        if ctx.play.standing.any_active() {
            ctx.play.pass_turn(mover, &done);
        }
        ctx.play.add_up_dice(&self.dice);
        done
    }

    /// Applies the end rules, and moves players on to their next phase.
    fn judge(&self, mover: i32, ctx: &mut Context<'_>) {
        if ctx.play.standing.any_active()
            && let Some(end) = &self.phase_of(mover, ctx.play).end
        {
            end.judge(ctx, self.pass_ends);
        }
        if let Some(end) = &self.end
            && ctx.play.standing.outcome.is_none()
        {
            end.judge(ctx, self.pass_ends);
        }
        if ctx.play.standing.any_active()
            && let Some(ending) = self.limit(ctx.play)
        {
            ctx.play.standing.time_out(ending);
        }
        if ctx.play.standing.any_active() {
            for player in 1..=ctx.players() {
                let next = &self.phase_of(player, ctx.play).next;
                let found = next.iter().find_map(|next| next.eval(player, ctx));
                if let Some(phase) = found {
                    ctx.play.state.players.set_phase(player as usize, phase);
                }
            }
        } else {
            ctx.play.state.turn.prev = mover as usize;
        }
        ctx.play.state.turn.counter += 1;
    }

    /// The limit that the game has reached, if any.
    fn limit(&self, play: &Play) -> Option<Ending> {
        let turns = self.turn_limit.saturating_mul(play.standing.players());
        if i64::from(play.state.turn.number) >= i64::from(turns) {
            Some(Ending::TurnLimit)
        } else if play.move_number() as i64 >= i64::from(self.move_limit) {
            Some(Ending::MoveLimit)
        } else {
            None
        }
    }
}

/// All moves as one. Java copies the first of them without the rules for what follows it.
fn all_at_once(moves: Vec<Move>) -> Option<Move> {
    let join = |mut all: Move, next: Move| {
        all.actions.extend(next.actions);
        all
    };
    let Move { actions, from, to, between, mover, .. } = moves.into_iter().reduce(join)?;
    Some(Move { actions, from, to, between, mover, ..Move::default() })
}
