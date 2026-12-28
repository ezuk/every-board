//! Which rules of a file never came into effect while games were played.
//!
//! A rule that never does anything is the commonest sign of a mistake. It can also be one that
//! needs better play than chance, such as an ending with three in a row on a large board. So this
//! says what was seen, and leaves it to the author to try the rule in a scenario.

use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;

use ludii_core::language::{Arg, Call};
use ludii_core::rules::{Probe, Watched};
use ludii_core::text::{ExpandedText, Span};
use serde::Serialize;

use crate::reading::Read;

/// What kind of rule it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum RuleKind {
    /// A way for the game to end.
    Ending,
    /// A phase of the game.
    Phase,
    /// A rule that makes moves.
    Moves,
    /// Something that is true or false.
    Condition,
    /// A set of sites.
    Sites,
}

/// A rule that never came into effect.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Unused {
    /// The file, if it is not the author's own but one with ready-made definitions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// Its line.
    pub line: u32,
    /// Its column.
    pub column: u32,
    /// The line of the author's file that asked for the definition in which it is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub used_in_line: Option<u32>,
    /// What kind of rule it is.
    pub kind: RuleKind,
    /// The rule, shortened to one line.
    pub text: String,
    /// What was seen, such as "was never true".
    pub what: &'static str,
}

/// How often the rule at one place came into effect.
#[derive(Clone, Copy, Debug, Default)]
struct Count {
    asked: u64,
    gave: u64,
}

/// Finds the rules that never came into effect in the games that were played with `read` so far. A rule
/// inside another one that was never reached is not listed itself.
pub fn unused(read: &Read, author: &str) -> Vec<Unused> {
    find(read, author, false)
}

/// Finds the same, and also the conditions that were never false. Any other condition that was always
/// true would have done as well.
pub fn untested(read: &Read, author: &str) -> Vec<Unused> {
    find(read, author, true)
}

fn find(read: &Read, author: &str, with_true: bool) -> Vec<Unused> {
    let Some(game) = read.loaded.game.games().next().filter(|_| !read.loaded.game.has_rounds())
    else {
        // The rounds of a match are games of their own, in files of their own.
        return vec![];
    };
    // A definition that is used several times in one line is one rule to its author.
    let text = &read.text.game;
    let written = |span: Span| {
        let at = text.location(span).map(|at| (at.file, at.line, at.column));
        (at, text.used_at(span).map(|used| used.line))
    };
    let mut places = HashMap::new();
    for probe in &game.probes {
        let count: &mut Count = places.entry((written(probe.span), probe.kind)).or_default();
        count.asked += probe.asked();
        count.gave += probe.gave();
    }
    let total = |probe: &Arc<Probe>| {
        let count = places.get(&(written(probe.span), probe.kind)).copied().unwrap_or_default();
        (probe.span, (probe.kind, count))
    };
    let counts: HashMap<Span, (Watched, Count)> = game.probes.iter().map(total).collect();
    let mut search = Search { counts, with_true, found: vec![] };
    search.look(&read.call);
    let mut unused: Vec<Unused> = vec![];
    for (span, kind, what) in search.found {
        if let Some(rule) = place(&read.text.game, author, span, kind, what)
            && !unused.iter().any(|other| other.is_at(&rule))
        {
            unused.push(rule);
        }
    }
    unused.sort_by_key(|rule| (rule.used_in_line.unwrap_or(rule.line), rule.line, rule.column));
    unused
}

fn place(
    text: &ExpandedText,
    author: &str,
    span: Span,
    kind: RuleKind,
    what: &'static str,
) -> Option<Unused> {
    const LONGEST: usize = 90;
    let at = text.location(span)?;
    let used = text.used_at(span).filter(|used| used.file == author && used.line != at.line);
    let rule = &text.as_str()[span.start as usize..span.end as usize];
    let mut line = rule.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.chars().count() > LONGEST {
        line = line.chars().take(LONGEST).collect::<String>() + " ...";
    }
    Some(Unused {
        file: (at.file != author).then_some(at.file),
        line: at.line,
        column: at.column,
        used_in_line: used.map(|used| used.line),
        kind,
        text: line,
        what,
    })
}

struct Search {
    counts: HashMap<Span, (Watched, Count)>,
    /// Whether to list conditions that were never false.
    with_true: bool,
    found: Vec<(Span, RuleKind, &'static str)>,
}

impl Search {
    fn count(&self, call: &Call) -> Option<(Watched, Count)> {
        self.counts.get(&call.span).copied()
    }

    /// The counts of the condition or moves given as an argument.
    fn of_argument(&self, call: &Call, name: &str) -> Option<Count> {
        self.count(call.peek(name).call()?).map(|(_, count)| count)
    }

    fn look(&mut self, call: &Call) {
        if is_placeholder(call) {
            return;
        }
        let found = match call.path() {
            "rules.end.If" => self
                .of_argument(call, "test")
                .filter(|test| test.gave == 0)
                .map(|_| (RuleKind::Ending, "was never reached")),
            "rules.end.ForEach" => self
                .of_argument(call, "if")
                .filter(|test| test.gave == 0)
                .map(|_| (RuleKind::Ending, "was never reached")),
            "rules.phase.Phase" => call
                .peek("play")
                .call()
                .and_then(|play| self.of_argument(play, "moves"))
                .filter(|moves| moves.asked == 0)
                .map(|_| (RuleKind::Phase, "was never played")),
            _ => self.count(call).and_then(|(kind, count)| match (kind, count) {
                (Watched::Moves, Count { asked: 0, .. }) => {
                    Some((RuleKind::Moves, "was never tried"))
                }
                (Watched::Moves, Count { gave: 0, .. }) => {
                    Some((RuleKind::Moves, "never gave a move"))
                }
                (Watched::Condition, Count { asked: 0, .. }) => {
                    Some((RuleKind::Condition, "was never asked"))
                }
                (Watched::Condition, Count { gave: 0, .. }) => {
                    Some((RuleKind::Condition, "was never true"))
                }
                (Watched::Condition, Count { asked, gave }) if self.with_true && asked == gave => {
                    Some((RuleKind::Condition, "was never false"))
                }
                (Watched::Sites, Count { asked, gave: 0 }) if asked > 0 => {
                    Some((RuleKind::Sites, "never had any sites"))
                }
                _ => None,
            }),
        };
        if let Some((kind, what)) = found {
            self.found.push((call.span, kind, what));
            return;
        }
        // If a condition always goes the same way, that explains why another part is never tried.
        let parts: Vec<&Call> = call.args.iter().flat_map(Arg::calls).collect();
        let never_asked =
            |part: &Call| matches!(self.count(part), Some((_, Count { asked: 0, .. })));
        let test = parts.iter().find_map(|part| match self.count(part) {
            Some((Watched::Condition, count)) if count.asked > 0 => Some((*part, count)),
            _ => None,
        });
        let skipped: Vec<Span> =
            parts.iter().filter(|part| never_asked(part)).map(|part| part.span).collect();
        let explained = !skipped.is_empty()
            && match test {
                Some((test, Count { gave: 0, .. })) => {
                    self.found.push((test.span, RuleKind::Condition, "was never true"));
                    true
                }
                Some((test, count)) if count.gave == count.asked => {
                    self.found.push((
                        test.span,
                        RuleKind::Condition,
                        "was always true, so what else could happen never did",
                    ));
                    true
                }
                _ => false,
            };
        for part in parts {
            let is_explained = explained
                && (skipped.contains(&part.span) || test.is_some_and(|(t, _)| t.span == part.span));
            if !is_explained {
                self.look(part);
            }
        }
    }
}

/// Whether a rule says itself that it does nothing, as options write where they have nothing to add:
/// `(if False ...)` or `(sites {})`.
fn is_placeholder(call: &Call) -> bool {
    let never = |name| matches!(call.peek(name), Arg::Bool(false));
    let is_empty = |arg: &Arg| matches!(arg, Arg::List(items) if items.is_empty());
    let is_if = call.path().ends_with(".If") && !call.peek("elseList").is_given();
    is_if && (never("cond") || never("test"))
        || call.path().starts_with("functions.region.") && call.args.iter().any(is_empty)
}

impl Unused {
    /// Whether both are written at the same place, and used from the same line.
    fn is_at(&self, other: &Self) -> bool {
        let place = |rule: &Self| (rule.line, rule.column, rule.used_in_line);
        self.file == other.file && place(self) == place(other)
    }
}

impl fmt::Display for Unused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (&self.file, self.used_in_line) {
            (Some(file), Some(used)) => write!(f, "line {used} (in {file}, line {}): ", self.line)?,
            (Some(file), None) => write!(f, "{file}, line {}: ", self.line)?,
            (None, Some(used)) => write!(f, "line {} (used in line {used}): ", self.line)?,
            (None, None) => write!(f, "line {}: ", self.line)?,
        }
        let kind = match self.kind {
            RuleKind::Ending => "the ending ",
            RuleKind::Phase => "the phase ",
            _ => "",
        };
        write!(f, "{kind}{} {}", self.text, self.what)
    }
}
