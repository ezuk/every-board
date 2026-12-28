//! The choices an author offers: option headings with their items, and rulesets.

use super::files::Job;
use super::options;
use super::rulesets::{self, Ruleset};
use super::tracked::Text;
use super::{Source, balance, job, rewrite};
use crate::budget::Budget;
use crate::error::Error;

/// Everything a player can choose before a game starts.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Menu {
    /// One entry for each `(option ...)` block, in the order of the file.
    pub options: Vec<OptionGroup>,
    /// The named sets of choices, in the order of the file. [`Selection::ruleset`] counts in this
    /// list.
    ///
    /// [`Selection::ruleset`]: super::Selection::ruleset
    pub rulesets: Vec<MenuRuleset>,
    /// The ruleset that the default choices amount to, if any.
    pub default_ruleset: Option<usize>,
}

/// One heading with its alternatives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OptionGroup {
    /// Such as `Board Size`.
    pub heading: String,
    /// The alternatives, in the order of the file.
    pub items: Vec<OptionItem>,
    /// Which item applies when nothing is selected.
    pub default: usize,
}

/// One alternative.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OptionItem {
    /// `Heading/Item`, which is what a selection holds.
    pub id: String,
    /// The item's own name.
    pub label: String,
    /// What the author says about it.
    pub description: String,
    /// The number of asterisks: how strongly the author recommends it.
    pub recommendation: u32,
}

/// A named set of choices.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuRuleset {
    /// Such as `Ruleset/Murray (Described)`. Empty if the author's text cannot be read.
    pub name: String,
    /// The option items it selects. Empty for a ruleset that the author has not filled in, which
    /// apps should not offer.
    pub options: Vec<String>,
}

/// Reads the menu from text without comments.
pub(super) fn read_menu(job: &Job, mut text: Text) -> Result<Menu, Error> {
    let categories = options::extract(job, &mut text)?;
    let chosen = options::choose(job, &categories, &[], &[])?;
    options::apply(job, &mut text, &categories, &chosen)?;
    let rulesets = rulesets::extract(job, &mut text)?;
    let default_ruleset = rulesets::matching(&rulesets, &options::ids(&categories, &chosen));
    let item = |item: options::Item| OptionItem {
        id: item.id,
        label: item.label,
        description: item.description,
        recommendation: item.priority,
    };
    let group = |(category, default): (options::Category, usize)| OptionGroup {
        heading: category.heading,
        items: category.items.into_iter().map(item).collect(),
        default,
    };
    let ruleset = |r: Ruleset| MenuRuleset { name: r.name.unwrap_or_default(), options: r.options };
    Ok(Menu {
        options: categories.into_iter().zip(chosen).map(group).collect(),
        rulesets: rulesets.into_iter().map(ruleset).collect(),
        default_ruleset,
    })
}

/// What the author of `source` offers. Needs no selection and no definitions.
pub fn menu(source: Source, budget: &Budget) -> Result<Menu, Error> {
    let (job, text) = job(source, Default::default(), budget)?;
    let bare = rewrite::remove_comments(&job, &text)?;
    read_menu(&job, bare.clone()).map_err(|error| balance::or_bracket(&job, &bare, error))
}
