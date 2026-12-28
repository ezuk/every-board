//! What an app can ask for.

use serde::{Deserialize, Deserializer};

use super::report::Told;
use crate::load::Origin;
use crate::session::{Act, Save, Seat};

/// What every command starts with. Its number comes back in the answer.
#[derive(Debug, Deserialize)]
pub(super) struct Header {
    pub(super) v: u32,
    pub(super) request: u32,
}

/// A session. With a revision, the command only counts if the session has not changed since.
#[derive(Clone, Copy, Debug, Deserialize)]
pub(super) struct Which {
    pub(super) session: u32,
    pub(super) revision: Option<u64>,
}

/// The game to open and how to start it.
#[derive(Debug, Deserialize)]
pub(super) struct Start {
    pub(super) game: Origin,
    #[serde(default)]
    pub(super) options: Vec<String>,
    pub(super) ruleset: Option<usize>,
    #[serde(default)]
    pub(super) seats: Vec<Seat>,
    #[serde(flatten)]
    pub(super) luck: Source,
}

/// Where the chance in a new game comes from.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum Source {
    /// Random bytes of the device.
    Seed(Seed),
    /// The results of a recorded game.
    #[cfg(feature = "testing")]
    Chance(crate::testing::Listed),
}

#[derive(Debug, Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
pub(super) enum Command {
    /// Which versions these are.
    Hello,
    /// Every game in the pack.
    Library,
    /// The story, rules, credits, options and text of a game.
    Page {
        game: Origin,
        #[serde(default)]
        options: Vec<String>,
        ruleset: Option<usize>,
    },
    /// Loads a game and sets it up.
    Open(Start),
    /// Opens a game as a tutorial. It decides the seats itself.
    Learn(Start),
    /// Carries out a button of a tutorial's card.
    Coach {
        #[serde(flatten)]
        which: Which,
        act: Act,
    },
    /// Goes on with a saved game.
    Restore {
        save: Box<Save>,
    },
    /// Forgets a session.
    Close {
        session: u32,
    },
    /// A short hash of everything the rules depend on.
    #[cfg(feature = "testing")]
    Digest {
        session: u32,
    },
    /// The digest of a board as `fixtures/boards.tsv` holds it, without playing the game.
    #[cfg(feature = "testing")]
    Board {
        game: Origin,
        /// The second column of that file, such as `default` or `option Board/3x3`.
        choice: String,
    },
    /// Makes the engine fail on purpose, at once or with `later` in the command after this one, so
    /// that the apps can show that they recover.
    #[cfg(feature = "testing")]
    Panic {
        #[serde(default)]
        later: bool,
    },
    /// Shows a session again, with every part of its scene. With `coordinates`, from now on with
    /// or without coordinates around the board.
    View {
        #[serde(flatten)]
        which: Which,
        coordinates: Option<bool>,
    },
    /// Touches a panel somewhere.
    Touch {
        #[serde(flatten)]
        which: Which,
        panel: usize,
        x: f32,
        y: f32,
        /// How far from the middle of a place a touch may be and still mean it, in the units of
        /// the panel. A finger on a board of small places needs more than the place itself.
        #[serde(default)]
        reach: f32,
    },
    /// Picks a spot of a panel by its number, for keyboards and screen readers.
    Pick {
        #[serde(flatten)]
        which: Which,
        panel: usize,
        spot: usize,
    },
    /// Makes one of the moves offered by name.
    Play {
        #[serde(flatten)]
        which: Which,
        choice: usize,
    },
    /// The player who has to choose has taken the device.
    Look(Which),
    Undo(Which),
    Redo(Which),
    /// Starts the same game again.
    Restart {
        #[serde(flatten)]
        which: Which,
        seed: Seed,
    },
    /// Says who makes the moves of each player.
    Seats {
        #[serde(flatten)]
        which: Which,
        seats: Vec<Seat>,
    },
    /// Lets the computer think for an amount of work, and with `finish` make its move. A search
    /// keeps the chance that its first seed gave it.
    Think {
        #[serde(flatten)]
        which: Which,
        seed: Seed,
        work: u64,
        #[serde(default)]
        finish: bool,
    },
    /// Writes a session down.
    Save {
        session: u32,
    },
    /// The decisions so far.
    History {
        session: u32,
    },
    /// Writes a report of a problem for the makers of the app. Nothing is sent anywhere.
    Report(Box<Told>),
    /// The position after a number of decisions.
    Recall {
        session: u32,
        decisions: usize,
    },
}

/// Random bytes from the secure source of the device, written as 64 hexadecimal digits.
#[derive(Debug)]
pub(super) struct Seed(pub(super) [u8; 32]);

impl<'de> Deserialize<'de> for Seed {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let text = String::deserialize(from)?;
        let mut bytes = [0; 32];
        let digits = text.as_bytes().as_chunks::<2>().0;
        let digit = |c: u8| char::from(c).to_digit(16).and_then(|digit| u8::try_from(digit).ok());
        for (byte, &[high, low]) in bytes.iter_mut().zip(digits) {
            let both = digit(high).zip(digit(low));
            let (high, low) = both.ok_or_else(|| wrong("other characters"))?;
            *byte = high << 4 | low;
        }
        if text.len() == 64 { Ok(Self(bytes)) } else { Err(wrong("another length")) }
    }
}

fn wrong<E: serde::de::Error>(found: &str) -> E {
    E::custom(format!("a seed is 64 hexadecimal digits, not {found}"))
}
