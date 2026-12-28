//! Java's last step: the text is split into its tree of brackets, words and strings, and written
//! out again in the standard [`layout`](super::layout).

use std::ops::Range;

use super::MAX_DEPTH;
use super::balance::unpaired;
use super::files::Job;
use super::layout::Layout;
use super::scan::{self, Pairs, clip, find, is_name_byte, label_length, word_length};
use super::tracked::Text;
use crate::error::Error;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    /// `(name ...)`
    Clause,
    /// `{...}`
    List,
    Word,
    String,
}

/// One clause, list, word or string. Its ranges are bytes of the text it was read from.
pub(super) struct Token {
    pub(super) kind: Kind,
    /// Where it starts.
    pub(super) at: usize,
    /// The argument name before the colon.
    pub(super) label: Option<Range<usize>>,
    /// The name of a clause, or the whole of a word or string. `()` has none.
    pub(super) name: Option<Range<usize>>,
    pub(super) args: Vec<Token>,
    /// Length in UTF-16 units when written on one line.
    pub(super) width: usize,
}

/// A clause or list whose inside is still being read.
struct Open {
    token: Token,
    /// What is left to read of its inside.
    rest: Range<usize>,
    /// Where it ends.
    end: usize,
}

/// What the start of a token turns out to be.
enum Step {
    /// A whole token, and where it ends.
    Read(Token, usize),
    Opened(Open),
}

struct Reader<'a> {
    job: &'a Job<'a>,
    source: &'a Text,
    pairs: Pairs,
    /// Whether the tree being read is the game. Java writes out what follows it but never uses it.
    in_game: bool,
}

impl Reader<'_> {
    fn trim(&self, range: Range<usize>) -> Range<usize> {
        let kept = scan::trimmed(&self.source.as_str()[range.clone()]);
        range.start + kept.start..range.start + kept.end
    }

    fn error(&self, at: usize, message: impl Into<String>) -> Error {
        self.job.files.error(self.source, at, message)
    }

    /// The bracket that closes the one at `at`, which must come before `end`.
    fn closing(&self, at: usize, end: usize) -> Result<usize, Error> {
        self.pairs.closing(at).filter(|&close| close < end).ok_or_else(|| {
            let bracket = &self.source.as_str()[at..at + 1];
            unpaired(self.job, self.source, at, &format!("This '{bracket}' is never closed"))
        })
    }

    /// Reads the token at the start of `range` and all that it holds, and says where it ends. The
    /// open brackets are kept in a list and not on the call stack, of which a browser may give its
    /// Worker little.
    fn read(&self, range: Range<usize>) -> Result<(Token, usize), Error> {
        let mut open: Vec<Open> = vec![];
        let mut step = self.token(range, 0, 0)?;
        loop {
            let mut bracket = match step {
                Step::Opened(bracket) => bracket,
                Step::Read(token, end) => {
                    let Some(mut bracket) = open.pop() else {
                        return Ok((token, end));
                    };
                    // Java also drops `()`.
                    if token.kind != Kind::Clause || token.name.is_some() {
                        bracket.token.width += token.width + 1;
                        bracket.token.args.push(token);
                    }
                    bracket.rest.start = end;
                    bracket
                }
            };
            step = match self.argument(&mut bracket.rest) {
                Some((range, value)) => {
                    open.push(bracket);
                    self.token(range, value, open.len())?
                }
                None => Step::Read(bracket.token, bracket.end),
            };
        }
    }

    /// The next argument in what is left of a clause or list, and where its value starts after the
    /// argument name and colon if it has them.
    fn argument(&self, rest: &mut Range<usize>) -> Option<(Range<usize>, usize)> {
        loop {
            *rest = self.trim(rest.clone());
            let text = &self.source.as_str()[rest.clone()];
            let value = label_length(text).map_or(0, |length| length + 1);
            match text.as_bytes().get(value) {
                // A name with no value at the end is dropped.
                None => return None,
                // So is one with a space after the colon.
                Some(b' ') => rest.start += value,
                Some(_) => return Some((rest.clone(), value)),
            }
        }
    }

    /// Reads a word or a string, or opens a clause or list, at the start of `range`. What it is
    /// depends on the character at `value`.
    fn token(&self, range: Range<usize>, value: usize, depth: usize) -> Result<Step, Error> {
        let at = range.start;
        if depth > MAX_DEPTH {
            let message = format!("Brackets are nested more than {MAX_DEPTH} deep");
            return Err(self.job.files.too_large(self.source, at, message));
        }
        let label = (value > 0).then(|| at..at + value - 1);
        let mut width = value;
        let value = at + value..range.end;
        let rest = &self.source.as_str()[value.clone()];
        // What is left to read inside a bracket. Nothing, unless it is one.
        let mut inside = value.start..value.start;
        let (kind, name, end) = match rest.as_bytes().first() {
            Some(b'(') => {
                let close = self.closing(value.start, value.end)?;
                let (name, args) = self.clause(value.start + 1..close)?;
                inside = args;
                (Kind::Clause, name, close + 1)
            }
            Some(b'{') => {
                let close = self.closing(value.start, value.end)?;
                inside = value.start + 1..close;
                (Kind::List, None, close + 1)
            }
            Some(b'"') => {
                let close = scan::closing_quote(rest, 0)
                    .ok_or_else(|| self.error(value.start, "A quote '\"' is never closed"))?;
                let end = value.start + close + 1;
                (Kind::String, Some(value.start..end), end)
            }
            _ => {
                let end = value.start + self.word(at, rest)?;
                (Kind::Word, Some(value.start..end), end)
            }
        };
        if let Some(name) = &name {
            let name = &self.source.as_str()[name.clone()];
            width += name.encode_utf16().count() - name.matches("\\\"").count();
        }
        width += match kind {
            Kind::Clause => 2,
            Kind::List => 3,
            Kind::Word | Kind::String => 0,
        };
        // The widths of its arguments are added as they are read.
        let token = Token { kind, at, label, name, args: vec![], width };
        Ok(match token.kind {
            Kind::Word | Kind::String => Step::Read(token, end),
            Kind::Clause | Kind::List => Step::Opened(Open { token, rest: inside, end }),
        })
    }

    /// Splits what is inside a clause into its name and where its arguments are.
    fn clause(&self, inside: Range<usize>) -> Result<(Option<Range<usize>>, Range<usize>), Error> {
        let string = self.source.as_str();
        if inside.is_empty() {
            return Ok((None, inside));
        }
        let end = if self.in_game && string[inside.clone()].starts_with('"') {
            self.note_unknown(inside.clone())
        } else {
            inside.start + word_length(&string[inside.clone()])
        };
        // One character after the name goes with it, even a bracket. Java takes only half of an
        // emoji, and then cannot read the rest.
        let after = string[end..inside.end].chars().next().filter(|c| c.len_utf16() == 1);
        let rest = end + after.map_or(0, char::len_utf8);
        Ok((Some(inside.start..end), rest..inside.end))
    }

    /// No construct of the language is a string, so `("Name" ...)` is a definition nobody gave.
    /// Notes its name and says where it ends.
    fn note_unknown(&self, inside: Range<usize>) -> usize {
        let rest = &self.source.as_str()[inside.clone()];
        let close = scan::closing_quote(rest, 0).unwrap_or(rest.len());
        let (place, _) = self.source.places(inside.start);
        self.job.noted.borrow_mut().unknown.push((clip(&rest[1..close]), place));
        inside.start + (close + 1).min(rest.len())
    }

    /// The length of the word that `rest` starts with.
    fn word(&self, at: usize, rest: &str) -> Result<usize, Error> {
        let length = word_length(rest);
        if length == 0 {
            let hint = match rest.as_bytes().first() {
                Some(b',') => "Spaces keep things apart, not commas",
                Some(b'\'') => "Text has \" before and after it, not '",
                Some(b'[' | b']') => "Lists are written in braces: { ... }",
                _ => "Is a bracket of the wrong kind?",
            };
            let message = format!("Unexpected '{}'. {hint}", clip(rest));
            return Err(self.error(at, message));
        }
        let marks =
            rest.starts_with('<') && rest.as_bytes().get(1).is_some_and(|&b| is_name_byte(b));
        if self.in_game && marks {
            let marker = &rest[..=rest.find('>').unwrap_or(length - 1)];
            return Err(self.error(at, format!("No option fills in {}", clip(marker))));
        }
        Ok(length)
    }
}

/// Lays out every bracketed clause at the top of `source`. Text outside them is dropped.
pub(super) fn format(job: &Job, source: &Text) -> Result<Text, Error> {
    job.scan(source.len())?;
    let pairs = Pairs::of(source.as_str());
    let mut reader = Reader { job, source, pairs, in_game: true };
    let mut layout = Layout::new(job, source);
    let mut from = 0;
    while let Some(at) = find(source.as_str(), "(", from) {
        let (tree, end) = reader.read(at..source.len())?;
        if from == 0 && tree.name.is_none() {
            break;
        }
        layout.add(&tree)?;
        reader.in_game = false;
        from = end;
    }
    if from == 0 {
        return Err(reader.error(0, "There is no game here"));
    }
    Ok(layout.finish())
}
