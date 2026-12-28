//! What a game says about itself: its story, rules, sources and credits.

use ludii_core::language::{Arg, Call};
use serde::{Deserialize, Serialize};

/// The texts that come with a game, without markup.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct About {
    /// Other names of the game.
    pub aliases: Vec<String>,
    /// What kind of game it is and where it comes from.
    pub description: String,
    /// How it is played.
    pub rules: String,
    /// Where it was played.
    pub origin: String,
    /// When it was made or first described.
    pub date: String,
    /// Who invented it.
    pub author: String,
    /// Who published it.
    pub publisher: String,
    /// Who wrote its description for Ludii.
    pub credit: String,
    /// What the description is based on.
    pub sources: Vec<Source>,
}

/// A book, article or page that a description is based on.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Source {
    /// How it is called.
    pub text: String,
    /// Its address on the web.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
}

impl About {
    /// Reads the `(info ...)` part of a game's metadata.
    pub fn new(metadata: Option<&Call>) -> Self {
        let mut about = Self::default();
        let info = metadata.and_then(|metadata| metadata.arg("info").call());
        for item in info.into_iter().flat_map(items) {
            let mut texts = vec![];
            item.args.iter().for_each(|arg| collect(arg, &mut texts));
            let field = match item.name() {
                "Aliases" => {
                    about.aliases.extend(texts.into_iter().map(plain));
                    continue;
                }
                "Source" => {
                    about.sources.extend(texts.into_iter().map(source));
                    continue;
                }
                "Description" => &mut about.description,
                "Rules" => &mut about.rules,
                "Origin" => &mut about.origin,
                "Date" => &mut about.date,
                "Author" => &mut about.author,
                "Publisher" => &mut about.publisher,
                "Credit" => &mut about.credit,
                _ => continue,
            };
            for text in texts {
                // A text that is only a link is a source.
                if matches!(item.name(), "Description" | "Rules") && is_link(text) {
                    about.sources.push(source(text));
                    continue;
                }
                let text = plain(text);
                if !field.is_empty() && !text.is_empty() {
                    field.push_str("\n\n");
                }
                field.push_str(&text);
            }
        }
        // Some authors give one text as both.
        if about.rules == about.description {
            about.rules.clear();
        }
        once(&mut about.aliases);
        once(&mut about.sources);
        about
    }

    /// The first sentence of the description, or of the rules if there is no description.
    pub fn summary(&self) -> &str {
        let text = if self.description.is_empty() { &self.rules } else { &self.description };
        let line = text.lines().next().unwrap_or_default();
        line[..sentence_end(line).unwrap_or(line.len())].trim_end_matches(':')
    }
}

/// Where the first sentence of a line ends, if more follows it. A quote or bracket that closes with the
/// sentence belongs to it.
pub(crate) fn sentence_end(line: &str) -> Option<usize> {
    let ends = line.match_indices(['.', '!', '?']).filter(|&(at, _)| at >= 20).map(|(at, _)| {
        let (before, rest) = line.split_at(at + 1);
        (before, rest.trim_start_matches(['\'', '"', ')', '\u{201d}', '\u{2019}']))
    });
    let mut ends = ends.filter(|(before, after)| {
        let starts = |c: char| c.is_uppercase() || matches!(c, '"' | '\'' | '(');
        let spaced = after.strip_prefix(' ').is_some_and(|next| next.starts_with(starts));
        // Some authors leave out the space between two sentences.
        let glued = after.starts_with(char::is_uppercase)
            && before.chars().rev().nth(1).is_some_and(char::is_lowercase);
        (spaced || glued) && !abbreviates(before)
    });
    ends.next().map(|(_, after)| line.len() - after.len())
}

/// Whether the full stop at the end of a text belongs to a short form, as in "St." or "a.k.a.".
fn abbreviates(before: &str) -> bool {
    const SHORT: [&str; 8] = ["St", "Mt", "Mr", "Dr", "vs", "ca", "cf", "approx"];
    let word = before.strip_suffix('.').and_then(|text| text.split([' ', '(']).next_back());
    word.is_some_and(|word| word.contains('.') || word.len() == 1 || SHORT.contains(&word))
}

/// Whether a whole text is one link on the web.
fn is_link(text: &str) -> bool {
    let text = text.trim();
    text.starts_with("<a ") && text.ends_with("</a>") && text.matches("<a ").count() == 1
}

/// Whether a line only draws a rule across the page.
fn is_divider(line: &str) -> bool {
    line.len() >= 4 && line.chars().all(|c| "-=_*/~".contains(c))
}

/// Drops what was already listed.
fn once<T: PartialEq>(list: &mut Vec<T>) {
    let mut kept: Vec<T> = vec![];
    for item in list.drain(..) {
        if !kept.contains(&item) {
            kept.push(item);
        }
    }
    *list = kept;
}

/// The items of an `(info ...)` call.
fn items(info: &Call) -> impl Iterator<Item = &Call> {
    info.args.iter().flat_map(|arg| match arg {
        Arg::List(items) => items.iter().filter_map(Arg::call).collect::<Vec<_>>(),
        Arg::Call(item) => vec![item],
        _ => vec![],
    })
}

/// Adds every text in an argument.
fn collect<'a>(arg: &'a Arg, texts: &mut Vec<&'a str>) {
    match arg {
        Arg::Text(text) => texts.push(text),
        Arg::List(items) => items.iter().for_each(|item| collect(item, texts)),
        _ => {}
    }
}

/// Removes markup, and writes characters that were written as entities.
fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(['<', '&', '\\']) {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let (shown, length) = match rest.as_bytes()[0] {
            b'<' => tag(rest),
            b'&' => entity(rest),
            // Authors write \" for a quotation mark and \n for a new line.
            _ => match rest.as_bytes().get(1) {
                Some(b'n') => (Some('\n'), 2),
                Some(b'"' | b'\'' | b'\\') => (None, 1),
                _ => (Some('\\'), 1),
            },
        };
        out.extend(shown);
        rest = &rest[length..];
        // What follows an escape stands for itself. No tag is this short.
        if shown.is_none() && length == 1 {
            let next = rest.chars().next();
            out.extend(next);
            rest = &rest[next.map_or(0, char::len_utf8)..];
        }
    }
    out.push_str(rest);
    let lines = out.lines().map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "));
    let lines = lines.filter(|line| !is_divider(line));
    lines.collect::<Vec<_>>().join("\n").trim().to_owned()
}

/// What a tag at the start of a text shows, and its length. A `<` that starts no tag shows itself.
fn tag(text: &str) -> (Option<char>, usize) {
    let is_tag = text[1..].starts_with(|c: char| c.is_ascii_alphabetic() || c == '/');
    match text.find('>').filter(|_| is_tag) {
        Some(end) => {
            let name = text[1..end].trim_matches('/').to_ascii_lowercase();
            let breaks = matches!(name.split_whitespace().next(), Some("br" | "p" | "li" | "div"));
            (breaks.then_some('\n'), end + 1)
        }
        None => (Some('<'), 1),
    }
}

/// The character that an entity at the start of a text stands for, and its length.
fn entity(text: &str) -> (Option<char>, usize) {
    let end = text.char_indices().take(12).find(|&(_, c)| c == ';').map(|(at, _)| at);
    let shown = end.and_then(|end| match &text[1..end] {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        "nbsp" => Some(' '),
        code => {
            let code = code.strip_prefix('#')?;
            let number = match code.strip_prefix(['x', 'X']) {
                Some(hex) => u32::from_str_radix(hex, 16).ok(),
                None => code.parse().ok(),
            };
            number.and_then(char::from_u32)
        }
    });
    match (shown, end) {
        (Some(shown), Some(end)) => (Some(shown), end + 1),
        _ => (Some('&'), 1),
    }
}

/// A source with the first address in it, if it has one that starts with `http`.
fn source(text: &str) -> Source {
    let start = text.find("http://").or_else(|| text.find("https://"));
    let link = start.map(|start| {
        let end = text[start..].find(['"', '\\', '<', '>', ' ', '\'']);
        text[start..].split_at(end.unwrap_or(text.len() - start)).0.to_owned()
    });
    let text = plain(text);
    Source { text: if text.is_empty() { link.clone().unwrap_or_default() } else { text }, link }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ludii_core::budget::Budget;
    use ludii_core::language::match_metadata;

    fn about(info: &str) -> About {
        let text = format!("(metadata (info {{ {info} }}))");
        About::new(match_metadata(&text, &Budget::unlimited()).expect("matches").as_ref())
    }

    #[test]
    fn collects_every_text() {
        let about = about(
            r#"(description "An old game. It is played in many places, mostly outdoors. More.")
               (aliases {"One" "Two"}) (credit "A") (credit "B") (rules "Move.")"#,
        );
        assert_eq!(about.aliases, ["One", "Two"]);
        assert_eq!((about.credit.as_str(), about.rules.as_str()), ("A\n\nB", "Move."));
        assert_eq!(about.summary(), "An old game. It is played in many places, mostly outdoors.");
        assert_eq!(About::new(None), About::default());
    }

    #[test]
    fn a_summary_is_one_whole_sentence() {
        let summary = |text: &str| {
            let about = About { description: text.into(), ..About::default() };
            about.summary().to_owned()
        };
        let island = "It was seen on the island of St. Lucia. Then more.";
        assert_eq!(summary(island), "It was seen on the island of St. Lucia.");
        let known = "In Buffalo Chess, a.k.a. Bison, one side defends. More.";
        assert_eq!(summary(known), "In Buffalo Chess, a.k.a. Bison, one side defends.");
        let glued = "One of the most productive inventors.The game is new.";
        assert_eq!(summary(glued), "One of the most productive inventors.");
        let quoted = "It has one rule: 'A stone never stands alone.' It is new.";
        assert_eq!(summary(quoted), "It has one rule: 'A stone never stands alone.'");
        assert_eq!(summary("A game on an open board:"), "A game on an open board");
        let bare = About { rules: "Move a stone. Win.".into(), ..About::default() };
        assert_eq!(bare.summary(), "Move a stone. Win.");
    }

    #[test]
    fn lists_an_alias_or_source_once() {
        let about = about(r#"(aliases {"One" "One"}) (source "Murray.") (source "Murray.")"#);
        assert_eq!((about.aliases.len(), about.sources.len()), (1, 1));
    }

    #[test]
    fn a_text_that_is_only_a_link_is_a_source() {
        let about = about(
            r#"(description "<a href=\"https://example.org\" />Wikipedia Page</a>")
               (rules "//--------\nMove.")"#,
        );
        assert_eq!((about.description.as_str(), about.rules.as_str()), ("", "Move."));
        assert_eq!(about.sources[0].link.as_deref(), Some("https://example.org"));
    }

    #[test]
    fn finds_the_address_of_a_source() {
        let about = about(
            r#"(source "<a href=\"https://example.org/a_(b)\" class=\"c\" />Example</a>")
               (source "Murray 1951: 12.")"#,
        );
        assert_eq!(about.sources[0].text, "Example");
        assert_eq!(about.sources[0].link.as_deref(), Some("https://example.org/a_(b)"));
        assert_eq!(about.sources[1], Source { text: "Murray 1951: 12.".into(), link: None });
    }

    #[test]
    fn removes_markup_but_not_signs() {
        assert_eq!(
            plain("a <b>bold</b>  move<br/>if 1 < 2 &amp; 3 &#62; 2"),
            "a bold move\nif 1 < 2 & 3 > 2"
        );
        assert_eq!(plain("AT&T; <"), "AT&T; <");
        assert_eq!(plain(r#"say \"so\"\nthen é"#), "say \"so\"\nthen é");
        assert_eq!(plain("&"), "&");
        assert_eq!(plain("\\"), "\\");
    }
}
