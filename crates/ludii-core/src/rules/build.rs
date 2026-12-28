//! Turns matched text into rules.

use std::cell::RefCell;
use std::sync::Arc;

use super::Probes;
use super::kept::is_listed;
use crate::equipment::{Component, Container, Equipment};
use crate::error::{Error, ErrorKind, Location, Stage};
use crate::language::{Arg, Call};
use crate::site::SiteType;
use crate::text::Span;

pub(crate) type Result<T> = std::result::Result<T, Error>;

/// Something that an argument can be turned into.
pub(crate) trait Build: Sized {
    /// Builds it from an argument.
    fn build(arg: &Arg, b: &Builder<'_>) -> Result<Self>;
}

/// What rules may need to know while they are being built.
pub(crate) struct Builder<'a> {
    /// Finds a place in the author's files.
    pub(crate) locate: &'a dyn Fn(Span) -> Option<Location>,
    /// The kind of site that is meant when the author does not say.
    pub(crate) default_site: SiteType,
    /// Whether Java prepares these rules for the game before it is played. It forgets some
    /// arguments. The rules in there do not know the usual kind of site and find no pieces by name.
    pub(crate) prepared: bool,
    /// Whether these rules give a list of sites that Java keeps if it can never change.
    pub(crate) listed: bool,
    /// Whether a rule of a piece or region can leave something behind.
    pub(crate) traces: bool,
    /// How many players there are.
    pub(crate) players: i32,
    /// What there is to play with.
    pub(crate) equipment: &'a Equipment,
    /// The texts that players can propose and vote on. Their order gives their numbers.
    pub(crate) proposals: &'a RefCell<Vec<Arc<str>>>,
    /// The counters of the rules, for authors.
    pub(crate) probes: &'a Probes,
}

/// The arguments of one call.
#[derive(Clone, Copy)]
pub(crate) struct Args<'a> {
    call: &'a Call,
    b: &'a Builder<'a>,
}

impl<'a> Builder<'a> {
    /// The arguments of `call`, by name.
    pub(crate) fn args(&'a self, call: &'a Call) -> Args<'a> {
        Args { call, b: self }
    }

    /// The components that a rule names. Java looks them up while it prepares the rule.
    pub(crate) fn components_where(&self, test: impl Fn(&Component) -> bool) -> Vec<i32> {
        self.equipment.components_where(|component| self.prepared && test(component))
    }

    /// The number and contents of the container called `name`.
    pub(crate) fn container(&self, name: &str, call: &Call) -> Result<(usize, &'a Container)> {
        let found = self.equipment.container_named(name);
        found.ok_or_else(|| self.no_container(name, call))
    }

    /// The error for a name that no container has.
    pub(crate) fn no_container(&self, name: &str, call: &Call) -> Error {
        self.invalid(call, format!("There is no board or hand called \"{name}\""))
    }

    /// The number of a text that players can propose or vote on.
    pub(crate) fn proposal(&self, text: &Arc<str>) -> i32 {
        let mut proposals = self.proposals.borrow_mut();
        let known = proposals.iter().position(|known| known == text);
        let index = known.unwrap_or_else(|| {
            proposals.push(text.clone());
            proposals.len() - 1
        });
        index as i32
    }

    /// The error for a construct that this version leaves out.
    pub(crate) fn unsupported(&self, call: &Call) -> Error {
        let feature = feature(call);
        let message = format!("This version does not support {feature}");
        let kind = ErrorKind::Unsupported { feature };
        Error::new(kind, Stage::Building, message).at((self.locate)(call.span))
    }

    /// The error for an argument that no rule has read, so that it is never left out in silence.
    pub(crate) fn unread(&self, call: &Call, name: &str) -> Error {
        let feature = format!("{name} in {}", feature(call));
        let message = format!("This version does not support {feature}");
        let kind = ErrorKind::Unsupported { feature };
        Error::new(kind, Stage::Building, message).at((self.locate)(call.span))
    }

    /// The error for a call that has the right form but makes no sense.
    pub(crate) fn invalid(&self, call: &Call, message: impl Into<String>) -> Error {
        Error::new(ErrorKind::Invalid, Stage::Building, message).at((self.locate)(call.span))
    }

    /// The error for an argument of the wrong type. The matcher prevents this, so it means that a
    /// rule reads its arguments wrongly.
    pub(crate) fn unexpected(&self, arg: &Arg, wanted: &str) -> Error {
        let found = match arg {
            Arg::Call(call) => return self.invalid(call, format!("Expected {wanted} here")),
            Arg::Missing => "nothing".to_owned(),
            Arg::Skipped => "skipped text".to_owned(),
            Arg::List(_) => "a list".to_owned(),
            Arg::Word(word) => word.name.to_owned(),
            Arg::Text(text) => format!("\"{text}\""),
            Arg::Int(value) => value.to_string(),
            Arg::Float(value) => value.to_string(),
            Arg::Bool(value) => value.to_string(),
        };
        let message = format!("Expected {wanted} instead of {found}");
        Error::new(ErrorKind::Invalid, Stage::Building, message)
    }
}

/// A name for a construct as an author would write it, such as `(count Pips)`.
fn feature(call: &Call) -> String {
    let word = call.args.iter().find_map(|arg| match arg {
        Arg::Word(word) if word.class.starts_with(call.package()) => Some(word.name),
        _ => None,
    });
    let mut letters = call.name().chars();
    let first = letters.next().map(|c| c.to_ascii_lowercase());
    let name: String = first.into_iter().chain(letters).collect();
    match word {
        Some(word) => format!("({name} {word})"),
        None => format!("({name})"),
    }
}

impl<'a> Args<'a> {
    /// The argument called `name`, or [`Arg::Missing`]. A name that the construct never has is a mistake
    /// in the rule that asks.
    fn arg(self, name: &str) -> &'a Arg {
        let call = self.call;
        debug_assert!(call.class.has_parameter(name), "{} never takes {name}", call.class.name);
        call.arg(name)
    }

    /// Builds the argument called `name`.
    pub(crate) fn get<T: Build>(self, name: &str) -> Result<T> {
        self.build(name, self.b)
    }

    fn build<T: Build>(self, name: &str, b: &Builder<'_>) -> Result<T> {
        let arg = self.arg(name);
        let listed = is_listed(self.call, name, b.listed);
        T::build(arg, &Builder { listed, ..*b }).map_err(|error| match arg {
            // Java only finds out while it plays, if it ever asks this rule.
            Arg::Missing => self.needs(name),
            _ => error.at((b.locate)(self.call.span)),
        })
    }

    /// The error for an argument that has to be given.
    pub(crate) fn needs(self, name: &str) -> Error {
        self.b.invalid(self.call, format!("{} needs the argument '{name}'", feature(self.call)))
    }

    /// Builds the argument called `name`, which Java does not prepare.
    pub(crate) fn unprepared<T: Build>(self, name: &str) -> Result<T> {
        self.build(name, &Builder { prepared: false, ..*self.b })
    }

    /// [`Args::unprepared`], or what the rule means without the argument.
    pub(crate) fn unprepared_or<T: Build>(self, name: &str, usual: T) -> Result<T> {
        Ok(self.unprepared::<Option<T>>(name)?.unwrap_or(usual))
    }

    /// The arguments of the call that was given as the argument called `name`.
    pub(crate) fn call(self, name: &str) -> Result<Args<'a>> {
        let arg = self.arg(name);
        let call = arg.call().ok_or_else(|| self.b.unexpected(arg, "something in brackets"))?;
        Ok(self.b.args(call))
    }

    /// The calls in a list that can also be given as one call under another name.
    pub(crate) fn calls(self, one: &str, several: &str) -> Result<Vec<&'a Call>> {
        let items = match (self.arg(one), self.arg(several)) {
            (Arg::Missing, Arg::List(items)) => items.as_slice(),
            (item, _) => std::slice::from_ref(item),
        };
        let wrong = |item| self.b.unexpected(item, "something in brackets");
        items.iter().map(|item| item.call().ok_or_else(|| wrong(item))).collect()
    }

    /// The word given as the argument called `name`.
    pub(crate) fn call_word(self, name: &str) -> Result<&'static str> {
        match self.call.arg(name) {
            Arg::Word(word) => Ok(word.name),
            arg => Err(self.b.unexpected(arg, "a word")),
        }
    }

    /// The arguments of every call in the list called `name`. A list that was left out is empty.
    pub(crate) fn each(self, name: &str) -> Result<Vec<Args<'a>>> {
        let items = match self.call.arg(name) {
            Arg::Missing => &[],
            Arg::List(items) => items.as_slice(),
            arg => return Err(self.b.unexpected(arg, "a list")),
        };
        let wrong = |item| self.b.unexpected(item, "something in brackets");
        let args = |item: &'a Arg| Ok(self.b.args(item.call().ok_or_else(|| wrong(item))?));
        items.iter().map(args).collect()
    }

    /// Builds the argument called `name`, or uses `usual` if it was left out.
    pub(crate) fn or<T: Build>(self, name: &str, usual: T) -> Result<T> {
        Ok(self.get::<Option<T>>(name)?.unwrap_or(usual))
    }

    /// Builds whichever of these arguments was given. They exclude each other.
    pub(crate) fn any<T: Build>(self, names: &[&str]) -> Result<Option<T>> {
        let given = names.iter().find(|name| self.has(name));
        given.map(|name| self.get(name)).transpose()
    }

    /// Builds the one of these arguments that was given.
    pub(crate) fn one_of<T: Build>(self, names: &[&str]) -> Result<T> {
        let given = names.iter().find(|name| self.has(name)).or(names.first());
        self.get(given.copied().unwrap_or_default())
    }

    /// The kind of site called `name`, or the usual kind of the board.
    pub(crate) fn kind(self, name: &str) -> Result<SiteType> {
        self.or(name, self.b.default_site)
    }

    /// The kind of site called `name`. Java knows the usual one only in rules that it prepares.
    pub(crate) fn kind_if_known(self, name: &str) -> Result<Option<SiteType>> {
        let given: Option<SiteType> = self.get(name)?;
        Ok(given.or(self.b.prepared.then_some(self.b.default_site)))
    }

    /// The kind of site called `name` of a rule that reads what is there. Java reads cells if it does
    /// not know the kind.
    pub(crate) fn kind_to_read(self, name: &str) -> Result<SiteType> {
        Ok(self.kind_if_known(name)?.unwrap_or(SiteType::Cell))
    }

    /// A list that can also be given as one item under another name.
    pub(crate) fn list<T: Build>(self, one: &str, several: &str) -> Result<Vec<T>> {
        match self.get(one)? {
            Some(item) => Ok(vec![item]),
            None => self.get(several),
        }
    }

    /// Whether the rule has an argument called `name`, given or not.
    pub(crate) fn takes(self, name: &str) -> bool {
        self.call.has_parameter(name)
    }

    /// Whether the argument called `name` was given. This does not count as reading it.
    pub(crate) fn has(self, name: &str) -> bool {
        let call = self.call;
        debug_assert!(call.class.has_parameter(name), "{} never takes {name}", call.class.name);
        *call.peek(name) != Arg::Missing
    }

    /// Reads past arguments that Java ignores too, or that something else deals with.
    pub(crate) fn pass_over(self, names: &[&str]) {
        names.iter().for_each(|name| self.call.pass_over(name));
    }
}

impl<T: Build> Build for Option<T> {
    fn build(arg: &Arg, b: &Builder<'_>) -> Result<Self> {
        match arg {
            Arg::Missing => Ok(None),
            arg => T::build(arg, b).map(Some),
        }
    }
}

impl<T: Build> Build for Box<T> {
    fn build(arg: &Arg, b: &Builder<'_>) -> Result<Self> {
        T::build(arg, b).map(Self::new)
    }
}

/// A list that was left out is empty.
impl<T: Build> Build for Vec<T> {
    fn build(arg: &Arg, b: &Builder<'_>) -> Result<Self> {
        match arg {
            Arg::Missing => Ok(vec![]),
            Arg::List(items) => items.iter().map(|item| T::build(item, b)).collect(),
            arg => Err(b.unexpected(arg, "a list")),
        }
    }
}

impl Build for Arc<str> {
    fn build(arg: &Arg, b: &Builder<'_>) -> Result<Self> {
        match arg {
            Arg::Text(text) => Ok(text.as_str().into()),
            arg => Err(b.unexpected(arg, "text in quotes")),
        }
    }
}

impl Build for i32 {
    fn build(arg: &Arg, b: &Builder<'_>) -> Result<Self> {
        match arg {
            Arg::Int(value) => Ok(*value),
            arg => Err(b.unexpected(arg, "a whole number")),
        }
    }
}

impl Build for f32 {
    fn build(arg: &Arg, b: &Builder<'_>) -> Result<Self> {
        match arg {
            Arg::Float(value) => Ok(*value),
            arg => Err(b.unexpected(arg, "a number")),
        }
    }
}

impl Build for bool {
    fn build(arg: &Arg, b: &Builder<'_>) -> Result<Self> {
        match arg {
            Arg::Bool(value) => Ok(*value),
            arg => Err(b.unexpected(arg, "true or false")),
        }
    }
}
