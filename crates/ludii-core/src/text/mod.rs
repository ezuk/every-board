//! From the author's text to the full text of one game.
//!
//! Java works on the whole text again and again: comments, options, rulesets, definitions, ranges,
//! metadata, white space, and finally a standard layout. The same steps are taken here in the same
//! order, on a text that remembers where each byte came from.

mod arguments;
mod balance;
mod cursor;
mod defines;
mod expand;
mod files;
mod layout;
mod library;
mod menu;
mod metadata;
mod names;
mod options;
mod rewrite;
mod rulesets;
mod scan;
mod span;
mod tokens;
mod tracked;

use std::sync::Arc;

use crate::budget::Budget;
use crate::error::{Error, ErrorKind, Location, Stage};

pub use expand::{expand, expand_anyway};
pub use library::{Definition, Library};
pub use menu::{Menu, MenuRuleset, OptionGroup, OptionItem, menu};
pub use span::Span;

/// The largest a file may be, and the largest a text may grow while it is expanded, in bytes.
/// Java's limit for expansion.
pub const MAX_TEXT: usize = 1_000_000;
/// The largest the game may be in its final layout, which indents every level of nesting.
pub const MAX_LAYOUT: usize = 32 * MAX_TEXT;
/// How often one definition or option marker may be expanded in one go. Java's limit.
pub const MAX_EXPANSIONS: usize = 1000;
/// How many definitions one game may make of its own.
pub const MAX_DEFINITIONS: usize = 2000;
/// The highest argument number a definition may use. Java's limit.
pub const MAX_ARGUMENTS: usize = 20;
/// How far apart the ends of a range such as `1..9` may be. Java's limit.
pub const MAX_RANGE: u32 = 1000;
/// How many sites a range such as `"A1".."B2"` may cover.
pub const MAX_SITE_RANGE: u64 = 10_000;
/// How many option items one game may offer.
pub const MAX_OPTION_ITEMS: usize = 1000;
/// How many rulesets one game may offer.
pub const MAX_RULESETS: usize = 1000;
/// How deeply brackets may be nested.
pub const MAX_DEPTH: usize = 200;

/// A file of the author's, held by the caller.
#[derive(Clone, Copy, Debug)]
pub struct Source<'a> {
    /// What to call the file in messages.
    pub name: &'a str,
    /// Its content.
    pub text: &'a str,
}

/// The player's choices. The default takes what the author recommends.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Selection {
    /// Chosen option items, as `Heading/Item`. Other headings keep their default.
    pub options: Vec<String>,
    /// A ruleset, by its place in [`Menu::rulesets`]. Its options apply under the headings that
    /// `options` says nothing about.
    pub ruleset: Option<usize>,
}

/// One game, written out in full.
#[derive(Clone, Debug)]
pub struct Expanded {
    /// The game, in Java's standard layout.
    pub game: ExpandedText,
    /// The `(metadata ...)` clause, if there is one, with the parts for other choices removed. Its
    /// spacing is the author's, and so is `\"` inside strings, which the game has as `'`.
    pub metadata: Option<ExpandedText>,
    uses: Vec<files::Use>,
}

/// A call of a definition in the game's file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Use {
    /// What the call names.
    pub name: String,
    /// How many arguments it gives.
    pub given: usize,
    /// How many arguments the definition uses. It passes over any beyond them.
    pub taken: usize,
    /// Where the call is.
    pub at: Location,
}

impl Expanded {
    /// The calls of definitions in the game's file, in the order in which they were expanded.
    pub fn uses(&self) -> impl Iterator<Item = Use> {
        self.uses.iter().filter_map(|used| {
            let at = self.game.files.location(used.at)?;
            let files::Use { ref name, given, taken, .. } = *used;
            Some(Use { name: name.trim_matches('"').to_owned(), given, taken, at })
        })
    }
}

/// Expanded text that knows where each part of it was written.
#[derive(Clone, Debug)]
pub struct ExpandedText {
    text: tracked::Text,
    files: files::Files,
}

impl ExpandedText {
    /// The text itself.
    pub fn as_str(&self) -> &str {
        self.text.as_str()
    }

    /// Where the start of `span` was written: in the game, or in the definition or option that
    /// holds it. The bytes reach to the end of the span when that is in the same file.
    pub fn location(&self, span: Span) -> Option<Location> {
        let (mut place, _) = self.text.places(span.start as usize);
        if span.end > span.start {
            let (last, _) = self.text.places(span.end as usize - 1);
            if last.file == place.file && last.end > place.start {
                place.end = last.end;
            }
        }
        self.files.location(place)
    }

    /// Makes sure that every text in quotes names something in the game, as Java does before it
    /// compiles it.
    pub fn check_names(&self, budget: &Budget) -> Result<(), Error> {
        self.unknown_names(budget)?.into_iter().next().map_or(Ok(()), Err)
    }

    /// What is wrong with every text in quotes that names nothing in the game.
    pub fn unknown_names(&self, budget: &Budget) -> Result<Vec<Error>, Error> {
        names::unknown(&files::Job::new(self.files.clone(), budget), &self.text)
    }

    /// For text that came out of a definition or option, the place in the game that asked for it.
    pub fn used_at(&self, span: Span) -> Option<Location> {
        let (_, used) = self.text.places(span.start as usize);
        self.files.location(used?)
    }
}

/// Starts a call: checks the size of the file and loads it.
fn job<'a>(
    source: Source,
    definitions: Arc<Vec<Arc<files::File>>>,
    budget: &'a Budget,
) -> Result<(files::Job<'a>, tracked::Text), Error> {
    budget.check(Stage::Expanding)?;
    if source.text.len() > MAX_TEXT {
        let message = format!("The file is larger than {MAX_TEXT} bytes");
        return Err(Error::new(ErrorKind::TooLarge, Stage::Expanding, message));
    }
    let game = files::File { name: source.name.to_owned(), content: source.text.to_owned() };
    let files = files::Files { game: Arc::new(game), definitions };
    Ok((files::Job::new(files, budget), tracked::Text::from_file(0, source.text)))
}

#[cfg(test)]
mod tests;
