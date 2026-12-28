//! What an app gets back.

use ludii_core::error::{Error, ErrorKind, Stage};
use ludii_core::text::{Menu, Selection};
use serde::Serialize;

use super::PROTOCOL;
use crate::about::About;
use crate::load::Title;
use crate::pack::{Listing, Pack};
use crate::scene::Scene;
use crate::scene::picture::Picture;
use crate::session::{Save, Turn, View};

/// The answer to one command.
#[derive(Debug, Serialize)]
pub(super) struct Reply {
    v: u32,
    /// The number of the command, unless it could not be read.
    request: Option<u32>,
    ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<Played>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<Failure>,
}

impl Reply {
    pub(super) fn new(request: Option<u32>, result: Result<Played, Failure>) -> Self {
        let ok = result.is_ok();
        let (result, error) = match result {
            Ok(result) => (Some(result), None),
            Err(error) => (None, Some(error)),
        };
        Self { v: PROTOCOL, request, ok, result, error }
    }
}

/// What came of a command. `is` says which kind of result it is.
#[derive(Debug, Serialize)]
#[serde(tag = "is", rename_all = "camelCase")]
pub(super) enum Played {
    Hello(Hello),
    Library {
        games: Vec<Listing>,
        /// The game to offer to someone who only wants to try one.
        #[serde(skip_serializing_if = "Option::is_none")]
        first: Option<String>,
        /// Games that many people know, to show before all others.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        known: Vec<String>,
    },
    Page(Box<GamePage>),
    View {
        session: u32,
        name: String,
        view: Box<View>,
    },
    Thinking(Thought),
    Save {
        save: Box<Save>,
        /// The board as it stands, for the list of games in progress.
        #[serde(skip_serializing_if = "Option::is_none")]
        picture: Option<Picture>,
    },
    History {
        turns: Vec<Turn>,
    },
    Recall {
        scene: Scene,
    },
    /// A report of a problem, with a name for its file.
    Report {
        name: String,
        text: String,
    },
    #[cfg(feature = "testing")]
    Digest {
        digest: String,
    },
    Done {},
}

/// Which versions these are.
#[derive(Debug, Serialize)]
pub(super) struct Hello {
    /// The version of the engine.
    pub(super) engine: &'static str,
    /// Which release of Ludii the games come from.
    pub(super) origin: String,
    /// How many games there are.
    games: usize,
}

impl Hello {
    pub(super) fn new(pack: &Pack) -> Self {
        let (origin, games) = (pack.origin.clone(), pack.games.len());
        Self { engine: env!("CARGO_PKG_VERSION"), origin, games }
    }
}

/// How far the computer has got.
#[derive(Debug, Serialize)]
pub(super) struct Thought {
    /// How many times it has played the game to the end.
    pub(super) playouts: u32,
    /// Whether it has nothing left to find out. The app can then wait without asking again before
    /// it lets the computer move.
    pub(super) done: bool,
}

/// Everything to read about a game, and what can be chosen before it starts.
#[derive(Debug, Serialize)]
pub(super) struct GamePage {
    /// The name of the game.
    name: String,
    /// How many play it, or 0 if the text does not say.
    players: u32,
    about: About,
    /// The headings with their items.
    options: Vec<Group>,
    /// Named sets of choices.
    rulesets: Vec<Ruleset>,
    /// The number of the ruleset in force, if the choices amount to one.
    ruleset: Option<usize>,
    /// The game exactly as its author wrote it.
    text: String,
    /// Why the text cannot be matched to the language. The game then cannot be opened.
    #[serde(skip_serializing_if = "Option::is_none")]
    problem: Option<Failure>,
}

#[derive(Debug, Serialize)]
struct Group {
    heading: String,
    items: Vec<Item>,
    /// The number of the item in force.
    chosen: usize,
}

#[derive(Debug, Serialize)]
struct Item {
    /// What to send to choose it.
    id: String,
    label: String,
    description: String,
}

#[derive(Debug, Serialize)]
struct Ruleset {
    /// What to send to choose it.
    number: usize,
    name: String,
}

impl GamePage {
    pub(super) fn new(
        title: Title,
        about: About,
        menu: &Menu,
        selection: Selection,
        text: &str,
    ) -> Self {
        let named = selection.ruleset.or(menu.default_ruleset);
        let named = named.filter(|_| selection.options.is_empty());
        let mut chosen = selection.options;
        if let Some(ruleset) = selection.ruleset.and_then(|number| menu.rulesets.get(number)) {
            chosen.extend(ruleset.options.iter().cloned());
        }
        let group = |group: &ludii_core::text::OptionGroup| {
            let item = |item: &ludii_core::text::OptionItem| Item {
                id: item.id.clone(),
                label: item.label.clone(),
                description: item.description.clone(),
            };
            let in_force = group.items.iter().position(|item| chosen.contains(&item.id));
            Group {
                heading: group.heading.clone(),
                items: group.items.iter().map(item).collect(),
                chosen: in_force.unwrap_or(group.default),
            }
        };
        // A ruleset without options is one that its author has not written yet.
        let rulesets = menu.rulesets.iter().enumerate().filter(|(_, set)| !set.options.is_empty());
        let rulesets = rulesets.map(|(number, set)| Ruleset {
            number,
            name: set.name.strip_prefix("Ruleset/").unwrap_or(&set.name).to_owned(),
        });
        let options: Vec<Group> = menu.options.iter().map(group).collect();
        let ruleset = named.or_else(|| amounts_to(menu, &options));
        Self {
            name: title.name,
            players: title.players,
            about,
            options,
            rulesets: rulesets.collect(),
            ruleset,
            text: text.to_owned(),
            problem: title.problem.map(Failure::from),
        }
    }
}

/// The ruleset that asks for exactly the choices in force: its own items, and the default of
/// every heading that it does not name.
fn amounts_to(menu: &Menu, chosen: &[Group]) -> Option<usize> {
    let wanted = |options: &[String]| {
        menu.options.iter().zip(chosen).all(|(group, now)| {
            let named = group.items.iter().position(|item| options.contains(&item.id));
            now.chosen == named.unwrap_or(group.default)
        })
    };
    let rulesets = menu.rulesets.iter().enumerate();
    rulesets
        .filter(|(_, set)| !set.options.is_empty())
        .find_map(|(number, set)| wanted(&set.options).then_some(number))
}

/// Why a command was not carried out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum Problem {
    /// The command itself is wrong. This is a mistake in the app.
    Request,
    /// The session has changed since the app last saw it. Showing it again helps.
    Stale,
    /// The session or game is not there.
    Missing,
    /// The game does not allow it now.
    Refused,
    /// The text of the game has a mistake.
    Text,
    /// The game needs a feature or a file that is not here.
    Unsupported,
    /// It would take too much time or memory.
    TooMuch,
    /// The app stopped it.
    Cancelled,
    /// The engine itself failed.
    Broken,
}

/// A problem, and where it is if it is in a text.
#[derive(Debug, Serialize)]
pub(super) struct Failure {
    kind: Problem,
    /// One sentence for the player or author.
    message: String,
    /// What the engine was doing with the game when it failed, in words that the apps show.
    #[serde(skip_serializing_if = "Option::is_none")]
    stage: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    file: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    line: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    column: Option<u32>,
    /// The definition that the text needs and that nobody has given.
    #[serde(skip_serializing_if = "Option::is_none")]
    definition: Option<String>,
}

impl Failure {
    pub(super) fn new(kind: Problem, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
            stage: None,
            file: None,
            line: None,
            column: None,
            definition: None,
        }
    }
}

impl From<Error> for Failure {
    fn from(error: Error) -> Self {
        let kind = match error.kind() {
            ErrorKind::Invalid if error.stage() == Stage::Playing => Problem::Refused,
            ErrorKind::Invalid => Problem::Text,
            ErrorKind::MissingResource { .. } | ErrorKind::Unsupported { .. } => {
                Problem::Unsupported
            }
            ErrorKind::TooLarge | ErrorKind::TooMuchWork => Problem::TooMuch,
            ErrorKind::Cancelled => Problem::Cancelled,
            ErrorKind::IllegalDecision => Problem::Refused,
        };
        let definition = match error.kind() {
            ErrorKind::MissingResource { name } if error.stage() == Stage::Expanding => Some(name),
            _ => None,
        };
        let place = error.location();
        Self {
            kind,
            message: error.message().to_owned(),
            stage: Some(words(error.stage())),
            file: place.map(|place| place.file.clone()),
            line: place.map(|place| place.line),
            column: place.map(|place| place.column),
            definition: definition.cloned(),
        }
    }
}

/// A stage in the words of a player.
fn words(stage: Stage) -> &'static str {
    match stage {
        Stage::Expanding => "While applying the options and definitions",
        Stage::Parsing => "While reading the text",
        Stage::Matching => "While reading the rules",
        Stage::Building => "While building the game",
        Stage::Playing => "While playing",
    }
}
