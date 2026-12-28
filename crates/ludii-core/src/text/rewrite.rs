//! Rewrites of the whole text: comments, ranges and spacing.

use super::balance::unpaired;
use super::files::Job;
use super::scan::{Pairs, closing_quote, find};
use super::tracked::Text;
use super::{MAX_RANGE, MAX_SITE_RANGE, MAX_TEXT};
use crate::error::Error;

/// Removes `//` comments. A quote that is never closed ends the search.
pub(super) fn remove_comments(job: &Job, text: &Text) -> Result<Text, Error> {
    job.scan(text.len())?;
    let string = text.as_str();
    let bytes = string.as_bytes();
    let mut out = Text::default();
    let (mut kept, mut at) = (0, 0);
    while at + 1 < bytes.len() {
        if bytes[at] == b'"' {
            let Some(close) = closing_quote(string, at) else { break };
            at = close + 1;
        } else if bytes[at..].starts_with(b"//") {
            out.append(text, kept..at);
            at = find(string, "\n", at).unwrap_or(bytes.len());
            kept = at;
        } else {
            at += 1;
        }
    }
    out.append(text, kept..bytes.len());
    Ok(out)
}

/// Keeps track of `[...]`, where ranges are left alone.
#[derive(Default)]
struct Square(bool);

impl Square {
    fn inside(&mut self, byte: u8) -> bool {
        match byte {
            b'[' => self.0 = true,
            b']' => self.0 = false,
            _ => {}
        }
        self.0
    }
}

/// Writes out `3..6` as `3 4 5 6`.
pub(super) fn number_ranges(job: &Job, text: &Text) -> Result<Text, Error> {
    job.scan(text.len())?;
    let bytes = text.as_str().as_bytes();
    let mut out = Text::default();
    let mut square = Square::default();
    let digit = |i: usize| bytes.get(i).is_some_and(u8::is_ascii_digit);
    let (mut kept, mut at) = (0, 1);
    while at + 2 < bytes.len() {
        if !square.inside(bytes[at])
            && bytes[at..].starts_with(b"..")
            && digit(at - 1)
            && digit(at + 2)
        {
            out.append(text, kept..at);
            let from = out.as_str().bytes().rev().take_while(u8::is_ascii_digit).count();
            let to = bytes[at + 2..].iter().take_while(|b| b.is_ascii_digit()).count();
            let number = |digits: &str| {
                let message = "This number is too large";
                digits.parse::<i32>().map_err(|_| job.files.too_large(text, at, message))
            };
            let first = number(&out.as_str()[out.len() - from..])?;
            let last = number(&text.as_str()[at + 2..at + 2 + to])?;
            if first.abs_diff(last) > MAX_RANGE {
                let message = format!("A range may span at most {MAX_RANGE} numbers");
                return Err(job.files.too_large(text, at, message));
            }
            let step = if first <= last { 1 } else { -1 };
            let mut between = String::from(" ");
            for i in 1..first.abs_diff(last) {
                between += &format!("{} ", first + step * i32::try_from(i).unwrap_or(0));
            }
            out.append_made(&between, text, at);
            if out.len() > MAX_TEXT {
                return Err(job.files.too_large(text, at, "The ranges make the text too large"));
            }
            kept = at + 2;
            at += 2;
        }
        at += 1;
    }
    out.append(text, kept..bytes.len());
    Ok(out)
}

/// Writes out `"A1".."B2"` as the four sites it covers.
pub(super) fn site_ranges(job: &Job, text: &Text) -> Result<Text, Error> {
    job.scan(text.len())?;
    let string = text.as_str();
    let bytes = string.as_bytes();
    let mut out = Text::default();
    let mut square = Square::default();
    let (mut kept, mut at) = (0, 1);
    while at + 2 < bytes.len() {
        if !square.inside(bytes[at])
            && bytes[at..].starts_with(b"..")
            && bytes[at - 1] == b'"'
            && bytes[at + 2] == b'"'
        {
            out.append(text, kept..at);
            let wrong = || job.files.error(text, at, "Bad coordinate in a range of sites");
            let open = out.as_str()[..out.len() - 1].rfind('"').ok_or_else(wrong)?;
            let first = out.as_str()[open + 1..out.len() - 1].to_owned();
            let close = find(string, "\"", at + 3).ok_or_else(wrong)?;
            let last = &string[at + 3..close];
            let coordinate = |name: &str| {
                let letter = *name.as_bytes().first()?;
                let row = name.get(1..)?.parse::<i32>().ok()?;
                letter.is_ascii_alphabetic().then(|| (letter.to_ascii_uppercase(), row))
            };
            let (left, bottom) = coordinate(&first).ok_or_else(wrong)?;
            let (right, top) = coordinate(last).ok_or_else(wrong)?;
            let columns = u64::from((right + 1).saturating_sub(left));
            let rows = u64::try_from(i64::from(top) - i64::from(bottom) + 1).unwrap_or(0);
            if columns.saturating_mul(rows) > MAX_SITE_RANGE {
                let message = format!("A range may cover at most {MAX_SITE_RANGE} sites");
                return Err(job.files.too_large(text, at, message));
            }
            let mut sites = String::new();
            for column in left..=right {
                for row in bottom..=top {
                    sites += &format!("\"{}{row}\" ", char::from(column));
                }
            }
            out.remove(open..out.len());
            out.append_made(sites.trim_end(), text, at);
            if out.len() > MAX_TEXT {
                return Err(job.files.too_large(text, at, "The ranges make the text too large"));
            }
            kept = close + 1;
            // Java's position overshoots, so a range right after this one is not seen.
            let skipped = first.len() + if sites.is_empty() { 3 } else { 4 };
            let mut units = 0;
            let after = string[kept..].chars().take_while(|c| {
                units += c.len_utf16();
                units <= skipped
            });
            at = kept + after.map(char::len_utf8).sum::<usize>();
            continue;
        }
        at += 1;
    }
    out.append(text, kept..bytes.len());
    Ok(out)
}

/// Makes each run of white space one space, then drops those next to brackets and after colons.
/// Strings are treated like the rest.
pub(super) fn clean_up(job: &Job, text: &Text) -> Result<Text, Error> {
    job.scan(text.len())?;
    let bytes = text.as_str().as_bytes();
    let blank = |b: &u8| matches!(b, b' ' | b'\n' | b'\r' | b'\t');
    let mut out = Text::default();
    let (mut kept, mut at) = (0, 0);
    while at < bytes.len() {
        if !blank(&bytes[at]) {
            at += 1;
            continue;
        }
        let run = bytes[at..].iter().take_while(|b| blank(b)).count();
        let drop = matches!(at.checked_sub(1).map(|i| bytes[i]), Some(b'(' | b'{' | b':'))
            || matches!(bytes.get(at + run), Some(b')' | b'}'));
        if drop || run > 1 || bytes[at] != b' ' {
            out.append(text, kept..at);
            if !drop {
                out.append_made(" ", text, at);
            }
            kept = at + run;
        }
        at += run;
    }
    out.append(text, kept..bytes.len());
    Ok(out)
}

/// Removes the outer pair of `((...))`, which a call written in brackets leaves behind.
pub(super) fn double_brackets(job: &Job, text: &mut Text) -> Result<(), Error> {
    job.scan(text.len())?;
    let bytes = text.as_str().as_bytes();
    let mut gone = vec![];
    // Removing a pair changes neither how the others match nor what is next to them, so all are
    // found first.
    for (open, close) in Pairs::of(text.as_str()).iter() {
        if !bytes[open..].starts_with(b"((") {
            continue;
        }
        let close = close.ok_or_else(|| unpaired(job, text, open, "This '(' is never closed"))?;
        // Only the two closing brackets are looked at, so `((a) (b))` loses its outer pair too.
        if bytes[close - 1] != b')' {
            return Err(job.files.error(text, open, "These two '((' are not closed by '))'"));
        }
        gone.extend([open, close]);
    }
    if gone.is_empty() {
        return Ok(());
    }
    gone.sort_unstable();
    let mut kept = Text::default();
    let mut from = 0;
    for at in gone {
        kept.append(text, from..at);
        from = at + 1;
    }
    kept.append(text, from..text.len());
    *text = kept;
    Ok(())
}
