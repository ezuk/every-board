//! Call trees as one line of text, in the form that `tools/oracle/CallTrees.java` writes.

use std::fmt::Write;

use ludii_core::language::{Arg, Call, Class, Constructor, Parameter, Word, table};
use ludii_core::text::Span;

const AI: &str = "metadata.ai.Ai";

/// Writes a call tree.
pub(crate) fn write(call: &Call) -> String {
    let mut out = String::new();
    write_call(call, &mut out);
    out
}

fn write_call(call: &Call, out: &mut String) {
    out.push('(');
    out.push_str(call.class.name);
    for (parameter, arg) in call.constructor.parameters.iter().zip(&call.args) {
        out.push(' ');
        if parameter.labelled && arg.is_given() {
            out.push_str(parameter.name);
            out.push(':');
        }
        write_arg(arg, parameter.class, out);
    }
    out.push(')');
}

fn write_arg(arg: &Arg, class: &str, out: &mut String) {
    // Writing to a string cannot fail.
    let _ = match arg {
        Arg::Missing => out.write_char('-'),
        Arg::Skipped => out.write_str("ai"),
        Arg::Word(word) => write!(out, "{}.{}", word.class, word.name),
        Arg::Int(value) => write!(out, "{}={value}", literal(&INTS, class)),
        Arg::Float(value) => write!(out, "{}={}", literal(&FLOATS, class), java_float(*value)),
        Arg::Bool(value) => write!(out, "{}={value}", literal(&BOOLS, class)),
        Arg::Text(text) => {
            write_text(text, out);
            Ok(())
        }
        Arg::Call(call) => {
            write_call(call, out);
            Ok(())
        }
        Arg::List(items) => {
            out.push('{');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push(' ');
                }
                write_arg(item, class, out);
            }
            out.write_char('}')
        }
    };
}

const INTS: [&str; 4] = [
    "game.functions.ints.IntConstant",
    "game.functions.dim.DimConstant",
    "java.lang.Integer",
    "int",
];
const FLOATS: [&str; 3] = ["game.functions.floats.FloatConstant", "java.lang.Float", "float"];
const BOOLS: [&str; 3] =
    ["game.functions.booleans.BooleanConstant", "java.lang.Boolean", "boolean"];

/// The class Java gives a plain value when the parameter has type `class`.
fn literal<const N: usize>(choices: &[&'static str; N], class: &str) -> &'static str {
    let fits = |name: &&str| *name == class || table().class(name).is_some_and(|c| c.fits(class));
    choices.iter().copied().find(|name| fits(name)).unwrap_or(choices[0])
}

/// A number as Java's `Float.toString` writes it.
fn java_float(value: f32) -> String {
    let size = value.abs();
    if value == 0.0 || (1e-3..1e7).contains(&size) || !value.is_finite() {
        return format!("{value:?}").replace("inf", "Infinity");
    }
    let text = format!("{value:E}");
    match text.split_once('E') {
        Some((digits, exponent)) if !digits.contains('.') => format!("{digits}.0E{exponent}"),
        _ => text,
    }
}

fn write_text(text: &str, out: &mut String) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c < ' ' => out.push_str(&format!("\\u{:04x}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
}

/// Reads a call tree back. Places in the text are not recorded in it, so every span is empty.
pub(crate) fn read(text: &str) -> Result<Call, String> {
    let mut reader = Reader { text, at: 0 };
    match reader.arg()? {
        Arg::Call(call) if reader.at == text.len() => Ok(call),
        _ => Err(reader.problem("expected one call")),
    }
}

struct Reader<'a> {
    text: &'a str,
    at: usize,
}

impl Reader<'_> {
    fn problem(&self, what: &str) -> String {
        let near: String = self.text[self.at..].chars().take(60).collect();
        format!("{what} at byte {}: {near}", self.at)
    }

    fn eat(&mut self, c: char) -> bool {
        let found = self.text[self.at..].starts_with(c);
        self.at += if found { c.len_utf8() } else { 0 };
        found
    }

    /// Reads up to a space, a closing bracket or an equals sign that follows a name.
    fn word(&mut self) -> &str {
        let rest = &self.text[self.at..];
        let length = rest.find([' ', ')', '}']).unwrap_or(rest.len());
        self.at += length;
        &rest[..length]
    }

    fn arg(&mut self) -> Result<Arg, String> {
        self.label();
        if self.eat('(') {
            return self.call().map(Arg::Call);
        }
        if self.eat('{') {
            let mut items = vec![];
            while !self.eat('}') {
                self.eat(' ');
                items.push(self.arg()?);
            }
            return Ok(Arg::List(items));
        }
        if self.eat('"') {
            return self.quoted();
        }
        let start = self.at;
        let word = self.word();
        let value = match word {
            "-" => Some(Arg::Missing),
            "ai" => Some(Arg::Skipped),
            _ => match word.split_once('=') {
                Some((class, value)) if INTS.contains(&class) => value.parse().ok().map(Arg::Int),
                Some((class, value)) if FLOATS.contains(&class) => {
                    value.parse().ok().map(Arg::Float)
                }
                Some((class, value)) if BOOLS.contains(&class) => value.parse().ok().map(Arg::Bool),
                _ => known_word(word).map(Arg::Word),
            },
        };
        value.ok_or_else(|| {
            self.at = start;
            self.problem("unknown value")
        })
    }

    /// Skips `name:` when it is there.
    fn label(&mut self) {
        let rest = &self.text[self.at..];
        let length = rest.find(|c: char| !c.is_alphanumeric()).unwrap_or(rest.len());
        if length > 0 && rest[length..].starts_with(':') {
            self.at += length + 1;
        }
    }

    fn call(&mut self) -> Result<Call, String> {
        let name = self.word().to_owned();
        let class = table().class(&name).ok_or_else(|| self.problem("unknown class before"))?;
        let mut args = vec![];
        while !self.eat(')') {
            if !self.eat(' ') {
                return Err(self.problem("expected a space"));
            }
            args.push(self.arg()?);
        }
        let mut constructors = class.constructors.iter().filter(|c| !c.hidden);
        let constructor = constructors
            .find(|constructor| accepts(constructor, &args))
            .ok_or_else(|| self.problem(&format!("no constructor of {name} fits, before")))?;
        Ok(Call::new(class, constructor, args, Span::default()))
    }

    fn quoted(&mut self) -> Result<Arg, String> {
        let mut text = String::new();
        let mut chars = self.text[self.at..].char_indices();
        while let Some((index, c)) = chars.next() {
            match c {
                '"' => {
                    self.at += index + 1;
                    return Ok(Arg::Text(text));
                }
                '\\' => match chars.next().map(|(_, c)| c) {
                    Some('n') => text.push('\n'),
                    Some('r') => text.push('\r'),
                    Some('t') => text.push('\t'),
                    Some('u') => {
                        let digits: String = chars.by_ref().take(4).map(|(_, c)| c).collect();
                        let code = u32::from_str_radix(&digits, 16).ok().and_then(char::from_u32);
                        text.extend(code);
                    }
                    Some(c) => text.push(c),
                    None => break,
                },
                c => text.push(c),
            }
        }
        Err(self.problem("text without an end"))
    }
}

/// Finds a word from its full Java name.
fn known_word(text: &str) -> Option<Word> {
    let (class, name) = text.rsplit_once('.')?;
    let mut letters = name.chars();
    let capital: String = letters.next()?.to_uppercase().chain(letters).collect();
    let words = table().words(&capital).iter().copied();
    words.into_iter().find(|word| word.class == class && word.name == name)
}

fn accepts(constructor: &Constructor, args: &[Arg]) -> bool {
    constructor.parameters.len() == args.len()
        && constructor.parameters.iter().zip(args).all(|(parameter, arg)| match arg {
            Arg::Missing => parameter.optional,
            arg => fits(arg, parameter, parameter.depth),
        })
}

fn fits(arg: &Arg, parameter: &Parameter, depth: usize) -> bool {
    let class = parameter.class;
    let plain = |choices: &[&str]| {
        choices.iter().any(|name| {
            *name == class || table().class(name).is_some_and(|c: &Class| c.fits(class))
        })
    };
    match arg {
        Arg::List(items) => depth > 0 && items.iter().all(|item| fits(item, parameter, depth - 1)),
        _ if depth > 0 => false,
        Arg::Missing => true,
        Arg::Call(call) => call.class.fits(class),
        Arg::Word(word) => {
            word.class == class || table().class(word.class).is_some_and(|c| c.fits(class))
        }
        Arg::Text(_) => class == "java.lang.String",
        Arg::Int(_) => plain(&INTS),
        Arg::Float(_) => plain(&FLOATS),
        Arg::Bool(_) => plain(&BOOLS),
        Arg::Skipped => class == AI,
    }
}
