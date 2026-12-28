//! Compares the scenes of a few positions with those that were stored, so that no change of the
//! drawing goes unnoticed.

use std::fs;
use std::path::PathBuf;

use ludii_app::scene::Scene;
use ludii_core::text::Library;

use crate::recording::Recording;
use crate::{pack, paint, reference, suite, touch};

/// Games that together show most ways in which something is drawn: boards of cells, points, lines
/// and holes, stacks, counts, dice, dominoes, tiles, secrets, puzzles and numbers on pieces.
const GAMES: [&str; 12] = [
    "board/hunt/Bagh Guti",
    "board/race/escape/58 Holes",
    "board/race/escape/Yahoudieh",
    "board/race/reach/Geister",
    "board/sow/four_rows/Katro Bevohoka",
    "board/space/connection/Bide",
    "board/space/connection/Trax",
    "board/war/replacement/checkmate/xiangqi/Janggi",
    "board/war/replacement/eliminate/target/Mini Wars",
    "dominoes/Block",
    "math/graph/Sim",
    "puzzle/deduction/Futoshiki",
];

/// Compares each scene with the stored one. With `accept` it is stored instead.
pub(crate) fn run(accept: bool) -> Result<bool, String> {
    let library = pack::library()?;
    suite::run(
        "scenes",
        &GAMES,
        |game| (*game).to_owned(),
        |game| {
            let (ours, file) = (written(&scene(game, &library)?)?, file(game));
            if accept {
                return fs::write(&file, ours).map_err(|e| format!("{}: {e}", file.display()));
            }
            compare(&ours, &reference::read(&file)?)
        },
    )
}

/// The scene after a few moves, always the same ones, with something picked up if that can be done.
fn scene(game: &str, library: &Library) -> Result<Scene, String> {
    let mut session = touch::session(game, &Recording::default(), library)?;
    paint::play(&mut session)?;
    session.look();
    Ok(session.view().scene)
}

/// A scene as it is stored, spread over many lines, so that a change can be read.
fn written(scene: &Scene) -> Result<String, String> {
    let text = serde_json::to_string_pretty(scene).map_err(|e| e.to_string())?;
    Ok(text + "\n")
}

fn file(game: &str) -> PathBuf {
    let name = game.rsplit('/').next().unwrap_or(game);
    reference::root().join("fixtures/scenes").join(format!("{name}.json"))
}

/// Names the first line that differs.
fn compare(ours: &str, stored: &str) -> Result<(), String> {
    if ours == stored {
        return Ok(());
    }
    let same = ours.lines().zip(stored.lines()).take_while(|(ours, stored)| ours == stored).count();
    let line = |text: &str| text.lines().nth(same).unwrap_or("nothing").trim().to_owned();
    Err(format!(
        "line {} is {:.90} and was {:.90}. Look at the picture before you store the new scene",
        same + 1,
        line(ours),
        line(stored)
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scenes_stay_as_they_are() {
        assert_eq!(run(false), Ok(true), "see target/checks/scenes.tsv");
    }

    #[test]
    fn a_changed_scene_is_noticed() {
        let library = pack::library().unwrap();
        let mut scene = scene(GAMES[0], &library).unwrap();
        let before = written(&scene).unwrap();
        assert_eq!(compare(&before, &before), Ok(()));
        scene.panels[0].pieces[0].at.x += 0.01;
        let problem = compare(&written(&scene).unwrap(), &before).unwrap_err();
        assert!(problem.starts_with("line "), "{problem}");
    }
}
