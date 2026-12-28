//! The language's own words for things, for messages to authors.

use super::matcher::Wanted;
use super::{Kind, table};

/// How much of the author's own words a message repeats, in characters.
const QUOTED: usize = 40;

/// The start of a piece of the author's text, for quoting in a message.
pub(super) fn shorten(text: &str) -> String {
    match text.char_indices().nth(QUOTED) {
        Some((end, _)) => format!("{}...", &text[..end]),
        None => text.to_owned(),
    }
}

/// A word as an author writes it at the start of a bracket or on its own.
pub fn keyword(name: &str) -> String {
    let mut letters = name.chars();
    let first = letters.next().map(|c| c.to_ascii_lowercase());
    first.into_iter().chain(letters).collect()
}

/// The simple name of a class, such as `IntFunction`.
fn short(class: &str) -> &str {
    class.rsplit(['.', '$']).next().unwrap_or(class)
}

/// How an author writes a call of a class.
pub(super) fn in_brackets(class: &str) -> String {
    format!("({} ...)", keyword(short(class)))
}

/// What is wanted, in plain words.
pub(super) fn describe(Wanted { class, depth }: Wanted) -> String {
    let one = match short(class) {
        "IntFunction" | "IntConstant" | "Integer" | "int" | "DimFunction" | "DimConstant"
        | "FloatFunction" | "FloatConstant" | "Float" | "float" => "a number".to_owned(),
        "BooleanFunction" | "BooleanConstant" | "Boolean" | "boolean" => "a condition".to_owned(),
        "String" => "text in quotes".to_owned(),
        "RegionFunction" => "a set of sites".to_owned(),
        "IntArrayFunction" => "a list of numbers".to_owned(),
        "Moves" | "NonDecision" => "a move".to_owned(),
        "RangeFunction" => "a range".to_owned(),
        "GraphFunction" => "a board shape".to_owned(),
        "RoleType" => "a player, such as P1, Mover or Next".to_owned(),
        "Direction" | "AbsoluteDirection" | "DirectionFacing" => {
            "a direction, such as N, Forward or Orthogonal".to_owned()
        }
        "Item" => "a piece, board, hand or other equipment".to_owned(),
        "StartRule" => "a start rule, such as (place ...)".to_owned(),
        "EndRule" => "an end rule, such as (if ...)".to_owned(),
        "MetaRule" => "a rule for every move, such as (swap)".to_owned(),
        name => match table().class(class).map(|c| c.kind) {
            Some(Kind::Words) => one_of(class, name),
            Some(Kind::Concrete) => in_brackets(class),
            _ => format!("a kind of {}", spaced(name)),
        },
    };
    match depth {
        0 => one,
        1 => format!("a list in braces, each item {one}"),
        _ => format!("a list of lists in braces, each item {one}"),
    }
}

/// Lists the words of a small set, or names a large one.
fn one_of(class: &str, name: &str) -> String {
    let mut words = table().words_of(class);
    words.dedup();
    match words.as_slice() {
        [word] => format!("the word {word}"),
        [_, ..] if words.len() <= 8 => format!("one of {}", words.join(", ")),
        [one, two, three, ..] => {
            let kind = spaced(name.strip_suffix("Type").unwrap_or(name));
            format!("a {kind} word, such as {one}, {two} or {three}")
        }
        _ => format!("a {} word", spaced(name)),
    }
}

fn spaced(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_ascii_uppercase() && !out.is_empty() {
            out.push(' ');
        }
        out.push(c.to_ascii_lowercase());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn describes_types_in_plain_words() {
        let cases = [
            ("game.functions.ints.IntFunction", 0, "a number"),
            ("game.equipment.container.board.Board", 0, "(board ...)"),
            ("java.lang.String", 1, "a list in braces, each item text in quotes"),
        ];
        for (class, depth, words) in cases {
            assert_eq!(describe(Wanted { class, depth }), words);
        }
    }
}
