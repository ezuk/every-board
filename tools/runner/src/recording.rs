//! Reads the recorded games that come with Ludii.

use std::path::{Path, PathBuf};

use ludii_core::play::{Move, notation};

use crate::reference::{self, read};

/// One recorded game.
#[derive(Clone, Debug, Default)]
pub(crate) struct Recording {
    /// The chosen options, such as `Board Size/5x5`.
    pub(crate) options: Vec<String>,
    /// The state of Java's random number generator before the game started.
    pub(crate) chance: [u8; 8],
    /// Every move, with those of the setup first.
    pub(crate) moves: Vec<Move>,
    /// How many of the moves belong to the setup. Early versions of Ludii did not record this.
    pub(crate) setup: Option<usize>,
    /// How many legal moves there were at each turn.
    pub(crate) legal: Vec<usize>,
    /// The winner and how the game ended, if it did.
    pub(crate) end: Option<(i32, String)>,
    /// The rank of each player, starting with player 1.
    pub(crate) ranks: Vec<f64>,
    /// Whether a person played it in Ludii's window. Such files leave out how many legal moves there
    /// were and how the game ended.
    pub(crate) by_hand: bool,
}

/// The folder of a game's recordings.
pub(crate) fn folder(game: &str) -> PathBuf {
    reference::ludii().join("Player/res/random_trials").join(game)
}

/// The recordings of a game, in order of their names. Deduction puzzles have one, a solution played
/// by hand.
pub(crate) fn paths(game: &str) -> Vec<PathBuf> {
    in_folder(&folder(game))
}

/// The recordings in a folder, in order of their names.
pub(crate) fn in_folder(folder: &Path) -> Vec<PathBuf> {
    let files = std::fs::read_dir(folder).into_iter().flatten().flatten();
    let mut paths: Vec<_> = files.map(|file| file.path()).collect();
    paths.retain(|path| is_random(path) || is_by_hand(path));
    paths.sort();
    paths
}

/// Whether a file is a full recording of random play.
pub(crate) fn is_random(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension == "txt")
}

fn is_by_hand(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension == "trl")
}

/// Reads one recording.
pub(crate) fn load(path: &Path) -> Result<Recording, String> {
    let recording = parse(&read(path)?);
    let recording = recording.map_err(|problem| format!("{}: {problem}", path.display()))?;
    Ok(Recording { by_hand: is_by_hand(path), ..recording })
}

/// Reads the text of a recording.
fn parse(text: &str) -> Result<Recording, String> {
    let mut recording = Recording::default();
    let mut in_options = false;
    for line in text.lines().map(str::trim_end) {
        let bad = || format!("cannot read {line:.80}");
        match line {
            "START GAME OPTIONS" => in_options = true,
            "END GAME OPTIONS" => in_options = false,
            _ if in_options => recording.options.push(line.to_owned()),
            _ => {}
        }
        let (key, value) = line.split_once('=').unwrap_or((line, ""));
        match key.trim() {
            _ if in_options => {}
            "RNG internal state" => {
                let bytes: Vec<_> = value.split(',').filter_map(|b| b.parse::<i8>().ok()).collect();
                let bytes: Vec<_> = bytes.into_iter().map(i8::cast_unsigned).collect();
                recording.chance = bytes.try_into().map_err(|_| bad())?;
            }
            "Move" => {
                let m = notation::read_move(value);
                recording.moves.push(m.map_err(|problem| format!("{problem} in {value:.80}"))?);
            }
            "LEGAL MOVES LIST SIZE" => {
                recording.legal.push(value.trim().parse().map_err(|_| bad())?);
            }
            "numInitialPlacementMoves" => {
                recording.setup = Some(value.parse().map_err(|_| bad())?);
            }
            "winner" => recording.end = Some((value.parse().map_err(|_| bad())?, String::new())),
            "endtype" => {
                if let Some((_, how)) = &mut recording.end {
                    value.clone_into(how);
                }
            }
            "rankings" => {
                let ranks: Result<Vec<_>, _> = value.split(',').skip(1).map(str::parse).collect();
                recording.ranks = ranks.map_err(|_| bad())?;
            }
            _ => {}
        }
    }
    Ok(recording)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_options_are_read_as_they_are() {
        let text = "game=Test\nSTART GAME OPTIONS\nWin/winner=2\nBoard Size/5x5\n\
                    END GAME OPTIONS\nLEGAL MOVES LIST SIZE = 9\nwinner=1\nendtype=NaturalEnd\n";
        let recording = parse(text).expect("a recording");
        assert_eq!(recording.options, ["Win/winner=2", "Board Size/5x5"]);
        assert_eq!(recording.legal, [9]);
        assert_eq!(recording.end, Some((1, "NaturalEnd".to_owned())));
    }

    #[test]
    fn a_damaged_line_is_named() {
        let problem = parse("winner=nobody").expect_err("no number");
        assert_eq!(problem, "cannot read winner=nobody");
    }
}
