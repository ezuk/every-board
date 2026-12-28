//! A report of a problem, which a player can send to the makers of the app. It is a text that people
//! can read, and its last line is the saved game, so that the app can open it again.

use std::fmt::Write;

use ludii_core::text::Selection;
use serde::Deserialize;
use serde_json::Value;

use super::reply::Hello;
use crate::Session;
use crate::chance::Luck;
use crate::load::Origin;
use crate::session::Save;

/// How a report starts. The apps know one by this line when they open a file.
const HEADING: &str = "Report of a problem";

/// What a player reports.
#[derive(Debug, Deserialize)]
pub(super) struct Told {
    /// The app with its version, and the device it runs on.
    app: String,
    /// What went wrong, in the words of the player.
    #[serde(default)]
    words: String,
    /// The game that is being played.
    pub(super) session: Option<u32>,
    /// A saved game that cannot go on. It may be damaged, so it is kept as it is.
    save: Option<Value>,
    /// A game that cannot be opened.
    game: Option<Origin>,
    #[serde(default)]
    options: Vec<String>,
    ruleset: Option<usize>,
    /// What the app said about it.
    trouble: Option<String>,
}

/// A name for the file, and the text.
pub(super) struct Report {
    pub(super) name: String,
    pub(super) text: String,
}

impl Told {
    /// Writes the report.
    pub(super) fn write(self, hello: &Hello, session: Option<&mut Session<Luck>>) -> Report {
        let mut text = format!("{HEADING}\n\n");
        let words = match self.words.trim() {
            "" => "(The player wrote nothing.)",
            words => words,
        };
        add(&mut text, &format!("{words}\n"));
        add(&mut text, &format!("App: {}", self.app));
        add(&mut text, &format!("Engine: {}, games of {}", hello.engine, hello.origin));
        if let Some(trouble) = &self.trouble {
            add(&mut text, &format!("The app said: {trouble}"));
        }
        let mut name = None;
        let mut save = self.save.map(|save| save.to_string());
        if let Some(session) = session {
            name = Some(session.loaded().name.clone());
            add_session(&mut text, session);
            let dice = session.first_dice().dice();
            save = dice.and_then(|dice| serde_json::to_string(&session.save_with(dice)).ok());
        } else if let Some(save) = &save {
            if let Ok(save) = serde_json::from_str::<Save>(save) {
                add_game(&mut text, &save.name, &save.game, &save.selection());
                add(&mut text, "\nMoves:");
                for (number, decision) in (1..).zip(&save.decisions) {
                    add(&mut text, &format!("{number}. {}", decision.notation));
                }
                name = Some(save.name);
            }
        } else if let Some(game) = &self.game {
            let title = match game {
                Origin::Pack(id) => id.rsplit('/').next().unwrap_or(id),
                Origin::Own { file, .. } => file.name.strip_suffix(".lud").unwrap_or(&file.name),
            };
            name = Some(title.to_owned());
            let selection = Selection { options: self.options, ruleset: self.ruleset };
            add_game(&mut text, title, game, &selection);
            if let Origin::Own { file, definitions } = game {
                for file in [file].into_iter().chain(definitions) {
                    add(&mut text, &format!("\nThe file {}:\n{}", file.name, file.text));
                }
            }
        }
        if let Some(save) = save {
            add(&mut text, &format!("\nThe saved game:\n{save}"));
        }
        let name = name.map_or_else(|| HEADING.to_owned(), |name| format!("{HEADING} in {name}"));
        Report { name, text }
    }
}

fn add(text: &mut String, line: &str) {
    // Writing to a text never fails.
    let _ = writeln!(text, "{line}");
}

/// The game with everything that was chosen.
fn add_game(text: &mut String, name: &str, game: &Origin, selection: &Selection) {
    let from = match game {
        Origin::Pack(id) => id.clone(),
        Origin::Own { file, .. } => format!("a file of the player, {}", file.name),
    };
    add(text, &format!("Game: {name} ({from})"));
    if let Some(ruleset) = selection.ruleset {
        add(text, &format!("Ruleset: number {ruleset}"));
    }
    if !selection.options.is_empty() {
        add(text, &format!("Options: {}", selection.options.join(", ")));
    }
}

fn add_session(text: &mut String, session: &mut Session<Luck>) {
    let loaded = session.loaded().clone();
    add_game(text, &loaded.name, &loaded.origin, &loaded.selection);
    let view = session.view();
    let name = |number: i32| {
        let player = view.players.iter().find(|player| player.number == number);
        player.map_or("Everyone", |player| &player.name)
    };
    for player in &view.players {
        let score = player.score.map(|score| format!(", score {score}")).unwrap_or_default();
        let seat = format!("{:?}", player.seat).to_lowercase();
        add(text, &format!("{}: {seat}{score}", player.name));
    }
    add(text, &format!("Now: {}", view.status));
    let moves = session.history();
    add(text, "\nMoves:");
    if moves.len() < view.decisions {
        add(text, "They are only in the saved game, because the players have secrets.");
    }
    for (number, turn) in (1..).zip(&moves) {
        add(text, &format!("{number}. {}: {}", name(turn.player), turn.label));
    }
}
