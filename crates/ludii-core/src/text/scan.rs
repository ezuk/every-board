//! The character rules of the language, as Java applies them.
//!
//! Every character with a meaning is ASCII, so the text is scanned byte by byte.

/// Where `needle` first occurs at or after `from`.
pub(super) fn find(text: &str, needle: &str, from: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let first = *needle.as_bytes().first()?;
    let mut at = from;
    loop {
        at += bytes.get(at..)?.iter().position(|&b| b == first)?;
        if bytes[at..].starts_with(needle.as_bytes()) {
            return Some(at);
        }
        at += 1;
    }
}

/// The bracket that closes the one at `from`, counting only brackets of that kind outside quotes.
/// Without `nesting` the first closing bracket ends the search.
pub(super) fn matching_bracket(text: &str, from: usize, nesting: bool) -> Option<usize> {
    let bytes = text.as_bytes();
    let (open, close) = match bytes.get(from)? {
        b'(' => (b'(', b')'),
        b'{' => (b'{', b'}'),
        b'[' => (b'[', b']'),
        b'<' => (b'<', b'>'),
        _ => return None,
    };
    // `(<` and `(>` are comparisons, not angle brackets.
    let compares = |at: usize| open == b'<' && at > 0 && bytes[at - 1] == b'(';
    if compares(from) {
        return None;
    }
    let mut depth = 0usize;
    let mut quoted = false;
    for (at, &byte) in bytes.iter().enumerate().skip(from) {
        if byte == b'"' {
            // Every quote toggles, escaped ones too.
            quoted = !quoted;
        } else if quoted || (byte != open && byte != close) || compares(at) {
            continue;
        } else if byte == open {
            depth += 1;
        } else if nesting && depth > 1 {
            depth -= 1;
        } else {
            return Some(at);
        }
    }
    None
}

/// Every `(` and `{` of a text with the bracket that closes it, found in one pass. For a text in
/// which many are needed. Gives what [`matching_bracket`] does.
pub(super) struct Pairs(Vec<(usize, Option<usize>)>);

impl Pairs {
    pub(super) fn of(text: &str) -> Self {
        let mut pairs: Vec<(usize, Option<usize>)> = vec![];
        // Brackets match only those with an even number of quotes in between, so there are two lists
        // of waiting ones for each kind.
        let mut waiting: [Vec<usize>; 4] = Default::default();
        let mut quoted = 0;
        for (at, byte) in text.bytes().enumerate() {
            match byte {
                b'"' => quoted ^= 1,
                b'(' | b'{' => {
                    waiting[quoted + 2 * usize::from(byte == b'{')].push(pairs.len());
                    pairs.push((at, None));
                }
                b')' | b'}' => {
                    if let Some(open) = waiting[quoted + 2 * usize::from(byte == b'}')].pop() {
                        pairs[open].1 = Some(at);
                    }
                }
                _ => {}
            }
        }
        Self(pairs)
    }

    /// The bracket that closes the one at `at`.
    pub(super) fn closing(&self, at: usize) -> Option<usize> {
        self.0[self.0.binary_search_by_key(&at, |pair| pair.0).ok()?].1
    }

    /// All of them, in the order of the text.
    pub(super) fn iter(&self) -> impl Iterator<Item = (usize, Option<usize>)> {
        self.0.iter().copied()
    }
}

/// The quote that closes the one at `from`: the next that has no backslash before it.
pub(super) fn closing_quote(text: &str, from: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    (from + 1..bytes.len()).find(|&i| bytes[i] == b'"' && bytes[i - 1] != b'\\')
}

/// Whether the byte can be part of a word.
pub(super) fn is_token_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || b"_\"-.+*/%=!^~<>&|#".contains(&byte)
}

/// How many bytes at the start of `text` belong to one word.
pub(super) fn word_length(text: &str) -> usize {
    text.bytes().take_while(|&b| is_token_byte(b)).count()
}

/// Whether the byte can be part of an argument name.
pub(super) fn is_name_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-'
}

/// The length of the argument name that `text` starts with, up to but not including its colon.
pub(super) fn label_length(text: &str) -> Option<usize> {
    let length = text.bytes().take_while(|&b| is_name_byte(b)).count();
    (text.as_bytes().get(length) == Some(&b':')).then_some(length)
}

/// The part of `text` that Java's `trim` keeps.
pub(super) fn trimmed(text: &str) -> std::ops::Range<usize> {
    let blank = |b: &u8| *b <= b' ';
    let start = text.bytes().take_while(blank).count();
    let end = text.len() - text.as_bytes()[start..].iter().rev().take_while(|b| blank(b)).count();
    start..end
}

/// Java's `Character.isWhitespace`, which leaves out the spaces that do not break a line.
pub(super) fn is_whitespace(character: char) -> bool {
    match character {
        '\u{85}' | '\u{a0}' | '\u{2007}' | '\u{202f}' => false,
        '\u{1c}'..='\u{1f}' => true,
        _ => character.is_whitespace(),
    }
}

/// The start of `text`, short enough to quote in a message.
pub(super) fn clip(text: &str) -> String {
    let line = text.trim_start().lines().next().unwrap_or_default();
    match line.char_indices().nth(30) {
        Some((end, _)) => format!("{}...", &line[..end]),
        None => line.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tries every text of up to seven of the characters that matter.
    #[test]
    fn pairs_agree_with_the_search_for_one_bracket() {
        const CHARACTERS: [char; 5] = ['(', ')', '{', '}', '"'];
        for length in 0..=7 {
            for number in 0..CHARACTERS.len().pow(length) {
                let digit = |place| number / CHARACTERS.len().pow(place) % CHARACTERS.len();
                let text: String = (0..length).map(|place| CHARACTERS[digit(place)]).collect();
                let pairs = Pairs::of(&text);
                for (at, _) in text.match_indices(['(', '{']) {
                    assert_eq!(pairs.closing(at), matching_bracket(&text, at, true), "{text}");
                }
            }
        }
    }
}
