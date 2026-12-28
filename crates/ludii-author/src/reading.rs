//! Reads a file and finds every mistake that can be found in one go.

use std::cell::RefCell;
use std::fmt;
use std::ops::Range;

use ludii_app::chance::Dice;
use ludii_app::load::{self, Loaded, Origin};
use ludii_core::budget::Budget;
use ludii_core::equipment::Equipment;
use ludii_core::error::{Error, ErrorKind, Location, Stage};
use ludii_core::game::{Game, Match};
use ludii_core::language::{self, Call, Problem};
use ludii_core::text::{self, Expanded, ExpandedText, Library, Selection, Source, Span, Use};
use serde::Serialize;

use crate::forms;
use crate::synonyms;

/// How serious something is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    /// The game cannot be played because of it.
    Error,
    /// It can be played, but probably not as meant.
    Warning,
}

/// Something that is wrong with a file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Finding {
    /// How serious it is.
    pub level: Level,
    /// The file, if it is not the author's own but one with ready-made definitions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// Its line, counted from 1, or 0 if it is about the file as a whole.
    pub line: u32,
    /// Its column in that line, counted from 1.
    pub column: u32,
    /// The text that it is about, shortened to one line.
    pub text: String,
    /// What is wrong, and what was expected.
    pub message: String,
    /// What to write instead, if the author probably meant something else.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instead: Option<String>,
    /// The line of the author's file that asked for the definition in which it is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub used_in_line: Option<u32>,
    /// The forms of the rule that came closest to what is written.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub forms: Vec<String>,
    /// More that helps to put it right.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub hints: Vec<String>,
}

/// A file that could be read, with what is needed to play it.
#[derive(Debug)]
pub struct Read {
    /// The game, ready to be played.
    pub loaded: Loaded,
    /// The text with every definition and option filled in.
    pub text: Expanded,
    /// The text as calls of the language.
    pub call: Call,
}

/// What came of reading a file.
#[derive(Debug)]
pub struct Reading {
    /// What is wrong with it, in the order of the file, errors first.
    pub findings: Vec<Finding>,
    /// The game, unless there are errors.
    pub game: Option<Read>,
}

/// The author's file while its mistakes are collected.
struct Desk<'a> {
    source: Source<'a>,
    library: &'a Library,
    findings: Vec<Finding>,
}

/// The most forms of a rule that are shown with one mistake.
const MOST_FORMS: usize = 3;
/// How much of the text a finding quotes.
const QUOTED: usize = 70;

/// Reads a file with some options chosen.
pub fn read(source: Source<'_>, chosen: &Selection, library: &Library, budget: &Budget) -> Reading {
    let mut desk = Desk { source, library, findings: vec![] };
    let game = desk.read(chosen, budget);
    let mut findings = desk.findings;
    findings.sort_by_key(|finding| (finding.level, finding.used_in_line.unwrap_or(finding.line)));
    let game = game.filter(|_| findings.iter().all(|finding| finding.level != Level::Error));
    Reading { findings, game }
}

impl Desk<'_> {
    fn read(&mut self, chosen: &Selection, budget: &Budget) -> Option<Read> {
        let (source, library) = (self.source, self.library);
        if let Err(error) = text::menu(source, budget) {
            self.note(&error, None);
            return None;
        }
        let (text, unknown) = match text::expand_anyway(source, chosen, library, budget) {
            Ok(expanded) => expanded,
            Err(error) => {
                self.note(&error, None);
                return None;
            }
        };
        unknown.iter().for_each(|error| self.note(error, None));
        let mut problems = language::problems(text.game.as_str(), budget);
        // The definitions that do not exist are known already, with better names for them.
        problems.retain(|problem| !problem.message().starts_with("There is no definition called"));
        self.list(&problems, &text.game, Level::Error);
        if problems.is_empty() && unknown.is_empty() {
            match text.game.unknown_names(budget) {
                Ok(names) => names.iter().for_each(|error| self.note(error, None)),
                Err(error) => self.note(&error, None),
            }
        }
        self.wasted_arguments(&text);
        self.scant_arguments(&text);
        self.metadata(&text, budget);
        if self.findings.iter().any(|finding| finding.level == Level::Error) {
            self.short_calls(&text);
            return None;
        }
        self.build(text, chosen, budget)
    }

    /// Builds the game. Only the first problem can be found here, except for what this version
    /// leaves out.
    fn build(&mut self, text: Expanded, chosen: &Selection, budget: &Budget) -> Option<Read> {
        let call = match language::match_game(text.game.as_str(), budget) {
            Ok(call) => call,
            Err(problem) => {
                self.list(&[problem], &text.game, Level::Error);
                return None;
            }
        };
        let origin = Origin::Pack(self.source.name.to_owned());
        let map = Dice::new([1; 32]);
        match load::load(origin, self.source, chosen.clone(), self.library, map, budget) {
            Ok(loaded) => match loaded.game.start(&mut Dice::new([1; 32]), budget) {
                Ok(_) => return Some(Read { loaded, text, call }),
                Err(error) => {
                    self.cannot_start(&loaded, &error, &text);
                    return None;
                }
            },
            Err(error) => {
                if Match::round_names(&call).is_empty() {
                    self.first_of_building(&text, &call, &error, budget);
                } else {
                    self.note(&error, None);
                }
            }
        }
        self.short_calls(&text);
        None
    }

    /// Notes that the pieces cannot be set up. The engine does not know which start rule it was.
    fn cannot_start(&mut self, loaded: &Loaded, error: &Error, text: &Expanded) {
        if !matches!(error.kind(), ErrorKind::Invalid) {
            return self.note(error, None);
        }
        let start = text.game.as_str().find("(start").and_then(|at| {
            let at = u32::try_from(at).ok()?;
            text.game.location(Span::new(at, at + 1))
        });
        let place = error.location().cloned().or(start);
        let message = format!("The game cannot be set up: {}", error.message());
        let mut finding = self.finding(Level::Error, &message, place.as_ref(), None);
        if let Some(game) = loaded.game.games().next() {
            let places = game.equipment.board.topology.elements(game.default_site).len();
            let last = places.saturating_sub(1);
            finding.hints.push(format!("The places of the board are numbered from 0 to {last}"));
        }
        self.add(finding);
    }

    /// Builds a game again, to find out which line of the author's file is to blame.
    fn first_of_building(&mut self, text: &Expanded, call: &Call, error: &Error, budget: &Budget) {
        let asked: RefCell<Vec<Span>> = RefCell::default();
        let locate = |span: Span| {
            asked.borrow_mut().push(span);
            text.game.location(span)
        };
        let user = |error: &Error| {
            let asked = asked.borrow();
            let mut spans =
                asked.iter().filter(|&&s| text.game.location(s).as_ref() == error.location());
            spans.next().and_then(|&span| text.game.used_at(span))
        };
        let equipment = match Equipment::build(call, budget) {
            Ok(equipment) => equipment,
            Err(error) => {
                let error = error.locate(locate);
                self.note(&error, user(&error));
                return;
            }
        };
        let gaps = Game::gaps(call, &equipment, &locate);
        if !gaps.is_empty() {
            gaps.iter().for_each(|gap| self.note(gap, user(gap)));
            return;
        }
        let chance = &mut Dice::new([1; 32]);
        let again = Game::compile(call, equipment.into(), &locate, chance, budget);
        let error = again.err().unwrap_or_else(|| error.clone());
        self.note(&error, user(&error));
    }

    /// Notes an error of the engine.
    fn note(&mut self, error: &Error, used: Option<Location>) {
        let mut finding = self.finding(Level::Error, error.message(), error.location(), used);
        match error.kind() {
            ErrorKind::TooMuchWork | ErrorKind::Cancelled => {
                let what = match error.stage() {
                    Stage::Playing => "to play",
                    _ => "to read",
                };
                finding.message = format!("This takes too much work {what}: {}", error.message());
            }
            ErrorKind::MissingResource { name } => {
                let meant = suggested(error.message());
                finding.instead = meant.map(|name| format!("\"{name}\""));
                if error.message().starts_with("The match needs") {
                    finding
                        .hints
                        .push(format!("Give the file of that game with --with {name}.lud"));
                } else {
                    finding.hints.extend(synonyms::definition(name));
                }
            }
            _ => finding.hints.extend(about_places(error.message())),
        }
        self.add(finding);
    }

    /// Notes what does not fit the language.
    fn list(&mut self, problems: &[Problem], text: &ExpandedText, level: Level) {
        for problem in problems {
            let (place, used) = (text.location(problem.span()), text.used_at(problem.span()));
            let mut finding = self.finding(level, problem.message(), place.as_ref(), used);
            finding.instead = problem.meant().map(str::to_owned);
            let forms = problem.forms();
            finding.forms = forms.iter().take(MOST_FORMS).map(|(c, f)| forms::form(c, f)).collect();
            if let Some(more) = forms.len().checked_sub(MOST_FORMS + 1) {
                let name = forms[0].0.name.rsplit('.').next().unwrap_or_default();
                let name = language::keyword(name);
                finding.hints.push(format!(
                    "{} more forms come as close: the command 'rule {name}' lists them all",
                    more + 1
                ));
            }
            finding.hints.extend(about_sets(&finding.message, &finding.forms));
            self.add(finding);
        }
    }

    /// Warns of arguments that a definition does not use.
    fn wasted_arguments(&mut self, text: &Expanded) {
        // Settings for Java's computer players do nothing here in any case.
        let is_ours = |call: &Use| !call.name.ends_with("_ai");
        for call in text.uses().filter(|call| call.given > call.taken && is_ours(call)) {
            let message = format!(
                "The definition \"{}\" takes {}, but {} given. The rest does nothing",
                call.name,
                arguments(call.taken),
                are(call.given)
            );
            let finding = self.finding(Level::Warning, &message, Some(&call.at), None);
            self.add(finding);
        }
    }

    /// Warns of definitions that are given fewer arguments than in any finished game.
    fn scant_arguments(&mut self, text: &Expanded) {
        for call in text.uses().filter(|call| call.given < call.taken) {
            if fewest_arguments(&call.name).is_none_or(|fewest| call.given >= fewest) {
                continue;
            }
            let message = format!(
                "The definition \"{}\" uses {}, and no finished game gives it only {}. What is \
                 left out stays empty",
                call.name,
                arguments(call.taken),
                call.given
            );
            let mut finding = self.finding(Level::Warning, &message, Some(&call.at), None);
            finding.hints.extend(self.about_arguments(&call.name));
            self.add(finding);
        }
    }

    /// Adds to errors in a definition that it was given fewer arguments than it uses.
    fn short_calls(&mut self, text: &Expanded) {
        for call in text.uses().filter(|call| call.given < call.taken) {
            let hint = format!(
                "\"{}\" uses {}, but only {} given in line {}",
                call.name,
                arguments(call.taken),
                are(call.given),
                call.at.line
            );
            let errors = self.findings.iter_mut().filter(|finding| {
                finding.level == Level::Error && finding.used_in_line == Some(call.at.line)
            });
            errors.for_each(|finding| finding.hints.push(hint.clone()));
        }
    }

    /// What a ready-made definition says about its arguments.
    fn about_arguments(&self, name: &str) -> Option<String> {
        let definition = self.library.definitions().find(|definition| definition.name == name)?;
        let lines = definition.content.lines().filter_map(|line| line.trim().strip_prefix("//"));
        let lines = lines.map(str::trim).filter(|line| line.starts_with('#'));
        let lines: Vec<&str> = lines.map(|line| line.trim_end_matches('.')).collect();
        (!lines.is_empty()).then(|| format!("Its arguments: {}", lines.join("; ")))
    }

    /// Warns of metadata that cannot be read. The game can be played without it.
    fn metadata(&mut self, text: &Expanded, budget: &Budget) {
        let Some(metadata) = &text.metadata else { return };
        if language::match_metadata(metadata.as_str(), budget).is_ok() {
            return;
        }
        let from = self.findings.len();
        self.list(&language::problems(metadata.as_str(), budget), metadata, Level::Warning);
        if let Some(first) = self.findings.get_mut(from) {
            first.hints.push(
                "None of the metadata is used until this is put right. The game can still be \
                 played, with the usual colours and names"
                    .to_owned(),
            );
        }
    }

    fn finding(
        &self,
        level: Level,
        message: &str,
        place: Option<&Location>,
        used: Option<Location>,
    ) -> Finding {
        let own = |place: &Location| place.file == self.source.name;
        let used = used.filter(|used| own(used) && Some(used.line) != place.map(|at| at.line));
        let text = place.map(|place| quoted(self.content(&place.file), &place.bytes));
        Finding {
            level,
            file: place.filter(|place| !own(place)).map(|place| place.file.clone()),
            line: place.map_or(0, |place| place.line),
            column: place.map_or(0, |place| place.column),
            text: text.unwrap_or_default(),
            message: message.to_owned(),
            instead: None,
            used_in_line: used.map(|used| used.line),
            forms: vec![],
            hints: vec![],
        }
    }

    fn content(&self, file: &str) -> &str {
        if file == self.source.name {
            return self.source.text;
        }
        let definition = self.library.definitions().find(|definition| definition.file == file);
        definition.map_or("", |definition| definition.content)
    }

    /// Keeps a finding unless the same place has the same one already. A definition that is used
    /// twice has its mistakes twice.
    fn add(&mut self, finding: Finding) {
        let same = |other: &Finding| {
            let place = |finding: &Finding| (finding.file.clone(), finding.line, finding.column);
            place(other) == place(&finding) && other.message == finding.message
        };
        if !self.findings.iter().any(same) {
            self.findings.push(finding);
        }
    }
}

/// Some arguments, in words.
fn arguments(count: usize) -> String {
    match count {
        0 => "no arguments".to_owned(),
        1 => "1 argument".to_owned(),
        count => format!("{count} arguments"),
    }
}

/// How many there are, with the verb.
fn are(count: usize) -> String {
    if count == 1 { "1 is".to_owned() } else { format!("{count} are") }
}

/// The fewest arguments that a finished game gives to a ready-made definition, if that is any.
fn fewest_arguments(name: &str) -> Option<usize> {
    let mut lines =
        include_str!("../data/arguments.tsv").lines().filter_map(|l| l.split_once('\t'));
    lines.find(|(known, _)| *known == name)?.1.parse().ok()
}

/// The name that a message suggests.
fn suggested(message: &str) -> Option<&str> {
    message.split_once("Did you mean \"")?.1.split_once('"').map(|(name, _)| name)
}

/// Everything that a bracket, quote or label opens, if that is all that `bytes` has.
fn whole(content: &str, bytes: &Range<usize>) -> Range<usize> {
    let rest = content.as_bytes().get(bytes.start..).unwrap_or_default();
    let word = rest.iter().take_while(|byte| byte.is_ascii_alphanumeric()).count();
    if bytes.len() <= word && rest.get(word) == Some(&b':') {
        let value = bytes.start + word + 1;
        return bytes.start..whole(content, &(value..value + 1)).end;
    }
    if word > bytes.len() {
        return bytes.start..bytes.start + word;
    }
    if bytes.len() > 1 || !matches!(rest.first(), Some(b'(' | b'{' | b'"')) {
        return bytes.clone();
    }
    let (mut depth, mut quoted) = (0, false);
    for (at, byte) in rest.iter().enumerate() {
        match byte {
            b'"' => quoted = !quoted,
            b'(' | b'{' if !quoted => depth += 1,
            b')' | b'}' if !quoted => depth -= 1,
            _ => {}
        }
        if depth == 0 && !quoted {
            return bytes.start..bytes.start + at + 1;
        }
    }
    // It is never closed, so the rest of its line has to do.
    let line = rest.iter().position(|&byte| byte == b'\n').unwrap_or(rest.len());
    bytes.start..bytes.start + line
}

/// A part of a file on one line, with its middle left out if it is long.
fn quoted(content: &str, bytes: &Range<usize>) -> String {
    let part = content.get(whole(content, bytes)).unwrap_or_default();
    let line = part.split_whitespace().collect::<Vec<_>>().join(" ");
    let letters: Vec<char> = line.chars().collect();
    if letters.len() <= QUOTED {
        return line;
    }
    let (start, end) = (&letters[..QUOTED - 18], &letters[letters.len() - 12..]);
    format!("{} ... {}", start.iter().collect::<String>(), end.iter().collect::<String>())
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let level = match self.level {
            Level::Error => "error",
            Level::Warning => "warning",
        };
        match (&self.file, self.used_in_line, self.line) {
            (_, _, 0) => write!(f, "{level}: ")?,
            (Some(file), Some(used), line) => {
                write!(f, "line {used}: {level} in {file}, line {line}: ")?;
            }
            (Some(file), None, line) => write!(f, "{file}, line {line}: {level}: ")?,
            (None, Some(used), line) => {
                write!(f, "line {line}, column {}: {level} (used in line {used}): ", self.column)?;
            }
            (None, None, line) => write!(f, "line {line}, column {}: {level}: ", self.column)?,
        }
        writeln!(f, "{}", self.message)?;
        if !self.text.is_empty() {
            writeln!(f, "    in: {}", self.text)?;
        }
        for (index, form) in self.forms.iter().enumerate() {
            writeln!(f, "    {} {form}", if index == 0 { "takes:" } else { "   or:" })?;
        }
        self.hints.iter().try_for_each(|hint| writeln!(f, "    hint: {hint}"))
    }
}

/// How a set of places is asked whether it is empty, where only one place can stand.
fn about_sets(message: &str, forms: &[String]) -> Option<String> {
    let is_about_one = forms.first()?.starts_with("(is <one of Empty, Occupied");
    (is_about_one && message.contains("or a number in (is ...), but found (")).then(|| {
        "This asks about one place. For a set count the pieces: (= 0 (count Pieces in:<set>)) if all \
         are empty, (< 0 (count Pieces in:<set>)) if any is occupied"
            .to_owned()
    })
}

/// How a place is written where a start rule took its coordinate for the name of a hand.
fn about_places(message: &str) -> Option<String> {
    let name = message.strip_prefix("There is no board or hand called \"")?.strip_suffix('"')?;
    let digits = name.trim_start_matches(|c: char| c.is_ascii_uppercase());
    let is_coordinate = digits.len() < name.len()
        && !digits.is_empty()
        && digits.chars().all(|c| c.is_ascii_digit());
    is_coordinate.then(|| {
        format!("A place is written as coord:\"{name}\", and several as a list: {{\"{name}\" ...}}")
    })
}
