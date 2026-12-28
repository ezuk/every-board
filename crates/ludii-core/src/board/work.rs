//! Errors and limits shared by the code that builds boards.

use crate::budget::Budget;
use crate::error::{Error, ErrorKind, Stage};

/// Most vertices, edges or faces that one graph may have.
pub(crate) const MAX_ELEMENTS: usize = 20_000;

/// Longest run of constructs inside one another.
const MAX_DEPTH: u32 = 100;

/// What building a board needs besides the text: the work budget and the nesting depth so far.
#[derive(Clone, Copy)]
pub(crate) struct Work<'a> {
    budget: &'a Budget,
    depth: u32,
}

impl<'a> Work<'a> {
    pub(crate) fn new(budget: &'a Budget) -> Self {
        Self { budget, depth: 0 }
    }

    /// Spends `units` of work.
    pub(crate) fn charge(&self, units: usize) -> Result<(), Error> {
        let units = u32::try_from(units).unwrap_or(u32::MAX);
        self.budget.charge(units.max(1), Stage::Building)
    }

    /// Steps into a construct inside the current one.
    pub(crate) fn deeper(&self) -> Result<Self, Error> {
        if self.depth >= MAX_DEPTH {
            return Err(too_large(
                "The board is described by too many constructs inside one another",
            ));
        }
        Ok(Self { budget: self.budget, depth: self.depth + 1 })
    }
}

pub(crate) fn invalid(message: impl Into<String>) -> Error {
    Error::new(ErrorKind::Invalid, Stage::Building, message)
}

pub(crate) fn too_large(message: impl Into<String>) -> Error {
    Error::new(ErrorKind::TooLarge, Stage::Building, message)
}

pub(crate) fn unsupported(feature: &str) -> Error {
    Error::unsupported(feature.rsplit('.').next().unwrap_or(feature).to_owned())
}
