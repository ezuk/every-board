//! Why a text could not be matched, and where.

use std::fmt;

use super::{Class, Constructor};
use crate::budget::Budget;
use crate::error::{Error, ErrorKind, Location, Stage};
use crate::text::Span;

/// What stopped a text from being matched, with its place in the expanded text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    kind: ErrorKind,
    stage: Stage,
    pub(super) message: String,
    pub(super) span: Span,
    /// What the author probably meant to write.
    pub(super) meant: Option<String>,
    /// The forms of the rule around it that came closest.
    pub(super) forms: Vec<(&'static Class, &'static Constructor)>,
}

impl Problem {
    pub(super) fn new(kind: ErrorKind, message: impl Into<String>, span: Span) -> Self {
        let message = message.into();
        Self { kind, stage: Stage::Matching, message, span, meant: None, forms: vec![] }
    }

    /// A text that breaks a rule of the language.
    pub(super) fn invalid(message: impl Into<String>, span: Span) -> Self {
        Self::new(ErrorKind::Invalid, message, span)
    }

    /// A text that cannot be split into brackets and words.
    pub(super) fn syntax(message: impl Into<String>, span: Span) -> Self {
        Self { stage: Stage::Parsing, ..Self::invalid(message, span) }
    }

    /// The problem of having run out of work or been cancelled, if `budget` has stopped.
    pub(super) fn stopped(budget: &Budget) -> Option<Self> {
        let error = budget.check(Stage::Matching).err()?;
        Some(Self::new(error.kind().clone(), error.message(), Span::default()))
    }

    /// What kind of problem it is.
    pub fn kind(&self) -> &ErrorKind {
        &self.kind
    }

    /// One sentence for the author.
    pub fn message(&self) -> &str {
        &self.message
    }

    /// The part of the expanded text that it is about.
    pub fn span(&self) -> Span {
        self.span
    }

    /// What the author probably meant to write in place of a name that does not exist.
    pub fn meant(&self) -> Option<&str> {
        self.meant.as_deref()
    }

    /// The forms of the rule around it that took the most arguments, or none if the problem is not
    /// about the arguments of a rule.
    pub fn forms(&self) -> &[(&'static Class, &'static Constructor)] {
        &self.forms
    }

    /// The same problem as an error, at the place in the author's file that [`span`](Self::span)
    /// came from.
    pub fn into_error(self, location: Option<Location>) -> Error {
        Error::new(self.kind, self.stage, self.message).at(location)
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Problem {}
