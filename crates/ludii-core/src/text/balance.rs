//! Java's check that quotes and brackets pair up, with the place where they do not.

use super::files::Job;
use super::tracked::Text;
use crate::error::{Error, ErrorKind};

/// Rejects a text with an odd number of quotes or unequal numbers of brackets. Like Java, the
/// counts include what is inside strings, so only a failed count is looked into.
pub(super) fn check(job: &Job, text: &Text) -> Result<(), Error> {
    job.scan(text.len())?;
    let bytes = text.as_str().as_bytes();
    let count = |wanted: u8| bytes.iter().filter(|&&b| b == wanted).count();
    let odd = count(b'"') % 2 != 0;
    if odd || count(b'(') != count(b')') || count(b'{') != count(b'}') {
        return Err(unpaired(job, text, 0, "The brackets do not pair up"));
    }
    Ok(())
}

/// The error for a text whose quotes or brackets do not pair up, at the likeliest place. If nothing
/// can be found, it is `otherwise`, at byte `at`.
pub(super) fn unpaired(job: &Job, text: &Text, at: usize, otherwise: &str) -> Error {
    let string = text.as_str();
    let line = |at| job.files.location(text.places(at).0).map_or(0, |place| place.line);
    match diagnose(string) {
        Some(Fault::Quote(at)) => job.files.error(text, at, "A quote '\"' is never closed"),
        Some(Fault::Open(at)) => {
            job.files.error(text, at, format!("This '{}' is never closed", &string[at..=at]))
        }
        Some(Fault::Bare(at)) => {
            job.files.error(text, at, "A '(' seems to be missing at the start of this line")
        }
        Some(Fault::Extra(at)) => {
            job.files.error(text, at, format!("This '{}' closes nothing", &string[at..=at]))
        }
        Some(Fault::Early(at)) => {
            let message = format!(
                "There is a '{}' too many, probably this one: what follows is indented as if \
                 something were still open",
                &string[at..=at]
            );
            job.files.error(text, at, message)
        }
        Some(Fault::Crossed { open, close }) => {
            let (open_bracket, close_bracket) = (&string[open..=open], &string[close..=close]);
            let message = format!(
                "This '{close_bracket}' comes while the '{open_bracket}' of line {} is still open. \
                 A bracket is missing before it, or this one is too many",
                line(open)
            );
            job.files.error(text, close, message)
        }
        None => job.files.error(text, at, otherwise),
    }
}

/// Says that a bracket or quote is missing or too many if that is what led to `error`.
pub(super) fn or_bracket(job: &Job, bare: &Text, error: Error) -> Error {
    let has_fault = || diagnose(bare.as_str()).is_some();
    if matches!(error.kind(), ErrorKind::Invalid) && has_fault() {
        return unpaired(job, bare, 0, error.message());
    }
    error
}

/// What is wrong with the brackets of a text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fault {
    /// A quote that nothing closes.
    Quote(usize),
    /// An opening bracket that nothing closes.
    Open(usize),
    /// A closing bracket too many.
    Extra(usize),
    /// A closing bracket too many, going by how the next line is indented.
    Early(usize),
    /// A line that lacks an opening bracket at its start.
    Bare(usize),
    /// A closing bracket that meets an opening one of the other kind.
    Crossed { open: usize, close: usize },
}

/// Finds the likeliest place where a bracket or quote is missing or too many.
fn diagnose(text: &str) -> Option<Fault> {
    if let Some(at) = odd_quote(text) {
        return Some(Fault::Quote(at));
    }
    let fault = diagnose_part(text, 0)?;
    // Authors start a definition, the game and an option at the very left, so the first of these
    // parts that does not pair up by itself has the fault.
    let starts = text.match_indices("\n(").map(|(at, _)| at + 1);
    let starts: Vec<usize> = std::iter::once(0).chain(starts).chain([text.len()]).collect();
    let mut parts = starts.windows(2).filter_map(|ends| {
        let part = &text[ends[0]..ends[1]];
        if part.trim().is_empty() { None } else { diagnose_part(part, ends[0]) }
    });
    Some(parts.next().unwrap_or(fault))
}

/// Does the same for a part of a text that starts at byte `from`. If the brackets alone do not say
/// where the fault is, the way in which the lines are indented does.
fn diagnose_part(text: &str, from: usize) -> Option<Fault> {
    let bytes = text.as_bytes();
    /// An opening bracket.
    struct Open {
        at: usize,
        /// The first thing on its line, and how far in that is.
        start: usize,
        indent: usize,
        /// How far in the first line is that starts with something inside of it.
        inner: Option<usize>,
    }
    let mut open: Vec<Open> = vec![];
    // Brackets that are still open where a line looks as if they were not.
    let mut unclosed: Vec<usize> = vec![];
    // Faults that would explain why a line is further in than what is open before it, with that.
    let mut surplus: Vec<(usize, Fault)> = vec![];
    let (mut closed, mut last): (Option<usize>, Option<Open>) = (None, None);
    let (mut quoted, mut line, mut start, mut only_closing) = (false, 0, None, true);
    let first_of = |surplus: &[(usize, Fault)]| {
        let &(outer, _) = surplus.last()?;
        surplus.iter().find(|(other, _)| *other == outer).map(|(_, fault)| *fault)
    };
    // Best is a bracket that nothing closed at all.
    let never_closed = |unclosed: &[usize], open: &[Open]| {
        let is_open = |at: &usize| open.iter().any(|open| open.at == *at);
        unclosed.iter().copied().find(is_open).or(unclosed.first().copied())
    };
    let mut found = None;
    for (at, &byte) in bytes.iter().enumerate() {
        if byte == b'\n' {
            (line, start, only_closing) = (at + 1, None, true);
            continue;
        }
        if byte.is_ascii_whitespace() {
            continue;
        }
        let is_first = start.is_none();
        let start = *start.get_or_insert(at);
        let indent = start - line;
        match byte {
            b'"' if at == 0 || bytes[at - 1] != b'\\' => quoted = !quoted,
            b'(' | b'{' if !quoted => {
                if is_first {
                    let level = open.iter().filter(|o| o.at == o.start && o.indent >= indent);
                    unclosed.extend(level.map(|open| open.at));
                    if let (Some(outer), Some(closed)) = (open.last_mut(), closed)
                        && indent > *outer.inner.get_or_insert(indent)
                    {
                        surplus.push((outer.at, Fault::Early(from + closed)));
                    } else if let Some(outer) = open.last_mut() {
                        outer.inner.get_or_insert(indent);
                    }
                }
                open.push(Open { at, start, indent, inner: None });
            }
            b')' | b'}' if !quoted => {
                if is_first {
                    let level = open.iter().filter(|o| o.at == o.start && o.indent > indent);
                    unclosed.extend(level.map(|open| open.at));
                }
                let Some(closes) = open.pop() else {
                    found = Some(first_of(&surplus).unwrap_or(Fault::Extra(from + at)));
                    break;
                };
                if only_closing && closes.indent < indent {
                    // The line that began what was closed last can lack a bracket at its start.
                    let bare = last.as_ref().filter(|last| {
                        last.at != last.start
                            && !matches!(bytes[last.start], b'(' | b'{' | b')' | b'}')
                    });
                    let fault = bare.map(|last| Fault::Bare(from + last.start));
                    let fault = fault.or(closed.map(|closed| Fault::Early(from + closed)));
                    surplus.extend(fault.map(|fault| (closes.at, fault)));
                }
                if (bytes[closes.at] == b'(') != (byte == b')') {
                    let crossed = Fault::Crossed { open: from + closes.at, close: from + at };
                    open.push(closes);
                    let missing = never_closed(&unclosed, &open).map(|at| Fault::Open(from + at));
                    found = Some(missing.or(first_of(&surplus)).unwrap_or(crossed));
                    break;
                }
                (closed, last) = (Some(at), Some(closes));
                continue;
            }
            _ => {}
        }
        only_closing = false;
    }
    found.or_else(|| {
        let last = open.last()?.at;
        Some(Fault::Open(from + never_closed(&unclosed, &open).unwrap_or(last)))
    })
}

/// The quote that is probably not closed if their number is odd. Names never go over a line, so it is
/// on the first line with an odd number.
fn odd_quote(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    let is_quote = |at: usize| bytes[at] == b'"' && (at == 0 || bytes[at - 1] != b'\\');
    if (0..bytes.len()).filter(|&at| is_quote(at)).count() % 2 == 0 {
        return None;
    }
    let mut start = 0;
    for line in text.split_inclusive('\n') {
        let mut quotes = (start..start + line.len()).filter(|&at| is_quote(at));
        let first = quotes.next();
        if first.is_some() && quotes.count() % 2 == 0 {
            // The last one of the line opens what is never closed.
            return (start..start + line.len()).rfind(|&at| is_quote(at));
        }
        start += line.len();
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_likeliest_place() {
        let cases = [
            ("(a (b) (c))", None),
            ("(a {(b (c) } (d))", Some(Fault::Crossed { open: 4, close: 11 })),
            ("(a (b)) )", Some(Fault::Extra(8))),
            ("(a (b (c)", Some(Fault::Open(3))),
            ("(a\n    (b\n        (c)\n    (d)\n)", Some(Fault::Open(7))),
            ("(a\n    (b\n        (c (d)\n    )\n)", Some(Fault::Open(18))),
            ("(a\n    (b (c)))\n    (d)\n)", Some(Fault::Extra(24))),
            ("(a (b))\n(c (d)\n(e)", Some(Fault::Open(8))),
            ("(a\n    b {\n        (c)\n    })\n    (d)\n)", Some(Fault::Bare(7))),
            ("(a\n    (b\n        (c))\n        (d)\n    )\n)", Some(Fault::Early(21))),
            ("(a {\n    (b (c)\n})", Some(Fault::Open(9))),
            ("(a \"x\" \"y)\n(\"z\")", Some(Fault::Quote(7))),
            ("(a \")\" )", None),
        ];
        for (text, fault) in cases {
            assert_eq!(diagnose(text), fault, "{text}");
        }
    }
}
