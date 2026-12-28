//! Every construct of the language with its arguments, as Java's compiler sees them.
//!
//! The data comes from the Java source. `tools/oracle/LanguageTable.java` writes it, and the comment at
//! the top of `data/language.txt` describes the format. Names are full Java class names.

use std::collections::HashMap;
use std::fmt;
use std::sync::LazyLock;

use super::Word;
use super::names::describe;

/// The constructs of the language and the words that name them.
#[derive(Debug, Default)]
pub struct Table {
    classes: Vec<Class>,
    by_name: HashMap<&'static str, usize>,
    symbols: HashMap<&'static str, Vec<&'static str>>,
    words: HashMap<&'static str, Vec<Word>>,
    constants: HashMap<&'static str, i32>,
}

/// One construct, or one type that an argument can have.
#[derive(PartialEq, Eq)]
pub struct Class {
    /// Full Java name.
    pub name: &'static str,
    /// What sort of class it is.
    pub kind: Kind,
    /// Whether the author is kept from naming it directly.
    pub hidden: bool,
    /// Types of argument it can stand for, itself included.
    pub fills: Vec<&'static str>,
    /// Ways to build it, in the order to try them.
    pub constructors: Vec<Constructor>,
}

/// What sort of class it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// It can be built.
    Concrete,
    /// Only the types that fill it can be built.
    Abstract,
    /// A fixed set of words.
    Words,
}

/// One way to build a construct.
#[derive(Debug, PartialEq, Eq)]
pub struct Constructor {
    /// Whether the author is kept from using it.
    pub hidden: bool,
    /// Arguments, in order.
    pub parameters: Vec<Parameter>,
    /// Conditions on the arguments. If one fails, the next constructor is tried.
    pub checks: Vec<Check>,
}

/// One argument of a constructor.
#[derive(Debug, PartialEq, Eq)]
pub struct Parameter {
    /// Its name. When `labelled`, also the label that the author has to write.
    pub name: &'static str,
    /// Its type, without array brackets.
    pub class: &'static str,
    /// How many lists it is nested in.
    pub depth: usize,
    /// Whether the author has to write `name:` before it.
    pub labelled: bool,
    /// Whether it may be left out.
    pub optional: bool,
    /// The group of alternatives it belongs to. Neighbours with the same number exclude each other.
    pub group: Option<usize>,
}

/// A condition on the arguments of a constructor.
#[derive(Debug, PartialEq, Eq)]
pub enum Check {
    /// Exactly one of the named arguments is given.
    ExactlyOne(Vec<&'static str>),
    /// No more than one of the named arguments is given.
    AtMostOne(Vec<&'static str>),
    /// One or more of the named arguments are given.
    AtLeastOne(Vec<&'static str>),
    /// This constructor can never be used.
    Never,
    /// A condition that needs its own code, given as its place in the Java source.
    Other(&'static str),
}

/// The language table. It is read on first use.
pub fn table() -> &'static Table {
    static TABLE: LazyLock<Table> =
        LazyLock::new(|| Table::read(include_str!("../../data/language.txt")));
    &TABLE
}

impl Table {
    /// The class with this full Java name.
    pub fn class(&self, name: &str) -> Option<&Class> {
        self.by_name.get(name).map(|&index| &self.classes[index])
    }

    /// All classes.
    pub fn classes(&self) -> &[Class] {
        &self.classes
    }

    /// What `(name ...)` can mean, in the order to try. `name` starts with a capital.
    pub fn constructs(&self, name: &str) -> impl Iterator<Item = &Class> + use<'_> {
        self.symbols.get(name).into_iter().flatten().filter_map(|class| self.class(class))
    }

    /// What a bare word can mean, in the order to try. `name` starts with a capital.
    pub fn words(&self, name: &str) -> &[Word] {
        self.words.get(name).map_or(&[], Vec::as_slice)
    }

    /// The words in one set, by its full Java name.
    pub fn words_of(&self, class: &str) -> Vec<&'static str> {
        let words = self.words.values().flatten().filter(|word| word.class == class);
        let mut names: Vec<_> = words.map(|word| word.name).collect();
        names.sort_unstable();
        names
    }

    /// Every name that can follow an opening bracket, with a capital, in no particular order.
    pub fn names(&self) -> impl Iterator<Item = &'static str> {
        self.symbols.keys().copied()
    }

    /// Every bare word with each thing it can mean, in no particular order.
    pub fn all_words(&self) -> impl Iterator<Item = (&'static str, Word)> {
        self.words.iter().flat_map(|(name, words)| words.iter().map(|word| (*name, *word)))
    }

    /// The value of a named number, such as `Infinity`.
    pub fn constant(&self, name: &str) -> Option<i32> {
        self.constants.get(name).copied()
    }

    fn read(data: &'static str) -> Self {
        let mut table = Self::default();
        for line in data.lines().filter(|line| !line.starts_with('#')) {
            let mut fields = line.split('\t');
            let mut field = || fields.next().unwrap_or_default();
            match field() {
                "constant" => {
                    let name = field();
                    table.constants.extend(field().parse().ok().map(|value| (name, value)));
                }
                "symbol" => {
                    table.symbols.insert(field(), list(field()));
                }
                "terminal" => {
                    let name = field();
                    let words = list(field()).into_iter().filter_map(|word| {
                        let (class, name) = word.rsplit_once('.')?;
                        Some(Word { class, name })
                    });
                    table.words.insert(name, words.collect());
                }
                "class" => {
                    let (name, flags, fills) = (field(), list(field()), list(field()));
                    let kind = match () {
                        () if flags.contains(&"enum") => Kind::Words,
                        () if flags.contains(&"abstract") => Kind::Abstract,
                        () => Kind::Concrete,
                    };
                    let hidden = flags.contains(&"hidden");
                    table.by_name.insert(name, table.classes.len());
                    table.classes.push(Class { name, kind, hidden, fills, constructors: vec![] });
                }
                "exec" => {
                    let (_, hidden, parameters) = (field(), field() == "hidden", field());
                    let parameters = Parameter::read_all(parameters);
                    let constructor = Constructor { hidden, parameters, checks: vec![] };
                    if let Some(class) = table.classes.last_mut() {
                        class.constructors.push(constructor);
                    }
                }
                "check" => {
                    let check = match (field(), field()) {
                        ("exactly-one", names) => Check::ExactlyOne(list(names)),
                        ("at-most-one", names) => Check::AtMostOne(list(names)),
                        ("at-least-one", names) => Check::AtLeastOne(list(names)),
                        ("never", _) => Check::Never,
                        (_, place) => Check::Other(place),
                    };
                    let constructors = table.classes.last_mut().map(|c| &mut c.constructors);
                    if let Some(constructor) = constructors.and_then(|c| c.last_mut()) {
                        constructor.checks.push(check);
                    }
                }
                _ => {}
            }
        }
        table
    }
}

impl Parameter {
    /// What an author writes for it, in words.
    pub fn describe(&self) -> String {
        describe(self.wanted())
    }
}

impl Class {
    /// Whether any of its constructors has a parameter called `name`.
    pub fn has_parameter(&self, name: &str) -> bool {
        let mut parameters = self.constructors.iter().flat_map(|c| &c.parameters);
        parameters.any(|parameter| parameter.name == name)
    }

    /// Whether it can stand for an argument of type `class`.
    pub fn fits(&self, class: &str) -> bool {
        self.fills.contains(&class)
    }
}

impl fmt::Debug for Class {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name)
    }
}

impl Parameter {
    fn read_all(text: &'static str) -> Vec<Self> {
        let mut parameters: Vec<Self> = text.split('|').filter_map(Self::read).collect();
        // A group is a run of neighbours with the same flag, so each run gets a number of its own.
        let (mut before, mut runs) = (None, 0);
        for parameter in &mut parameters {
            if parameter.group != before {
                before = parameter.group;
                runs += 1;
            }
            parameter.group = parameter.group.map(|_| runs);
        }
        parameters
    }

    fn read(text: &'static str) -> Option<Self> {
        let mut parts = text.split(';');
        let (name, class, flags) = (parts.next()?, parts.next()?, parts.next()?);
        let element = class.trim_end_matches("[]");
        Some(Self {
            name,
            class: element,
            depth: (class.len() - element.len()) / 2,
            labelled: flags.contains('n'),
            optional: flags.contains(['o', 'a', 'b']),
            // The flag itself, until `read_all` numbers the runs.
            group: flags.find(['a', 'b']).map(|at| usize::from(flags.as_bytes()[at])),
        })
    }
}

fn list(text: &'static str) -> Vec<&'static str> {
    text.split(',').collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_every_line() {
        let data = include_str!("../../data/language.txt");
        let count = |kind| data.lines().filter(|l| l.split('\t').next() == Some(kind)).count();
        let table = table();
        let constructors = || table.classes.iter().flat_map(|class| &class.constructors);
        assert_eq!(table.classes.len(), count("class"));
        assert_eq!(table.by_name.len(), count("class"));
        assert_eq!(table.symbols.len(), count("symbol"));
        assert_eq!(table.words.len(), count("terminal"));
        assert_eq!(table.constants.len(), count("constant"));
        assert_eq!(constructors().count(), count("exec"));
        assert_eq!(constructors().map(|c| c.checks.len()).sum::<usize>(), count("check"));
    }

    #[test]
    fn names_refer_to_known_classes() {
        let table = table();
        for name in table.symbols.values().flatten() {
            assert!(table.class(name).is_some(), "{name}");
        }
        for class in &table.classes {
            for parameter in class.constructors.iter().flat_map(|c| &c.parameters) {
                let known = table.class(parameter.class).is_some();
                assert!(known || !parameter.class.contains('.'), "{class:?}: {parameter:?}");
            }
        }
    }

    #[test]
    fn looks_up_constructs_and_words() {
        let table = table();
        let abs: Vec<_> = table.constructs("Abs").map(|class| class.name).collect();
        let [dim, float, int] =
            ["dim", "floats", "ints"].map(|t| format!("game.functions.{t}.math.Abs"));
        assert_eq!(abs, [dim, float, int]);
        assert_eq!(table.words("P1"), [Word { class: "game.types.play.RoleType", name: "P1" }]);
        assert_eq!(table.constant("Infinity"), Some(1_000_000_000));
        assert_eq!(table.constructs("Nonsense").count(), 0);
    }
}
