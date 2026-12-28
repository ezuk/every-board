//! Game text after each part has been matched to a construct of the language.

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use super::{Class, Constructor, Parameter};
use crate::text::Span;

/// One construct with its arguments.
#[derive(Clone, Debug, PartialEq)]
pub struct Call {
    /// The construct.
    pub class: &'static Class,
    /// Which of its constructors the arguments matched.
    pub constructor: &'static Constructor,
    /// One argument for each parameter of the constructor.
    pub args: Vec<Arg>,
    /// Where it is in the expanded text.
    pub span: Span,
    /// Which arguments have been read so far.
    read: Read,
}

/// Remembers which arguments of a [`Call`] have been read, one bit for each. Copies of a call share it.
#[derive(Clone, Debug, Default)]
struct Read(Arc<AtomicU32>);

impl Read {
    fn note(&self, index: usize) {
        self.0.fetch_or(1 << index, Ordering::Relaxed);
    }

    fn note_all(&self) {
        self.0.store(u32::MAX, Ordering::Relaxed);
    }

    fn has(&self, index: usize) -> bool {
        self.0.load(Ordering::Relaxed) & 1 << index != 0
    }
}

/// What has been read makes no difference to what a call says.
impl PartialEq for Read {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

/// One argument of a [`Call`].
#[derive(Clone, Debug, PartialEq)]
pub enum Arg {
    /// Left out by the author.
    Missing,
    /// Another construct.
    Call(Call),
    /// A list in braces.
    List(Vec<Arg>),
    /// One of a fixed set of words.
    Word(Word),
    /// Text in quotes.
    Text(String),
    /// A whole number.
    Int(i32),
    /// A number that may have a fraction.
    Float(f32),
    /// `true` or `false`.
    Bool(bool),
    /// Settings that this version reads past, such as those for Java's own computer players.
    Skipped,
}

/// One of a fixed set of words.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Word {
    /// Full Java name of the set.
    pub class: &'static str,
    /// The word itself.
    pub name: &'static str,
}

impl Word {
    /// Whether the word belongs to a set that many rules share, such as the kinds of site.
    fn is_general(&self) -> bool {
        self.class.starts_with("game.types.") || self.class.starts_with("game.util.")
    }
}

impl Call {
    /// A call with one argument for each parameter of `constructor`.
    pub fn new(
        class: &'static Class,
        constructor: &'static Constructor,
        args: Vec<Arg>,
        span: Span,
    ) -> Self {
        Self { class, constructor, args, span, read: Read::default() }
    }

    /// The argument given for the parameter called `name`, or [`Arg::Missing`].
    ///
    /// When two parameters share a name, only one of them can be given, and this finds it.
    pub fn arg(&self, name: &str) -> &Arg {
        self.find(|parameter| parameter.name == name)
    }

    /// The argument given for the parameter called `name` if that has a type whose name ends with
    /// `class`. This tells parameters that share a name apart.
    pub fn arg_of_type(&self, name: &str, class: &str) -> &Arg {
        self.find(|parameter| parameter.name == name && parameter.class.ends_with(class))
    }

    fn find(&self, wanted: impl Fn(&Parameter) -> bool) -> &Arg {
        let mut arguments = self.constructor.parameters.iter().zip(&self.args).enumerate();
        let found = arguments.find(|(_, (parameter, arg))| arg.is_given() && wanted(parameter));
        found.map_or(&Arg::Missing, |(index, (_, arg))| {
            self.read.note(index);
            arg
        })
    }

    /// Like [`arg`](Self::arg), without counting as reading it. This is for looking through a game
    /// without acting on what it says.
    pub fn peek(&self, name: &str) -> &Arg {
        let found = self.given().find(|(parameter, _)| parameter.name == name);
        found.map_or(&Arg::Missing, |(_, arg)| arg)
    }

    /// The arguments that the author gave, with their parameters. This does not count as reading
    /// them.
    pub fn given(&self) -> impl Iterator<Item = (&'static Parameter, &Arg)> {
        self.constructor.parameters.iter().zip(&self.args).filter(|(_, arg)| arg.is_given())
    }

    /// Counts the argument called `name` as read, with everything inside it.
    pub fn pass_over(&self, name: &str) {
        self.arg(name).visit(&mut |call| call.read.note_all());
    }

    /// The outermost arguments in this call that were given but never read, with the calls they
    /// belong to.
    pub fn unread(&self) -> Vec<(&Call, &'static str)> {
        let mut unread = vec![];
        for (index, (parameter, arg)) in
            self.constructor.parameters.iter().zip(&self.args).enumerate()
        {
            if matches!(arg, Arg::Missing | Arg::Skipped) {
                continue;
            }
            if !self.read.has(index) {
                unread.push((self, parameter.name));
            } else {
                arg.items()
                    .iter()
                    .filter_map(Arg::call)
                    .for_each(|call| unread.extend(call.unread()));
            }
        }
        unread
    }

    /// The name of the class, without its package.
    pub fn name(&self) -> &'static str {
        self.class.name.rsplit_once('.').map_or(self.class.name, |(_, name)| name)
    }

    /// The package of the class, such as `game.functions.ints.math`.
    pub fn package(&self) -> &'static str {
        self.class.name.rsplit_once('.').map_or("", |(package, _)| package)
    }

    /// The full name of the class without the `game` that most start with, such as
    /// `functions.ints.math.Add`.
    pub fn path(&self) -> &'static str {
        self.class.name.strip_prefix("game.").unwrap_or(self.class.name)
    }

    /// The words that say which rule of a group is meant, such as `Line` in `(is Line 3)`.
    pub fn words(&self) -> impl Iterator<Item = &'static str> {
        self.args.iter().enumerate().filter_map(|(index, arg)| match arg {
            Arg::Word(word) if !word.is_general() => {
                self.read.note(index);
                Some(word.name)
            }
            _ => None,
        })
    }

    /// The first of the [`words`](Self::words), or nothing.
    pub fn word(&self) -> &'static str {
        self.words().next().unwrap_or("")
    }

    /// Whether the constructor has a parameter called `name`, given or not.
    pub fn has_parameter(&self, name: &str) -> bool {
        self.constructor.parameters.iter().any(|parameter| parameter.name == name)
    }

    /// Visits this call and every call inside it, outermost first.
    pub fn visit<'a>(&'a self, see: &mut impl FnMut(&'a Call)) {
        see(self);
        for arg in &self.args {
            arg.visit(see);
        }
    }
}

impl Arg {
    /// Whether the author wrote it.
    pub fn is_given(&self) -> bool {
        !matches!(self, Self::Missing)
    }

    /// The items of a list, or the one argument that it is.
    pub(crate) fn items(&self) -> &[Arg] {
        match self {
            Self::List(items) => items,
            arg => std::slice::from_ref(arg),
        }
    }

    /// The construct, if it is one.
    pub fn call(&self) -> Option<&Call> {
        match self {
            Self::Call(call) => Some(call),
            _ => None,
        }
    }

    /// The constructs in a list, or the one construct that it is.
    pub fn calls(&self) -> impl Iterator<Item = &Call> {
        self.items().iter().filter_map(Self::call)
    }

    /// Visits every call in this argument, outermost first.
    pub fn visit<'a>(&'a self, see: &mut impl FnMut(&'a Call)) {
        match self {
            Self::Call(call) => call.visit(see),
            Self::List(items) => items.iter().for_each(|item| item.visit(see)),
            _ => {}
        }
    }
}
