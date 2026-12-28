//! The standard layout in which Java writes a tree of tokens: short clauses on one line, longer
//! ones with a line for each argument.

use super::MAX_LAYOUT;
use super::files::Job;
use super::scan::{self, find};
use super::tokens::{Kind, Token};
use super::tracked::Text;
use crate::error::Error;

/// Lines are broken to fit in this many UTF-16 units.
const LINE: usize = 78;
/// Spaces for each level of nesting.
const INDENT: usize = 4;

/// The text being written.
pub(super) struct Layout<'a> {
    job: &'a Job<'a>,
    /// What the tokens' ranges are part of.
    source: &'a Text,
    done: Text,
    /// The lines of the current tree.
    lines: Vec<Text>,
    /// Bytes in `lines`.
    waiting: usize,
}

impl<'a> Layout<'a> {
    pub(super) fn new(job: &'a Job, source: &'a Text) -> Self {
        Self { job, source, done: Text::default(), lines: vec![], waiting: 0 }
    }

    /// Writes one more tree, after an empty line if it is not the first.
    pub(super) fn add(&mut self, tree: &Token) -> Result<(), Error> {
        if self.done.len() > 0 {
            self.done.append_made("\n", self.source, tree.at);
        }
        self.token(tree, 0, false)?;
        self.waiting = 0;
        let mut lines = join_names(std::mem::take(&mut self.lines));
        lines.iter_mut().for_each(tighten_braces);
        for line in fill_lists(self.job, lines)? {
            self.done.append(&line, 0..line.len());
            self.done.append_made("\n", self.source, tree.at);
        }
        Ok(())
    }

    pub(super) fn finish(self) -> Text {
        self.done
    }

    fn made(&self, line: &mut Text, piece: &str, token: &Token) {
        line.append_made(piece, self.source, token.at);
    }

    fn indented(&self, depth: usize, token: &Token) -> Text {
        let mut line = Text::default();
        self.made(&mut line, &" ".repeat(INDENT * depth), token);
        line
    }

    fn push(&mut self, line: Text) -> Result<(), Error> {
        self.job.scan(line.len())?;
        self.waiting += line.len();
        if self.done.len() + self.waiting > MAX_LAYOUT {
            return Err(self.job.files.too_large(self.source, 0, "The game is too large"));
        }
        self.lines.push(line);
        Ok(())
    }

    /// Writes a token up to its arguments.
    fn head(&self, token: &Token, line: &mut Text) {
        if let Some(label) = &token.label {
            line.append(self.source, label.clone());
            self.made(line, ":", token);
        }
        match token.kind {
            Kind::Clause => self.made(line, "(", token),
            Kind::List => self.made(line, "{", token),
            Kind::Word | Kind::String => {}
        }
        let Some(name) = &token.name else { return };
        // A quote inside a string becomes an apostrophe.
        let mut from = name.start;
        while let Some(at) = find(&self.source.as_str()[..name.end], "\\\"", from) {
            line.append(self.source, from..at);
            line.append_made("'", self.source, at + 1);
            from = at + 2;
        }
        line.append(self.source, from..name.end);
    }

    fn close(&self, token: &Token, line: &mut Text) {
        match token.kind {
            Kind::Clause => self.made(line, ")", token),
            Kind::List => self.made(line, "}", token),
            Kind::Word | Kind::String => {}
        }
    }

    fn one_line(&self, token: &Token, line: &mut Text) {
        self.head(token, line);
        for arg in &token.args {
            self.made(line, " ", arg);
            self.one_line(arg, line);
        }
        if token.kind == Kind::List {
            self.made(line, " ", token);
        }
        self.close(token, line);
    }

    /// Writes a token on one line if it fits, else one argument to a line. The equipment and rules
    /// are always split, and so is what the equipment holds.
    fn token(&mut self, token: &Token, depth: usize, split: bool) -> Result<(), Error> {
        let mut line = self.indented(depth, token);
        let equipment = self.is_clause(token, "equipment");
        let special = equipment || self.is_clause(token, "rules");
        if INDENT * depth + token.width <= LINE && !split && !special {
            self.one_line(token, &mut line);
            return self.push(line);
        }
        self.head(token, &mut line);
        self.push(line)?;
        if matches!(token.kind, Kind::Word | Kind::String) {
            return Ok(());
        }
        for arg in &token.args {
            self.token(arg, depth + 1, equipment)?;
        }
        let mut line = self.indented(depth, token);
        self.close(token, &mut line);
        self.push(line)
    }

    /// Whether this is a clause with no label whose name starts with `word`.
    fn is_clause(&self, token: &Token, word: &str) -> bool {
        token.kind == Kind::Clause
            && token.label.is_none()
            && token.name.clone().is_some_and(|n| self.source.as_str()[n].starts_with(word))
    }
}

/// Joins two lines with a space between them.
fn join(line: &mut Text, next: &Text) {
    let kept = scan::trimmed(next.as_str());
    line.append_made(" ", next, kept.start);
    line.append(next, kept);
}

/// Puts the name of a game, match or piece on the same line as its keyword.
fn join_names(lines: Vec<Text>) -> Vec<Text> {
    let mut joined: Vec<Text> = Vec::with_capacity(lines.len());
    let mut rest = lines.into_iter().peekable();
    while let Some(mut line) = rest.next() {
        let named = ["(game", "(match", "(piece"].iter().any(|k| line.as_str().contains(k));
        let is_name = |next: &Text| next.as_str().trim_start().starts_with('"');
        if named && let Some(name) = rest.next_if(is_name) {
            join(&mut line, &name);
        }
        joined.push(line);
    }
    joined
}

/// Removes the padding inside the first `{ 1 2 }` or `{ "a" "b" }` of a line.
fn tighten_braces(line: &mut Text) {
    let numeric = |b: &u8| b.is_ascii_digit() || b"\".e-".contains(b);
    let (Some(open), Some(_)) = (find(line.as_str(), "{ ", 0), find(line.as_str(), " }", 0)) else {
        return;
    };
    if line.as_str().as_bytes().get(open + 2).is_some_and(numeric) {
        line.remove(open + 1..open + 2);
    }
    if let Some(close) = find(line.as_str(), " }", 0)
        && line.as_str().as_bytes()[..close].last().is_some_and(numeric)
    {
        line.remove(close..close + 1);
    }
}

/// Whether a line holds `wanted` and no other bracket.
fn only_bracket(line: &Text, wanted: u8) -> bool {
    let mut brackets = line.as_str().bytes().filter(|b| b"({[<)}]>".contains(b));
    brackets.next() == Some(wanted) && brackets.next().is_none()
}

/// Fills lines with the elements of lists that hold no clauses.
fn fill_lists(job: &Job, mut lines: Vec<Text>) -> Result<Vec<Text>, Error> {
    let width = |text: &str| text.encode_utf16().count();
    let mut filled: Vec<Text> = Vec::with_capacity(lines.len());
    let mut at = 0;
    while at < lines.len() {
        let in_equipment = filled.last().is_some_and(|l| l.as_str().contains("(equipment"));
        let is_list = only_bracket(&lines[at], b'{') && !in_equipment;
        filled.push(std::mem::take(&mut lines[at]));
        at += 1;
        if !is_list || !holds_no_clause(job, &lines[at..])? {
            continue;
        }
        // Java starts with the next line whatever it is, so an empty list swallows what follows it.
        let mut line = std::mem::take(&mut lines[at]);
        at += 1;
        while at < lines.len() && !only_bracket(&lines[at], b'}') {
            let next = std::mem::take(&mut lines[at]);
            if width(line.as_str()) + width(next.as_str().trim()) < LINE {
                join(&mut line, &next);
            } else {
                filled.push(std::mem::replace(&mut line, next));
            }
            at += 1;
        }
        filled.push(line);
    }
    Ok(filled)
}

/// Whether the list whose elements start here is closed before any clause comes.
fn holds_no_clause(job: &Job, lines: &[Text]) -> Result<bool, Error> {
    for line in lines {
        job.scan(line.len())?;
        if line.as_str().contains('(') {
            return Ok(false);
        }
        if only_bracket(line, b'}') {
            return Ok(true);
        }
    }
    Ok(false)
}
