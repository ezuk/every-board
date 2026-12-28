//! The files a game is built from, and errors that point into them.

use std::cell::RefCell;
use std::sync::Arc;

use super::tracked::{Place, Text};
use crate::budget::Budget;
use crate::error::{Error, ErrorKind, Location, Stage};

/// One file as the author wrote it.
#[derive(Debug)]
pub(super) struct File {
    pub(super) name: String,
    pub(super) content: String,
}

impl File {
    fn location(&self, place: Place) -> Location {
        let start = (place.start as usize).min(self.content.len());
        let end = (place.end as usize).clamp(start, self.content.len());
        let bytes = self.content.as_bytes();
        let line_start = bytes[..start].iter().rposition(|&b| b == b'\n').map_or(0, |i| i + 1);
        let newlines = bytes[..start].iter().filter(|&&b| b == b'\n').count();
        let column = bytes[line_start..start].iter().filter(|&&b| b & 0xc0 != 0x80).count();
        let count = |n: usize| u32::try_from(n + 1).unwrap_or(u32::MAX);
        Location {
            file: self.name.clone(),
            bytes: start..end,
            line: count(newlines),
            column: count(column),
        }
    }
}

/// The game's file and the library's definition files.
#[derive(Clone, Debug)]
pub(super) struct Files {
    pub(super) game: Arc<File>,
    pub(super) definitions: Arc<Vec<Arc<File>>>,
}

impl Files {
    pub(super) fn location(&self, place: Place) -> Option<Location> {
        let file = match place.file.checked_sub(1) {
            None => &self.game,
            Some(index) => self.definitions.get(index as usize)?,
        };
        Some(file.location(place))
    }

    /// An error in the author's text at byte `at` of `text`.
    pub(super) fn error(&self, text: &Text, at: usize, message: impl Into<String>) -> Error {
        self.problem(ErrorKind::Invalid, text, at, message)
    }

    /// Like [`error`](Self::error), for a text that is too big or too deeply nested.
    pub(super) fn too_large(&self, text: &Text, at: usize, message: impl Into<String>) -> Error {
        self.problem(ErrorKind::TooLarge, text, at, message)
    }

    pub(super) fn problem(
        &self,
        kind: ErrorKind,
        text: &Text,
        at: usize,
        message: impl Into<String>,
    ) -> Error {
        let location = self.location(text.places(at).0);
        Error::new(kind, Stage::Expanding, message).at(location)
    }
}

/// An error that is not about one place in the text.
pub(super) fn invalid(message: impl Into<String>) -> Error {
    Error::new(ErrorKind::Invalid, Stage::Expanding, message)
}

/// What every step of expansion needs.
pub(super) struct Job<'a> {
    pub(super) files: Files,
    pub(super) budget: &'a Budget,
    /// What the steps noticed on the way.
    pub(super) noted: RefCell<Noted>,
}

/// What the steps of expansion notice about the definitions of a game.
#[derive(Debug, Default)]
pub(super) struct Noted {
    /// The names of the game's own definitions, with quotes.
    pub(super) own: Vec<String>,
    /// The calls of definitions in the game's file.
    pub(super) uses: Vec<Use>,
    /// The names that are called and defined nowhere, without quotes.
    pub(super) unknown: Vec<(String, Place)>,
}

/// A call of a definition in the game's file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Use {
    /// The name with its quotes.
    pub(super) name: String,
    pub(super) given: usize,
    pub(super) taken: usize,
    pub(super) at: Place,
}

impl<'a> Job<'a> {
    pub(super) fn new(files: Files, budget: &'a Budget) -> Self {
        Self { files, budget, noted: RefCell::default() }
    }

    /// Charges for one look through `bytes` bytes of text.
    pub(super) fn scan(&self, bytes: usize) -> Result<(), Error> {
        let units = u32::try_from(bytes / 64 + 1).unwrap_or(u32::MAX);
        self.budget.charge(units, Stage::Expanding)
    }
}
