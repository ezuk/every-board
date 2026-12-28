//! Draws scenes to files, to look at them without an app.

use std::fs;
use std::sync::Arc;

use ludii_app::Session;
use ludii_app::load::{self, Origin};
use ludii_app::pack::File;
use ludii_app::scene::{Preferences, Spot, Use};
use ludii_app::session::Save;
use ludii_author::picture::svg;
use ludii_core::budget::Budget;
use ludii_core::chance::Chance;
use ludii_core::play::Move;
use ludii_core::text::{Library, Source};

use crate::recording::{self, Recording};
use crate::{pack, reference, replay, suite, touch};

/// Draws a game after some turns of one of its recordings, or its opening without one.
///
/// `extras` are those of [`write()`].
pub(crate) fn draw(
    game: &str,
    number: usize,
    turn: usize,
    file: &str,
    extras: &[&str],
) -> Result<bool, String> {
    let paths = recording::paths(game);
    let recording = match number.checked_sub(1).and_then(|at| paths.get(at)) {
        Some(path) => recording::load(path)?,
        None => Recording::default(),
    };
    let mut session = touch::session(game, &recording, &pack::library()?)?;
    let turns = touch::turns(&session, &recording);
    follow(&mut session, &turns[..turn.min(turns.len())])?;
    write(session, file, extras)
}

/// Makes recorded moves without a touch, which is much faster.
fn follow<C: Chance + Clone>(session: &mut Session<C>, turns: &[Move]) -> Result<(), String> {
    for java in turns {
        let budget = Budget::unlimited();
        let (game, trial) = (&session.loaded().game, session.trial());
        let java = replay::as_written_today(java, game, trial);
        for choice in replay::choose(game, trial, &java, session.dice(), &budget)? {
            session.play(choice, &budget).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

/// Draws a game that one of the apps has saved, as it stands.
pub(crate) fn saved(save: &str, file: &str, extras: &[&str]) -> Result<bool, String> {
    let save = fs::read_to_string(save).map_err(|e| format!("{save}: {e}"))?;
    write(restore(&save)?, file, extras)
}

/// The session that a save holds, set up as the apps do it.
fn restore(save: &str) -> Result<Session, String> {
    let save: Save = serde_json::from_str(save).map_err(|e| format!("this is not a save: {e}"))?;
    let mut library = library()?;
    let text = match &save.game {
        Origin::Pack(id) => reference::read(&pack::path(id))?,
        Origin::Own { file, definitions } => {
            for File { name, text } in definitions {
                library.add_definition(name, text).map_err(|e| e.to_string())?;
            }
            file.text.clone()
        }
    };
    let name = match &save.game {
        Origin::Pack(id) => id,
        Origin::Own { file, .. } => &file.name,
    };
    let (game, map, budget) = (save.game.clone(), save.map.clone(), Budget::unlimited());
    let source = Source { name, text: &text };
    let loaded = load::load(game, source, save.selection(), &library, map, &budget);
    let session = Session::restore(Arc::new(loaded.map_err(|e| e.to_string())?), &save, &budget);
    session.map_err(|e| e.to_string())
}

/// The shared definitions of the pack, and the games that a match can be made of.
fn library() -> Result<Library, String> {
    let mut library = pack::library()?;
    for id in reference::games()? {
        library.add_game(&id, &reference::read(&pack::path(&id))?);
    }
    Ok(library)
}

/// Draws the position of a session.
///
/// `extras` can hold `coordinates`, `labels` to list what a screen reader says, `unseen` for what is
/// shown before a player takes the device, and numbers of sites of the board to touch.
fn write<C: Chance + Clone>(
    mut session: Session<C>,
    file: &str,
    extras: &[&str],
) -> Result<bool, String> {
    let is_known = |extra: &&&str| {
        ["coordinates", "labels", "unseen"].contains(extra) || extra.parse::<i32>().is_ok()
    };
    if let Some(unknown) = extras.iter().find(|extra| !is_known(extra)) {
        return Err(format!("{unknown} is neither a site nor a known word"));
    }
    if !extras.contains(&"unseen") {
        session.look();
    }
    session.prefer(Preferences {
        coordinates: extras.contains(&"coordinates"),
        ..Preferences::default()
    });
    let sites = extras.iter().filter_map(|extra| extra.parse::<i32>().ok());
    for site in sites {
        let scene = session.view().scene;
        let mut spots = scene.panels.first().ok_or("no board")?.spots.iter();
        let is_there = |spot: &&Spot| spot.place.site == site && spot.usable != Use::None;
        let spot = spots.find(is_there).ok_or_else(|| format!("site {site} cannot be touched"))?;
        session.touch(0, spot.at, &Budget::unlimited()).map_err(|e| e.to_string())?;
    }
    let view = session.view();
    fs::write(file, svg(&view.scene)).map_err(|e| e.to_string())?;
    println!("{}", view.status);
    for choice in &view.choices {
        println!("  {}", choice.label);
    }
    if extras.contains(&"labels") {
        let spots = view.scene.panels.iter().flat_map(|panel| &panel.spots);
        spots.for_each(|spot| println!("  {}", spot.label));
    }
    Ok(true)
}

/// Draws how games start, one file for each into a folder. Games whose names hold one of the texts are
/// drawn, or all without any.
pub(crate) fn openings(folder: &str, wanted: &[&str]) -> Result<bool, String> {
    let library = pack::library()?;
    let mut games = reference::games()?;
    games.retain(|game| wanted.is_empty() || wanted.iter().any(|text| game.contains(text)));
    fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    suite::run("openings", &games, Clone::clone, |game| {
        let mut session = touch::opening(game, &library)?;
        session.look();
        let file = format!("{folder}/{}.svg", game.replace('/', "."));
        fs::write(&file, svg(&session.view().scene)).map_err(|e| format!("{file}: {e}"))
    })
}

/// Draws games at the start, in the middle and at the end of their first recordings, into a folder. A
/// game without a recording is drawn at the start.
pub(crate) fn moments(folder: &str, games: &[&str]) -> Result<bool, String> {
    let library = pack::library()?;
    fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    let title = |game: &&str| (*game).to_owned();
    suite::run("moments", games, title, |game| {
        let paths = recording::paths(game);
        let recording = paths.first().map(|path| recording::load(path)).transpose()?;
        let recording = recording.unwrap_or_default();
        let mut session = touch::session(game, &recording, &library)?;
        let turns = touch::turns(&session, &recording);
        let (first, last) = turns.split_at(turns.len() / 2);
        for (moment, turns) in [("start", &[][..]), ("middle", first), ("end", last)] {
            if turns.is_empty() && moment != "start" {
                continue;
            }
            follow(&mut session, turns)?;
            session.look();
            let name = game.rsplit('/').next().unwrap_or_default();
            let file = format!("{folder}/{name}, {moment}.svg");
            fs::write(&file, svg(&session.view().scene)).map_err(|e| format!("{file}: {e}"))?;
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use ludii_app::chance::Dice;

    use super::*;

    /// Games with a throw of dice before every move, so that a save cannot be read as a recording.
    /// The second is a match of several games.
    const GAMES: [&str; 2] =
        ["board/race/escape/Backgammon", "board/war/replacement/eliminate/all/Bul"];

    #[test]
    fn a_saved_game_is_drawn_as_it_stands() {
        for game in GAMES {
            is_drawn_as_it_stands(game);
        }
        assert!(restore("{}").is_err());
    }

    fn is_drawn_as_it_stands(game: &str) {
        let budget = Budget::unlimited();
        let (library, text) = (library().unwrap(), reference::read(&pack::path(game)).unwrap());
        let (origin, map) = (Origin::Pack(game.into()), Dice::new([3; 32]));
        let source = Source { name: game, text: &text };
        let loaded = load::load(origin, source, <_>::default(), &library, map, &budget).unwrap();
        let mut session =
            Session::new(Arc::new(loaded), vec![], Dice::new([4; 32]), &budget).unwrap();
        let opening = svg(&session.view().scene);
        for _ in 0..12 {
            session.play(0, &budget).unwrap();
        }
        let save = serde_json::to_string(&session.save()).unwrap();
        let mut again = restore(&save).unwrap();
        session.look();
        again.look();
        let drawn = svg(&again.view().scene);
        assert_eq!(drawn, svg(&session.view().scene));
        assert_ne!(drawn, opening);
    }
}
