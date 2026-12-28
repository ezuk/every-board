//! Plays recorded games the way a person does: by touching the board and choosing from lists.

use std::sync::Arc;

use ludii_app::Session;
use ludii_app::chance::Dice;
use ludii_app::load::{self, Loaded, Origin};
use ludii_app::picker::{Choices, Picked, Picker};
use ludii_app::scene::shape::Pos;
use ludii_app::scene::{Painter, Scene, Spot};
use ludii_app::session::View;
use ludii_core::budget::{Budget, CancelFlag};
use ludii_core::chance::Chance;
use ludii_core::play::{Move, Place};
use ludii_core::text::{Library, Selection};
use serde::{Deserialize, Serialize};

use crate::chance::JavaChance;
use crate::recording::Recording;
use crate::{pack, replay};

/// Far more work than any single move needs.
const WORK: u64 = 1 << 32;

fn budget() -> Budget {
    Budget::new(WORK, CancelFlag::new())
}

/// A session of the game of a recording, with the same dice, before the first turn.
pub(crate) fn session(
    game: &str,
    recording: &Recording,
    library: &Library,
) -> Result<Session<JavaChance>, String> {
    let selection = Selection { options: recording.options.clone(), ruleset: None };
    let text = pack::load(game, |_| Ok(selection.clone()), library)?;
    start(game, text, selection, recording.chance, library)
}

/// A session that shows how a game, or the first game of a match, starts.
pub(crate) fn opening(game: &str, library: &Library) -> Result<Session<JavaChance>, String> {
    let text = pack::load_first(game, |_| Ok(Selection::default()), library)?;
    start(game, text, Selection::default(), [0; 8], library)
}

/// Builds a game and sits down to it, with dice that continue from `chance`.
fn start(
    game: &str,
    text: pack::Loaded,
    selection: Selection,
    chance: [u8; 8],
    library: &Library,
) -> Result<Session<JavaChance>, String> {
    let (rules, looks) = pack::build_with_looks(&text, library).map_err(|e| e.to_string())?;
    let loaded = Loaded {
        origin: Origin::Pack(game.into()),
        name: game.into(),
        about: load::about(&text.reading.text, &budget()),
        game: rules,
        looks,
        menu: text.menu,
        selection,
        map: Dice::new([0; 32]),
    };
    let dice = JavaChance::restore(chance);
    Session::new(Arc::new(loaded), vec![], dice, &budget()).map_err(|e| e.to_string())
}

/// One thing a player does, as it is written into a test pack.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub(crate) enum Step {
    /// Touches a panel at a position.
    Touch(usize, f32, f32),
    /// Chooses a move by name, by its number.
    Choose(usize),
}

/// The recorded moves after the setup.
pub(crate) fn turns<'a, C: Chance + Clone>(
    session: &Session<C>,
    recording: &'a Recording,
) -> &'a [Move] {
    let counted = recording.setup.filter(|_| !session.loaded().game.has_rounds());
    let setup = counted.unwrap_or(session.trial().play().moves.len());
    &recording.moves[setup.min(recording.moves.len())..]
}

/// Plays the first turns of a recording by touch.
pub(crate) fn play<C: Chance + Clone>(
    session: &mut Session<C>,
    recording: &Recording,
    most: usize,
) -> Result<(), String> {
    for (number, java) in turns(session, recording).iter().enumerate().take(most) {
        turn(session, java).map_err(|problem| format!("move {}: {problem}", number + 1))?;
    }
    Ok(())
}

/// Makes one recorded move by touch, and returns what had to be done for it.
pub(crate) fn turn<C: Chance + Clone>(
    session: &mut Session<C>,
    java: &Move,
) -> Result<Vec<Step>, String> {
    let game = &session.loaded().game;
    let java = &replay::as_written_today(java, game, session.trial());
    let choices = replay::choose(game, session.trial(), java, session.dice(), &budget())?;
    let steps = choose(session, choices)?;
    if session.last_decision().is_none_or(|made| !replay::same_move(made, java)) {
        return Err("touching led to another move than the recorded one".into());
    }
    Ok(steps)
}

/// Makes legal moves by touch, one for each player who decides now, and returns what had to be done
/// for them.
///
/// Before each choice every legal move has to be within reach.
pub(crate) fn choose<C: Chance + Clone>(
    session: &mut Session<C>,
    choices: Vec<usize>,
) -> Result<Vec<Step>, String> {
    let mut steps = vec![];
    for choice in choices {
        let mut view = session.view();
        if view.pass_to.is_some() {
            session.look();
            view = session.view();
        }
        reach_all(session)?;
        make(session, view, choice, &mut steps)?;
    }
    Ok(steps)
}

/// Touches the middle of a place and makes sure that the touch means that place.
fn touch_middle(painter: &Painter, place: Place, usable: &[Place]) -> Result<(), String> {
    let (panel, middle) = painter.locate(place).ok_or_else(|| format!("{place:?} is not shown"))?;
    match painter.touched(panel, middle, 0.0, usable) {
        Some(touched) if (touched.kind, touched.site) == (place.kind, place.site) => Ok(()),
        touched => Err(format!("a touch on {place:?} means {touched:?}")),
    }
}

/// Makes sure that every legal move of the player who chooses now can be made by touch.
fn reach_all<C: Chance + Clone>(session: &mut Session<C>) -> Result<(), String> {
    let painter = session.painter();
    let legal = session.trial().legal();
    let player = session.chooser();
    let choices = Choices::new(legal, player);
    let mut reached = vec![false; legal.len()];
    let mut open = vec![Picker::default()];
    while let Some(picker) = open.pop() {
        let offer = picker.offer(&choices);
        let usable = [picker.picked(), &offer.places, &offer.instead].concat();
        offer.moves.iter().for_each(|&choice| reached[choice] = true);
        for &place in &offer.places {
            touch_middle(&painter, place, &usable)?;
            let mut next = picker.clone();
            match next.pick(place, &choices) {
                Picked::Move(choice) => reached[choice] = true,
                Picked::More => open.push(next),
                Picked::Nothing => return Err(format!("{place:?} is offered but does nothing")),
            }
        }
    }
    let mine = |m: &ludii_core::play::Move| player.is_none_or(|player| m.mover == player);
    let missed = legal.iter().enumerate().find(|&(choice, m)| {
        let equal = |at: usize| reached[at] && legal[at] == *m;
        mine(m) && !reached[choice] && !(0..legal.len()).any(equal)
    });
    missed.map_or(Ok(()), |(_, m)| {
        let m = ludii_core::play::notation::write_move(m);
        Err(format!("this move is out of reach: {m}"))
    })
}

/// The panel and the position where a scene shows the spot of a place.
fn shown(scene: &Scene, place: Place) -> Option<(usize, Pos)> {
    scene.panels.iter().enumerate().find_map(|(number, panel)| {
        let is_there =
            |spot: &&Spot| (spot.place.kind, spot.place.site) == (place.kind, place.site);
        panel.spots.iter().find(is_there).map(|spot| (number, spot.at))
    })
}

/// Makes one of the legal moves through touches on what the player is shown, which is `view` at
/// first, and a choice from the list if one is needed.
fn make<C: Chance + Clone>(
    session: &mut Session<C>,
    mut view: View,
    choice: usize,
    steps: &mut Vec<Step>,
) -> Result<(), String> {
    let wanted = session.trial().legal()[choice].clone();
    let before = session.revision();
    let decisions = view.decisions;
    for place in ludii_app::picker::places(&wanted) {
        let (panel, at) = shown(&view.scene, place).ok_or("a place is not shown")?;
        session.touch(panel, at, &budget()).map_err(|e| e.to_string())?;
        steps.push(Step::Touch(panel, at.x, at.y));
        view = session.view();
    }
    if view.decisions > decisions || view.pass_to.is_some() && session.revision() > before {
        return Ok(());
    }
    let same = |number: &usize| session.trial().legal().get(*number) == Some(&wanted);
    let offered = view.choices.iter().map(|choice| choice.number).find(same);
    let number = offered.ok_or("the move is not in the list of choices")?;
    steps.push(Step::Choose(number));
    session.play(number, &budget()).map_err(|e| e.to_string())
}
