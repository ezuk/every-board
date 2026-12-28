//! Replays a recorded game and compares every step with it.

use std::sync::Arc;

use ludii_core::budget::{Budget, CancelFlag};
use ludii_core::chance::Chance;
use ludii_core::game::{Flags, Match, MatchTrial};
use ludii_core::play::{Action, Effect, Ending, Move, notation};
use ludii_core::rules::Mode;
use ludii_core::site::{OFF, SiteType};

use crate::chance::JavaChance;
use crate::recording::Recording;

/// Far more work than any single move needs.
const WORK: u64 = 1 << 32;

/// Plays the recorded moves. They have to be legal, with the same number of legal moves at every
/// turn, the same changes and the same result.
pub(crate) fn replay(game: &Match, recording: &Recording) -> Result<(), String> {
    compare_end(&follow(game, recording, usize::MAX)?.0, recording)
}

/// Plays the first turns of a recording, comparing each of them. Returns the game with its chance.
pub(crate) fn follow(
    game: &Match,
    recording: &Recording,
    most: usize,
) -> Result<(MatchTrial, JavaChance), String> {
    let budget = || Budget::new(WORK, CancelFlag::new());
    let mut chance = JavaChance::restore(recording.chance);
    let mut trial = game.start(&mut chance, &budget()).map_err(|e| e.to_string())?;
    // Java counts no setup moves for a match, and lists them backwards.
    let counted = recording.setup.filter(|_| !game.has_rounds());
    let setup = counted.unwrap_or(trial.play().moves.len());
    let (setup, turns) = recording.moves.split_at(setup.min(recording.moves.len()));
    if game.has_rounds() {
        compare_setup(game, &trial, &setup.iter().rev().cloned().collect::<Vec<_>>())?;
    } else {
        compare_setup(game, &trial, setup)?;
    }
    // A simulation is over when it has no moves left, which Java counts as well.
    let last = usize::from(trial.standing().players() == 0);
    if counted.is_none() && !recording.by_hand && turns.len() + last != recording.legal.len() {
        let (ours, java) = (turns.len() + last, recording.legal.len());
        return Err(format!("setup: {ours} turns would be left, but Java has {java}"));
    }
    for (turn, java) in turns.iter().enumerate().take(most) {
        let at = |problem: String| format!("move {}: {problem}", turn + 1);
        let java = &as_written_today(java, game, &trial);
        if trial.is_over() {
            return Err(at("the game is over, but Java plays on".into()));
        }
        let (ours, theirs) = (trial.legal().len(), recording.legal.get(turn));
        if !recording.by_hand && Some(&ours) != theirs {
            return Err(at(format!("{ours} legal moves, but Java has {theirs:?}")));
        }
        let budget = budget();
        let choices = choose(game, &trial, java, &chance, &budget).map_err(at)?;
        let done = match choices[..] {
            [choice] => game.apply(&mut trial, choice, &mut chance, &budget),
            _ => game.apply_together(&mut trial, &choices, &mut chance, &budget),
        };
        let done = done.map_err(|e| at(e.to_string()))?;
        if !same_move(&done, java) {
            return Err(at(format!("it did {} instead", notation::write_move(&done))));
        }
    }
    Ok((trial, chance))
}

/// The numbers of the legal moves that a recorded move stands for: one, or one for each player.
pub(crate) fn choose(
    game: &Match,
    trial: &MatchTrial,
    java: &Move,
    chance: &dyn Chance,
    budget: &Budget,
) -> Result<Vec<usize>, String> {
    let choices = if game.game(trial).mode == Mode::Simultaneous {
        combination(game, trial, java, chance, budget)?
    } else {
        matching(game, trial, java, chance, budget)?.map(|at| vec![at])
    };
    choices.ok_or_else(|| {
        let ours: Vec<_> = trial.legal().iter().take(4).map(notation::write_move).collect();
        let java = notation::write_move(java);
        format!("Java's move is not legal: {java} Ours start with {}", ours.join(" "))
    })
}

/// A recorded move of a player as Java writes it today. Ludii's window writes no mover for what a
/// person fills into a puzzle, which is for one player.
pub(crate) fn as_written_today(java: &Move, game: &Match, trial: &MatchTrial) -> Move {
    let mut java = with_changes_of_today(java, game, trial);
    let fills_in = |action: &Action| matches!(action.effect, Effect::Solve { .. });
    if java.mover == 0 && java.actions.iter().any(fills_in) {
        java.mover = 1;
    }
    java
}

/// A recorded move with its changes as Java writes them today. Older versions gave the level of an
/// added piece even in games without stacks, and left out the kind of site of a piece that is removed
/// later. Java pays no attention to either when it compares moves.
fn with_changes_of_today(java: &Move, game: &Match, trial: &MatchTrial) -> Move {
    fn update(m: &mut Move, stacks: bool, default: SiteType) {
        for action in &mut m.actions {
            match &mut action.effect {
                Effect::Add { at, .. } if !stacks => at.level = OFF,
                Effect::RemoveLater { kind, .. } => *kind = kind.or(Some(default)),
                Effect::Moves(inner) => update(Arc::make_mut(inner), stacks, default),
                _ => {}
            }
        }
    }
    let mut java = java.clone();
    let stacks = trial.play().state.layout().is_stacking();
    update(&mut java, stacks, game.game(trial).default_site);
    java
}

fn compare_setup(game: &Match, trial: &MatchTrial, java: &[Move]) -> Result<(), String> {
    let java: Vec<_> = java.iter().map(|m| with_changes_of_today(m, game, trial)).collect();
    let ours = &trial.play().moves;
    if ours.len() != java.len() {
        return Err(format!("setup: {} moves, but Java has {}", ours.len(), java.len()));
    }
    match ours.iter().zip(&java).position(|(ours, java)| !same_move(ours, java)) {
        Some(at) => {
            let ours = ours.iter().nth(at).map_or(String::new(), |m| notation::write_move(m));
            let java = notation::write_move(&java[at]);
            Err(format!("setup: move {} is {ours}, but Java has {java}", at + 1))
        }
        None => Ok(()),
    }
}

/// The first legal move that is the recorded one.
fn matching(
    game: &Match,
    trial: &MatchTrial,
    java: &Move,
    chance: &dyn Chance,
    budget: &Budget,
) -> Result<Option<usize>, String> {
    for (at, m) in trial.legal().iter().enumerate() {
        // Captures at the end of a sequence come before everything else that the move does.
        if !game.game(trial).flags.has(Flags::SEQUENCE_CAPTURE) && !begins(java, m) {
            continue;
        }
        let done = game.preview(trial, m, chance, budget).map_err(|e| e.to_string())?;
        if same_move(&done, java) {
            return Ok(Some(at));
        }
    }
    Ok(None)
}

/// Whether the recorded changes start with those of a move, as far as they are known beforehand.
fn begins(java: &Move, m: &Move) -> bool {
    let known = m.actions.iter().take_while(|action| !action.is_nested());
    let mut java = java.actions.iter();
    known.into_iter().all(|action| java.next().is_some_and(|java| may_become(action, java)))
}

/// Whether making a change can give the recorded one. The level that an added piece lands on is
/// only known then.
fn may_become(ours: &Action, java: &Action) -> bool {
    let mut ours = ours.clone();
    if let (Effect::Add { at, .. }, Effect::Add { at: java, .. }) = (&mut ours.effect, &java.effect)
    {
        at.level = java.level;
    }
    same_change(&ours, java)
}

/// Whether two moves are made by the same player, between the same sites and with the same changes,
/// as far as a recording tells.
pub(crate) fn same_move(ours: &Move, java: &Move) -> bool {
    let who_and_where = |m: &Move| (m.mover, m.from, m.to);
    who_and_where(ours) == who_and_where(java) && same_changes(ours, java)
}

fn same_changes(ours: &Move, java: &Move) -> bool {
    let mut both = ours.actions.iter().zip(&java.actions);
    ours.actions.len() == java.actions.len() && both.all(|(ours, java)| same_change(ours, java))
}

/// Whether two changes are the same, as far as a recording tells.
fn same_change(ours: &Action, java: &Action) -> bool {
    let mut ours = ours.clone();
    // Recordings leave out the levels of pieces that move off a stack together.
    if let Effect::ShiftLevels { from, to, .. } = &mut ours.effect {
        (from.level, to.level) = (OFF, OFF);
    }
    // Java takes no notice of this mark when it compares values of a puzzle.
    if let Effect::Solve { .. } = ours.effect {
        ours.decision = java.decision;
    }
    ours == *java
}

/// A choice for every player that together make the recorded changes. The last player's choice
/// changes fastest.
fn combination(
    game: &Match,
    trial: &MatchTrial,
    java: &Move,
    chance: &dyn Chance,
    budget: &Budget,
) -> Result<Option<Vec<usize>>, String> {
    let players = trial.standing().players();
    let legal = trial.legal();
    let of = |player| (0..legal.len()).filter(move |&at| legal[at].mover == player);
    let mut all = vec![vec![]];
    for player in 1..=players {
        let longer = |one: &Vec<usize>| {
            let one = one.clone();
            of(player).map(move |at| [&one[..], &[at]].concat()).collect::<Vec<_>>()
        };
        all = all.iter().flat_map(longer).collect();
    }
    for choices in all {
        let moves = choices.iter().map(|&at| &legal[at]).collect();
        let together = Move::together(moves, players);
        let done = game.preview(trial, &together, chance, budget).map_err(|e| e.to_string())?;
        if same_move(&done, java) {
            return Ok(Some(choices));
        }
    }
    Ok(None)
}

/// How Java names what brought a game to an end.
pub(crate) fn ending_name(ending: Ending) -> &'static str {
    match ending {
        Ending::Natural => "NaturalEnd",
        Ending::MoveLimit => "MoveLimit",
        Ending::TurnLimit => "TurnLimit",
    }
}

fn compare_end(trial: &MatchTrial, recording: &Recording) -> Result<(), String> {
    let standing = trial.standing();
    let how = |ending| if recording.by_hand { "" } else { ending_name(ending) };
    let ours = standing.outcome.map(|outcome| (outcome.winner, how(outcome.ending).to_owned()));
    if ours != recording.end {
        return Err(format!("ends with {ours:?}, but Java with {:?}", recording.end));
    }
    let ranks = &standing.ranks[1..];
    if ranks != recording.ranks {
        return Err(format!("ranks {ranks:?}, but Java has {:?}", recording.ranks));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recording;
    use crate::reference::root;
    use crate::score::built;

    /// A game with a setup and one of the recordings that come with the tests.
    fn bundled() -> (Match, Recording) {
        let name = "board/war/replacement/stalemate/Clobber";
        let paths = recording::in_folder(&root().join("fixtures/recordings").join(name));
        let recording = recording::load(&paths[0]).unwrap();
        (built(name, &recording.options, &crate::pack::library().unwrap()).unwrap(), recording)
    }

    #[test]
    fn every_altered_part_of_a_recording_is_noticed() {
        let (game, recording) = bundled();
        assert_eq!(replay(&game, &recording), Ok(()));
        let turn = recording.setup.unwrap() + 4;
        type Fault = fn(&mut Recording, usize);
        let faults: [(&str, Fault); 10] = [
            ("setup", |r, _| r.moves[0].to += 1),
            ("mover", |r, turn| r.moves[turn].mover = 3 - r.moves[turn].mover),
            ("from", |r, turn| r.moves[turn].from += 1),
            ("to", |r, turn| r.moves[turn].to += 1),
            ("changes", |r, turn| r.moves[turn].actions.truncate(1)),
            ("order", |r, turn| r.moves.swap(turn, turn + 1)),
            ("number of legal moves", |r, _| r.legal[4] += 1),
            ("length", |r, _| r.legal.truncate(5)),
            ("winner", |r, _| r.end = Some((0, "NaturalEnd".into()))),
            ("ranks", |r, _| r.ranks.reverse()),
        ];
        for (part, fault) in faults {
            let mut altered = recording.clone();
            fault(&mut altered, turn);
            assert!(replay(&game, &altered).is_err(), "the {part} is altered");
        }
    }
}
