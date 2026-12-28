//! Writes out what a rule of the language takes.

use std::collections::BTreeSet;
use std::fmt;

use ludii_core::language::{Class, Constructor, Kind, Parameter, keyword, table};
use ludii_core::spelling::nearest;
use serde::Serialize;

/// Everything that can be written after an opening bracket with one name.
#[derive(Clone, Debug, Serialize)]
pub struct Rule {
    /// The name, such as `count`.
    pub name: String,
    /// What it can mean. The place where it is written decides which.
    pub meanings: Vec<Meaning>,
}

/// One meaning of a name.
#[derive(Clone, Debug, Serialize)]
pub struct Meaning {
    /// What it can be used as, such as "a number".
    pub gives: Vec<String>,
    /// Its forms.
    pub forms: Vec<String>,
}

/// Looks a name up. If nothing has it, this is the closest name that exists.
pub fn rule(name: &str) -> Result<Rule, Option<String>> {
    let name = name.trim_matches(['(', ')']);
    let upper = {
        let mut letters = name.chars();
        let first = letters.next().map(|letter| letter.to_ascii_uppercase());
        first.into_iter().chain(letters).collect::<String>()
    };
    let meanings: Vec<Meaning> = table()
        .constructs(&upper)
        .map(|class| Meaning {
            gives: gives(class),
            forms: shown(class).map(|constructor| form(class, constructor)).collect(),
        })
        .filter(|meaning| !meaning.forms.is_empty())
        .collect();
    if meanings.is_empty() {
        return Err(nearest(name, table().names()).map(keyword));
    }
    Ok(Rule { name: name.to_owned(), meanings })
}

/// A set of words such as the directions, one of which was looked up.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Words {
    /// The word that was looked up.
    pub word: String,
    /// All words of the set.
    pub words: Vec<String>,
    /// The rules that take one of them.
    pub used_by: Vec<String>,
}

/// Looks up a bare word, such as `Forward`. It can belong to several sets.
pub fn words(word: &str) -> Vec<Words> {
    let sets = table().words(word).iter().map(|found| {
        let fills = table().class(found.class).map_or(&[][..], |class| &class.fills);
        let takes = |c: &&Constructor| {
            let mut parameters = c.parameters.iter();
            parameters.any(|p| p.class == found.class || fills.contains(&p.class))
        };
        let classes = table().classes().iter().filter(|class| !class.hidden);
        let used = classes.filter(|class| shown(class).any(|c| takes(&c)));
        let name = |class: &Class| keyword(class.name.rsplit('.').next().unwrap_or(class.name));
        let used_by: BTreeSet<String> = used.map(name).collect();
        let words = table().words_of(found.class).into_iter().map(str::to_owned).collect();
        Words { word: word.to_owned(), words, used_by: used_by.into_iter().collect() }
    });
    sets.filter(|set| !set.used_by.is_empty()).collect()
}

impl fmt::Display for Words {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let used: Vec<String> = self.used_by.iter().map(|name| format!("({name} ...)")).collect();
        writeln!(f, "{} is one of the words {}", self.word, self.words.join(", "))?;
        writeln!(f, "  taken by {}", used.join(", "))
    }
}

fn shown(class: &'static Class) -> impl Iterator<Item = &'static Constructor> {
    class.constructors.iter().filter(|constructor| !constructor.hidden)
}

/// What a rule can be used as, in words.
fn gives(class: &Class) -> Vec<String> {
    let mut gives = vec![];
    for name in &class.fills {
        let parameter = Parameter {
            name: "",
            class: name,
            depth: 0,
            labelled: false,
            optional: false,
            group: None,
        };
        let words = parameter.describe();
        let is_kind = table().class(name).is_some_and(|class| class.kind != Kind::Concrete);
        if is_kind && !words.starts_with("a kind of") && !gives.contains(&words) {
            gives.push(words);
        }
    }
    gives
}

/// One form of a rule: what has to be given in `<...>`, and what can be left out in `[...]`.
pub fn form(class: &Class, constructor: &Constructor) -> String {
    let name = class.name.rsplit('.').next().unwrap_or(class.name);
    let mut text = format!("({}", keyword(name));
    for parameter in &constructor.parameters {
        let (mut what, written) = (parameter.describe(), keyword(parameter.name));
        if !parameter.labelled {
            // The name of an argument that is written without it still says what it is for.
            what.push_str(&format!(" ({written})"));
        }
        let written = match (parameter.labelled, parameter.optional) {
            (true, true) => format!("[{written}:<{what}>]"),
            (true, false) => format!("{written}:<{what}>"),
            (false, true) => format!("[<{what}>]"),
            (false, false) => format!("<{what}>"),
        };
        text.push(' ');
        text.push_str(&written);
    }
    text.push(')');
    text
}

impl fmt::Display for Rule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, meaning) in self.meanings.iter().enumerate() {
            if index > 0 {
                writeln!(f)?;
            }
            match meaning.gives.as_slice() {
                [] => writeln!(f, "{}", self.name)?,
                gives => writeln!(f, "{} as {}", self.name, gives.join(", "))?,
            }
            meaning.forms.iter().try_for_each(|form| writeln!(f, "  {form}"))?;
        }
        Ok(())
    }
}
