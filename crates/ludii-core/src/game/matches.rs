//! Several games in a row that count together. A game on its own is a match of one round.

use std::cell::RefCell;
use std::sync::Arc;

use super::{Game, Trial};
use crate::budget::Budget;
use crate::chance::Chance;
use crate::equipment::player_count;
use crate::error::{Error, ErrorKind, Location, Stage};
use crate::language::{Arg, Call};
use crate::play::{Effect, Log, Move, Play, Standing, Tally};
use crate::rules::{Builder, Context, End, Int, Probes, Vars};
use crate::site::OFF;
use crate::text::Span;

/// One or more games, and how they decide who wins in the end.
#[derive(Clone, Debug)]
pub struct Match {
    players: usize,
    rounds: Vec<Round>,
    /// The end rules of a match with several rounds.
    end: Option<End>,
}

/// One of the games of a match.
#[derive(Clone, Debug)]
struct Round {
    game: Arc<Game>,
    /// Which round comes next. Without it they take turns.
    next: Option<Int>,
    /// What winning is worth.
    worth: Option<Int>,
}

/// The game that a round is played with, by name, and the option chosen for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoundName {
    /// The name of the game.
    pub game: String,
    /// The one option that is chosen, such as `Players/6`.
    pub option: Option<String>,
}

/// A match in progress.
#[derive(Clone, Debug)]
pub struct MatchTrial {
    round: usize,
    trial: Trial,
    earlier: Vec<Trial>,
    standing: Standing,
}

impl From<Game> for Match {
    fn from(game: Game) -> Self {
        let players = game.layout.features().players;
        let round = Round { game: game.into(), next: None, worth: None };
        Self { players, rounds: vec![round], end: None }
    }
}

fn rounds(call: &Call) -> impl Iterator<Item = &Call> {
    let games = call.arg("games").call();
    let one = games.and_then(|games| games.arg("game").call());
    one.into_iter().chain(games.into_iter().flat_map(|games| games.arg("games").calls()))
}

impl Match {
    /// The games that a [`Call`] needs besides itself. There are none unless it is a match.
    pub fn round_names(call: &Call) -> Vec<RoundName> {
        let text = |arg: &Arg| match arg {
            Arg::Text(text) => Some(text.to_string()),
            _ => None,
        };
        let name = |round: &Call| RoundName {
            game: text(round.arg("name")).unwrap_or_default(),
            option: text(round.arg("option")),
        };
        rounds(call).map(name).collect()
    }

    /// Builds the match that a [`Call`] to `match.Match` describes, from the games that
    /// [`Match::round_names`] asked for.
    pub fn compile(
        call: &Call,
        games: Vec<Game>,
        locate: &dyn Fn(Span) -> Option<Location>,
    ) -> Result<Self, Error> {
        let nothing = || Error::new(ErrorKind::Invalid, Stage::Building, "The match has no games");
        let equipment = games.first().ok_or_else(nothing)?.equipment.clone();
        let players = player_count(call)?;
        let proposals = RefCell::default();
        let probes = Probes::default();
        let b = Builder {
            locate,
            players,
            default_site: equipment.default_site(),
            prepared: true,
            listed: false,
            traces: true,
            equipment: &equipment,
            proposals: &proposals,
            probes: &probes,
        };
        let rounds = rounds(call).zip(games).map(|(round, game)| {
            let args = b.args(round);
            args.pass_over(&["name", "option"]);
            Ok(Round { game: game.into(), next: args.get("next")?, worth: args.get("result")? })
        });
        let rounds = rounds.collect::<Result<_, Error>>()?;
        let args = b.args(call);
        args.pass_over(&["name"]);
        let end = args.get("end")?;
        if let Some((call, name)) = call.unread().first() {
            return Err(b.unread(call, name));
        }
        Ok(Self { players: players as usize, rounds, end: Some(end) })
    }

    /// The game of the current round.
    pub fn game(&self, trial: &MatchTrial) -> &Game {
        &self.rounds[trial.round].game
    }

    /// All of its games, in the order they are written.
    pub fn games(&self) -> impl ExactSizeIterator<Item = &Game> {
        self.rounds.iter().map(|round| &*round.game)
    }

    /// Whether there are several rounds.
    pub fn has_rounds(&self) -> bool {
        self.end.is_some()
    }

    /// Sets up the first round.
    pub fn start(&self, chance: &mut dyn Chance, budget: &Budget) -> Result<MatchTrial, Error> {
        let game = &self.rounds[0].game;
        let standing = Standing::new(self.players);
        let tally = Tally { rounds: 0, scores: standing.scores.to_vec() };
        let trial = game.start_in(self.has_rounds().then_some(tally), chance, budget)?;
        let mut trial = MatchTrial { round: 0, trial, earlier: vec![], standing };
        self.offer_next(&mut trial);
        Ok(trial)
    }

    /// Makes one of the legal moves and returns every change it led to.
    ///
    /// The trial stays as it was if anything goes wrong.
    pub fn apply(
        &self,
        trial: &mut MatchTrial,
        choice: usize,
        chance: &mut dyn Chance,
        budget: &Budget,
    ) -> Result<Move, Error> {
        if let Some(m) = trial.legal().get(choice).filter(|m| goes_on(m)).cloned() {
            self.advance(trial, &m, chance, budget)?;
            return Ok(m);
        }
        let done = self.game(trial).apply(&mut trial.trial, choice, chance, budget)?;
        self.offer_next(trial);
        Ok(done)
    }

    /// Makes one of the legal moves of every player at once, in a game where all move together.
    /// Going on to the next round is a single choice there too.
    pub fn apply_together(
        &self,
        trial: &mut MatchTrial,
        choices: &[usize],
        chance: &mut dyn Chance,
        budget: &Budget,
    ) -> Result<Move, Error> {
        if let [choice] = *choices
            && trial.legal().get(choice).is_some_and(goes_on)
        {
            return self.apply(trial, choice, chance, budget);
        }
        let done = self.game(trial).apply_together(&mut trial.trial, choices, chance, budget)?;
        self.offer_next(trial);
        Ok(done)
    }

    /// Puts what someone who does not see everything imagines in place of the current round, and
    /// works out which moves can be made then. A round that is over stays as it is.
    pub fn imagine(
        &self,
        trial: &mut MatchTrial,
        play: Play,
        chance: &mut dyn Chance,
        budget: &Budget,
    ) -> Result<(), Error> {
        if !trial.trial.is_over() {
            trial.trial = self.game(trial).resume(play, chance, budget)?;
        }
        Ok(())
    }

    /// Every change that a legal move would lead to. The match stays where it is.
    pub fn preview(
        &self,
        trial: &MatchTrial,
        m: &Move,
        chance: &dyn Chance,
        budget: &Budget,
    ) -> Result<Move, Error> {
        if goes_on(m) {
            return Ok(m.clone());
        }
        self.game(trial).preview(&trial.trial, m, chance, budget)
    }

    /// Once a round is over, going on to the next one is the only move left.
    fn offer_next(&self, trial: &mut MatchTrial) {
        if self.has_rounds() && trial.trial.is_over() {
            let mover = trial.play().state.turn.mover as i32;
            let actions = vec![Effect::NextInstance.chosen()];
            let m = Move { actions, from: OFF, to: OFF, mover, ..Move::default() };
            trial.trial.legal = vec![m].into();
        }
    }

    /// Counts what the round was worth, and starts the next one unless that decides the match.
    fn advance(
        &self,
        trial: &mut MatchTrial,
        m: &Move,
        chance: &mut dyn Chance,
        budget: &Budget,
    ) -> Result<(), Error> {
        let round = &self.rounds[trial.round];
        let mut done = trial.trial.clone();
        done.play.moves.push(Arc::new(m.clone()));
        done.legal = Arc::default();
        let mut play = done.play.clone();
        let vars = Vars::default();
        let mut ctx = Context { game: &round.game, play: &mut play, chance, budget, vars };
        let tally = round.count(self.players, &mut ctx);
        // From here on, rules about the players and the moves are about the match.
        (ctx.play.moves, ctx.play.setup_moves) = (all_moves(&trial.earlier, &done), 0);
        ctx.play.standing = trial.standing.clone();
        ctx.play.standing.scores = tally.scores.as_slice().into();
        if let Some(end) = &self.end {
            end.judge_match(&mut ctx);
        }
        let over = ctx.play.standing.outcome.is_some();
        let next = match &round.next {
            Some(next) if !over => usize::try_from(next.eval(&mut ctx)).unwrap_or(usize::MAX),
            _ => (trial.round + 1) % self.rounds.len(),
        };
        budget.check(Stage::Playing)?;
        let standing = play.standing;
        if over {
            // Losing the match can change whose turn is next.
            done.play.state = play.state;
            (trial.standing, trial.trial) = (standing, done);
            return Ok(());
        }
        let missing = || {
            let message = format!("The match has no round {next}");
            Error::new(ErrorKind::Invalid, Stage::Playing, message)
        };
        let game = &self.rounds.get(next).ok_or_else(missing)?.game;
        let started = game.start_in(Some(tally), chance, budget)?;
        trial.earlier.push(done);
        (trial.round, trial.trial, trial.standing) = (next, started, standing);
        self.offer_next(trial);
        Ok(())
    }
}

/// Every move of a match. As in Java, only the setup of the first round is among them.
fn all_moves(earlier: &[Trial], last: &Trial) -> Log<Arc<Move>> {
    let mut all = Log::default();
    for (round, trial) in earlier.iter().chain([last]).enumerate() {
        let setup = if round == 0 { 0 } else { trial.play.setup_moves };
        trial.play.moves.iter().skip(setup).for_each(|m| all.push(m.clone()));
    }
    all
}

/// Whether a move leads to the next round.
fn goes_on(m: &Move) -> bool {
    matches!(m.actions[..], [ref action] if action.effect == Effect::NextInstance)
}

impl Round {
    /// The scores of a match once this round is over. What the round is worth to a player can
    /// depend on what those before got for it.
    fn count(&self, players: usize, ctx: &mut Context<'_>) -> Tally {
        for player in 1..=players {
            let won = ctx.play.standing.winners.contains(&(player as i32));
            let rank = ctx.play.standing.ranks.get(player).copied().unwrap_or(0.0);
            let points = match &self.worth {
                Some(worth) if won => worth.eval(ctx),
                _ if players > 2 => i32::from(won),
                // Two players who share a place get a point each.
                _ if players == 2 => 2 - rank as i32,
                _ => i32::from(rank == 1.0),
            };
            let tally = Arc::make_mut(ctx.play.tally.get_or_insert_default());
            if let Some(score) = tally.scores.get_mut(player) {
                *score = score.wrapping_add(points);
            }
        }
        let tally = Arc::make_mut(ctx.play.tally.get_or_insert_default());
        tally.rounds += 1;
        // Rules about the match read this from now on.
        tally.clone()
    }
}

impl MatchTrial {
    /// The current round so far.
    pub fn play(&self) -> &Play {
        &self.trial.play
    }

    /// Which of the [`games`](Match::games) is being played now.
    pub fn round(&self) -> usize {
        self.round
    }

    /// The rounds before this one, in order.
    pub fn earlier(&self) -> &[Trial] {
        &self.earlier
    }

    /// The moves that can be made now. There are none once the match is over.
    pub fn legal(&self) -> &[Move] {
        &self.trial.legal
    }

    /// Who plays for a player now, by the player that they were at first. It changes when players
    /// swap sides.
    pub fn seat_of(&self, player: i32) -> i32 {
        let players = &self.play().state.players;
        let seat = usize::try_from(player).ok().and_then(|player| players.agent(player));
        seat.and_then(|seat| i32::try_from(seat).ok()).unwrap_or(player)
    }

    /// The player that a seat plays for now, which is the inverse of [`seat_of`](Self::seat_of).
    pub fn player_at(&self, seat: i32) -> i32 {
        let players = &self.play().state.players;
        let player = usize::try_from(seat).ok().map(|seat| players.current_order(seat));
        player.and_then(|player| i32::try_from(player).ok()).unwrap_or(seat)
    }

    /// Whether the whole match is over.
    pub fn is_over(&self) -> bool {
        self.trial.is_over() && self.trial.legal.is_empty()
    }

    /// Results so far, of the match if there are several rounds.
    pub fn standing(&self) -> &Standing {
        if self.play().tally.is_some() { &self.standing } else { &self.play().standing }
    }
}
