//! Errors that explain a problem in the author's own terms.

use std::fmt;

use crate::text::Span;

/// The step that was under way when something went wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// Applying options and definitions to the text.
    Expanding,
    /// Splitting the text into words and brackets.
    Parsing,
    /// Matching the text to the rules of the language.
    Matching,
    /// Building the board, pieces and rules.
    Building,
    /// Playing the game.
    Playing,
}

/// What kind of problem it is, for code that needs to react to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ErrorKind {
    /// The text breaks the language's rules.
    Invalid,
    /// The text needs a definition or game that was not supplied.
    MissingResource {
        /// Name as the text gives it.
        name: String,
    },
    /// The text is valid but uses a language feature that this version leaves out.
    Unsupported {
        /// The feature, in the language's own words.
        feature: String,
    },
    /// The text is larger or more deeply nested than allowed.
    TooLarge,
    /// The work limit ran out.
    TooMuchWork,
    /// The caller stopped the work.
    Cancelled,
    /// The decision is not one of the current legal choices.
    IllegalDecision,
}

/// A place in one of the files the game was built from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Location {
    /// File the text came from: the game itself or a definition file.
    pub file: String,
    /// Bytes covered, counted from the start of that file.
    pub bytes: std::ops::Range<usize>,
    /// Line number, counted from 1.
    pub line: u32,
    /// Column in characters, counted from 1.
    pub column: u32,
}

/// A problem that stopped a game from loading or a move from being made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error(Box<Details>);

#[derive(Clone, Debug, PartialEq, Eq)]
struct Details {
    kind: ErrorKind,
    stage: Stage,
    message: String,
    location: Option<Location>,
    span: Option<Span>,
}

impl Error {
    /// A problem with no known place in the text yet.
    pub fn new(kind: ErrorKind, stage: Stage, message: impl Into<String>) -> Self {
        let message = message.into();
        Self(Box::new(Details { kind, stage, message, location: None, span: None }))
    }

    /// The problem that this version leaves out a feature that the game uses, named as an author
    /// would write it.
    pub(crate) fn unsupported(feature: String) -> Self {
        let message = format!("This version does not support {feature}");
        Self::new(ErrorKind::Unsupported { feature }, Stage::Building, message)
    }

    /// Adds the place in the text, unless a more precise one is already known.
    #[must_use]
    pub fn at(mut self, location: Option<Location>) -> Self {
        if self.0.location.is_none() {
            self.0.location = location;
        }
        self
    }

    /// Adds the part of the expanded text that it is about, unless a smaller one is already known.
    #[must_use]
    pub(crate) fn within(mut self, span: Span) -> Self {
        self.0.span.get_or_insert(span);
        self
    }

    /// Looks up the place in the author's files for the part of the expanded text that it is about.
    #[must_use]
    pub fn locate(self, locate: impl Fn(Span) -> Option<Location>) -> Self {
        let location = self.0.span.and_then(locate);
        self.at(location)
    }

    /// What kind of problem it is.
    pub fn kind(&self) -> &ErrorKind {
        &self.0.kind
    }

    /// The step that was under way.
    pub fn stage(&self) -> Stage {
        self.0.stage
    }

    /// One sentence for the author, without the location.
    pub fn message(&self) -> &str {
        &self.0.message
    }

    /// Where in the text the problem is, when known.
    pub fn location(&self) -> Option<&Location> {
        self.0.location.as_ref()
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(l) = &self.0.location {
            write!(f, "{}:{}:{}: ", l.file, l.line, l.column)?;
        }
        f.write_str(&self.0.message)
    }
}

impl std::error::Error for Error {}
