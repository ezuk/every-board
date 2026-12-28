//! The games and shared definitions that come with both apps, in one file.

use ludii_core::error::{Error, ErrorKind, Stage};
use ludii_core::text::{Library, Source};
use serde::{Deserialize, Serialize};

use crate::scene::World;

/// The number of the format.
const VERSION: u32 = 1;

/// Everything that comes with the apps.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pack {
    /// The number of the format.
    pub version: u32,
    /// Which release of Ludii the files come from.
    pub origin: String,
    /// The shared definitions.
    pub definitions: Vec<File>,
    /// The games, sorted by name.
    pub games: Vec<Entry>,
    /// The game to offer to someone who only wants to try one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first: Option<String>,
    /// Games that many people know, which the library shows before all others.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub known: Vec<String>,
}

/// A text file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct File {
    /// Its path, or its name.
    pub name: String,
    /// What is in it.
    pub text: String,
}

/// A game in the pack.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    /// What the library shows of it.
    #[serde(flatten)]
    pub listing: Listing,
    /// Its description, exactly as the author wrote it.
    pub text: String,
}

/// One line of the library.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Listing {
    /// Its path in the pack without `.lud`, such as `board/space/connection/Hex`. It never changes.
    pub id: String,
    /// The name of the game.
    pub name: String,
    /// Other names.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub aliases: Vec<String>,
    /// What kind of game it is, such as `Race`.
    pub kind: String,
    /// One sentence about it.
    pub summary: String,
    /// How many play it.
    pub players: u32,
    /// The world of colours that it is in.
    #[serde(default)]
    pub world: World,
}

impl Pack {
    /// A pack of these files.
    pub fn new(origin: String, definitions: Vec<File>, mut games: Vec<Entry>) -> Self {
        let key = |entry: &Entry| (entry.listing.name.to_lowercase(), entry.listing.id.clone());
        games.sort_by_cached_key(key);
        Self { version: VERSION, origin, definitions, games, first: None, known: vec![] }
    }

    /// Reads a pack that [`write`](Self::write) made.
    pub fn read(bytes: &[u8]) -> Result<Self, Error> {
        let broken = |why: String| {
            let message = format!("The collection of games cannot be read: {why}");
            Error::new(ErrorKind::Invalid, Stage::Expanding, message)
        };
        let pack: Self = serde_json::from_slice(bytes).map_err(|e| broken(e.to_string()))?;
        if pack.version != VERSION {
            return Err(broken(format!("it has format {}", pack.version)));
        }
        Ok(pack)
    }

    /// Writes the pack to one file.
    pub fn write(&self) -> Result<Vec<u8>, Error> {
        serde_json::to_vec(self)
            .map_err(|e| Error::new(ErrorKind::Invalid, Stage::Expanding, e.to_string()))
    }

    /// What games can refer to: the shared definitions and the other games.
    pub fn library(&self) -> Result<Library, Error> {
        let mut library = Library::new();
        for file in &self.definitions {
            library.add_definition(&file.name, &file.text)?;
        }
        for game in &self.games {
            library.add_game(&game.listing.id, &game.text);
        }
        Ok(library)
    }

    /// The game with this identifier.
    pub fn game(&self, id: &str) -> Option<Source<'_>> {
        let entry = self.games.iter().find(|entry| entry.listing.id == id)?;
        Some(Source { name: &entry.listing.id, text: &entry.text })
    }
}
