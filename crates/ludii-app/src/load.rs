//! From an author's text to a game that can be played.

use ludii_core::budget::Budget;
use ludii_core::chance::Chance;
use ludii_core::equipment::Equipment;
use ludii_core::error::{Error, ErrorKind, Stage};
use ludii_core::game::{self, Game, Match, RoundName};
use ludii_core::language::{Arg, Call, match_game, match_metadata};
use ludii_core::text::{self, Expanded, Library, Menu, Selection, Source};

use serde::{Deserialize, Serialize};

use crate::about::About;
use crate::chance::Dice;
use crate::pack::File;
use crate::scene::{Look, World};

/// Where a game comes from, so that a save can find it again.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Origin {
    /// The pack that comes with the apps, by identifier.
    Pack(String),
    /// A file of the player's own.
    Own {
        /// The game.
        file: File,
        /// Definitions that the player supplied with it.
        definitions: Vec<File>,
    },
}

/// A game ready to be played, with everything an app says about it.
#[derive(Clone, Debug)]
pub struct Loaded {
    /// Where it comes from.
    pub origin: Origin,
    /// The name in its text.
    pub name: String,
    /// Its story, rules and credits.
    pub about: About,
    /// The rules and equipment.
    pub game: Match,
    /// How the author wants each of its [`games`](Match::games) to look.
    pub looks: Vec<Look>,
    /// What can be chosen before it starts.
    pub menu: Menu,
    /// What was chosen.
    pub selection: Selection,
    /// What drew the map, in the few games that make a new one each time.
    pub map: Dice,
}

/// Loads a game with the options the player chose.
///
/// `library` holds the shared definitions, and the games that a match is made of. `map` draws the maps
/// of the few games that make a new one each time. `origin` is only kept for saves.
pub fn load(
    origin: Origin,
    source: Source<'_>,
    selection: Selection,
    library: &Library,
    map: Dice,
    budget: &Budget,
) -> Result<Loaded, Error> {
    let menu = text::menu(source, budget)?;
    let reading = Reading::new(source, &selection, library, budget)?;
    let (game, looks) = reading.build(library, &mut map.clone(), budget)?;
    let name = name_in(&reading.call).unwrap_or(source.name).to_owned();
    let about = about(&reading.text, budget);
    Ok(Loaded { origin, name, about, game, looks, menu, selection, map })
}

/// A text with the player's choices applied, matched to the language and ready to be built.
#[derive(Clone, Debug)]
pub struct Reading {
    /// The text after its options and definitions have been put in.
    pub text: Expanded,
    /// What that text says.
    pub call: Call,
}

impl Reading {
    /// Applies options and definitions to a text and matches it to the language.
    pub fn new(
        source: Source<'_>,
        selection: &Selection,
        library: &Library,
        budget: &Budget,
    ) -> Result<Self, Error> {
        let text = text::expand(source, selection, library, budget)?;
        let call = matched(&text, budget)?;
        Ok(Self { text, call })
    }

    /// Reads the game that a round of a match is played with.
    pub fn of_round(round: RoundName, library: &Library, budget: &Budget) -> Result<Self, Error> {
        let source = library.game(&round.game).ok_or_else(|| {
            let kind = ErrorKind::MissingResource { name: round.game.clone() };
            let message = format!("The match needs the game \"{}\"", round.game);
            Error::new(kind, Stage::Building, message)
        })?;
        let options = round.option.into_iter().collect();
        Self::new(source, &Selection { options, ruleset: None }, library, budget)
    }

    /// Builds the game or the match, and reads how each of its games should look.
    pub fn build(
        &self,
        library: &Library,
        chance: &mut dyn Chance,
        budget: &Budget,
    ) -> Result<(Match, Vec<Look>), Error> {
        let rounds = Match::round_names(&self.call);
        if rounds.is_empty() {
            let game = self.build_game(chance, budget)?;
            let look = self.look(&game, budget);
            return Ok((game.into(), vec![look]));
        }
        let (mut games, mut looks) = (vec![], vec![]);
        for round in rounds {
            let round = Self::of_round(round, library, budget)?;
            let game = round.build_game(chance, budget)?;
            looks.push(round.look(&game, budget));
            games.push(game);
        }
        let game = Match::compile(&self.call, games, &|span| self.text.game.location(span))?;
        Ok((game, looks))
    }

    /// Builds the game of a text that is not a match.
    pub fn build_game(&self, chance: &mut dyn Chance, budget: &Budget) -> Result<Game, Error> {
        let locate = |span| self.text.game.location(span);
        let equipment = Equipment::build(&self.call, budget).map_err(|e| e.locate(locate))?;
        Game::compile(&self.call, equipment.into(), &locate, chance, budget)
    }

    /// How the author wants the game of this text to look.
    pub fn look(&self, game: &Game, budget: &Budget) -> Look {
        Look::new(metadata(&self.text, budget).as_ref(), game)
    }
}

/// What is known about a game without building it.
pub struct Title {
    /// The name that the text gives, or that of the file if the text cannot be read.
    pub name: String,
    /// How many play it, or 0 if that is not known.
    pub players: u32,
    /// Why the text cannot be matched to the language.
    pub problem: Option<Error>,
}

impl Title {
    /// Reads it from the text of a file.
    pub fn read(file: &str, text: &Expanded, library: &Library, budget: &Budget) -> Self {
        let name = file.rsplit('/').next().unwrap_or(file).trim_end_matches(".lud").to_owned();
        let call = match matched(text, budget) {
            Ok(call) => call,
            Err(problem) => return Self { name, players: 0, problem: Some(problem) },
        };
        let name = name_in(&call).map_or(name, str::to_owned);
        // A match is for as many players as its games.
        let players = match Match::round_names(&call).into_iter().next() {
            Some(round) => {
                let first = Reading::of_round(round, library, budget).ok();
                first.map(|first| game::players(&first.call))
            }
            None => Some(game::players(&call)),
        };
        Self { name, players: players.map_or(0, i32::unsigned_abs), problem: None }
    }
}

/// What an expanded text says about its game.
pub fn about(text: &Expanded, budget: &Budget) -> About {
    About::new(metadata(text, budget).as_ref())
}

/// The world of colours that a game is in.
pub fn world(text: &Expanded, budget: &Budget) -> World {
    World::new(metadata(text, budget).as_ref())
}

/// The metadata of a game. If it cannot be read, the game can still be played.
pub fn metadata(text: &Expanded, budget: &Budget) -> Option<Call> {
    let metadata = text.metadata.as_ref()?;
    match_metadata(metadata.as_str(), budget).ok().flatten()
}

/// The name that the text of a game gives.
pub fn name_in(call: &Call) -> Option<&str> {
    match call.arg("name") {
        Arg::Text(name) => Some(name),
        _ => None,
    }
}

/// Matches an expanded text to the language.
fn matched(text: &Expanded, budget: &Budget) -> Result<Call, Error> {
    let call = match_game(text.game.as_str(), budget).map_err(|problem| {
        let location = text.game.location(problem.span());
        problem.into_error(location)
    })?;
    text.game.check_names(budget)?;
    Ok(call)
}
