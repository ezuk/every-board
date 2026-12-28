//! What a bare word or quoted text can stand for, as in Java's `ArgTerminal`.

use std::sync::LazyLock;

use super::{Arg, Class, Word, table};

const INTS: [&str; 4] = [
    "game.functions.ints.IntConstant",
    "game.functions.dim.DimConstant",
    "java.lang.Integer",
    "int",
];
const FLOATS: [&str; 3] = ["game.functions.floats.FloatConstant", "java.lang.Float", "float"];
const BOOLS: [&str; 3] =
    ["game.functions.booleans.BooleanConstant", "java.lang.Boolean", "boolean"];
const TEXT: &str = "java.lang.String";

const OFF: [Word; 2] = [
    Word { class: "game.functions.ints.count.CountSiteType", name: "Off" },
    Word { class: TRACK_STEP, name: "Off" },
];
const END: [Word; 1] = [Word { class: TRACK_STEP, name: "End" }];
const TRACK_STEP: &str = "game.types.board.TrackStepType";

/// The readings of one word.
pub(super) enum Meaning {
    /// A whole number, which can also be read as a fraction unless it is a name such as `Off`.
    Int(i32, Option<f32>),
    Float(f32),
    Bool(bool),
    /// One of these fixed words, in the order to try.
    Words(&'static [Word]),
    /// Nothing at all.
    Nothing,
}

/// Upper cases the first letter, as names are listed in the table.
pub(super) fn capital(word: &str) -> String {
    let mut letters = word.chars();
    let first = letters.next().map(|c| c.to_ascii_uppercase());
    first.into_iter().chain(letters).collect()
}

/// Reads a bare word.
pub(super) fn meaning(word: &str) -> Meaning {
    if let Some(value) = table().constant(word) {
        return Meaning::Int(value, float(word));
    }
    let name = capital(word);
    let words = match name.as_str() {
        // The table leaves out the words that are spelled like named numbers. Written with a small
        // letter they are still words.
        "Off" => &OFF[..],
        "End" => &END,
        _ => table().words(&name),
    };
    if !words.is_empty() {
        return Meaning::Words(words);
    }
    if table().constructs(&name).next().is_some() {
        return Meaning::Nothing;
    }
    if let Ok(value) = word.parse() {
        return Meaning::Int(value, float(word));
    }
    if word.eq_ignore_ascii_case("true") || word.eq_ignore_ascii_case("false") {
        return Meaning::Bool(word.eq_ignore_ascii_case("true"));
    }
    float(word).map_or(Meaning::Nothing, Meaning::Float)
}

/// Reads a number as Java's `Float.parseFloat` does, leaving out its hexadecimal form.
fn float(word: &str) -> Option<f32> {
    let unsigned = word.strip_prefix(['+', '-']).unwrap_or(word);
    match unsigned {
        "Infinity" if word.starts_with('-') => Some(f32::NEG_INFINITY),
        "Infinity" => Some(f32::INFINITY),
        "NaN" => Some(f32::NAN),
        _ => {
            let digits = word.strip_suffix(['f', 'F', 'd', 'D']).unwrap_or(word);
            // Rust also accepts "inf" and "nan", which Java does not.
            let numeric = digits.bytes().all(|b| b.is_ascii_digit() || b"+-.eE".contains(&b));
            numeric.then(|| digits.parse().ok()).flatten()
        }
    }
}

/// The classes of [`INTS`], [`FLOATS`], [`BOOLS`] and [`TEXT`], looked up once.
struct Plain {
    ints: Vec<&'static Class>,
    floats: Vec<&'static Class>,
    bools: Vec<&'static Class>,
    text: Vec<&'static Class>,
}

static PLAIN: LazyLock<Plain> = LazyLock::new(|| {
    let find = |names: &[&str]| names.iter().filter_map(|name| table().class(name)).collect();
    Plain { ints: find(&INTS), floats: find(&FLOATS), bools: find(&BOOLS), text: find(&[TEXT]) }
});

fn any(classes: &[&Class], wanted: &str) -> bool {
    classes.iter().any(|class| class.fits(wanted))
}

impl Meaning {
    /// The value as an argument of type `class`.
    pub(super) fn as_class(&self, class: &str) -> Option<Arg> {
        let float = |value| any(&PLAIN.floats, class).then_some(Arg::Float(value));
        match *self {
            Self::Int(value, _) if any(&PLAIN.ints, class) => Some(Arg::Int(value)),
            Self::Int(_, value) => value.and_then(float),
            Self::Float(value) => float(value),
            Self::Bool(value) => any(&PLAIN.bools, class).then_some(Arg::Bool(value)),
            Self::Words(words) => {
                let fits = |word: &&Word| table().class(word.class).is_some_and(|c| c.fits(class));
                words.iter().find(fits).copied().map(Arg::Word)
            }
            Self::Nothing => None,
        }
    }
}

/// Quoted text as an argument of type `class`.
pub(super) fn text_as(text: &str, class: &str) -> Option<Arg> {
    any(&PLAIN.text, class).then(|| Arg::Text(text.to_owned()))
}

/// Whether [`text_as`] would succeed.
pub(super) fn takes_text(class: &str) -> bool {
    any(&PLAIN.text, class)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_numbers_as_java_does() {
        assert_eq!(float("1f"), Some(1.0));
        assert_eq!(float(".5"), Some(0.5));
        assert_eq!(float("-Infinity"), Some(f32::NEG_INFINITY));
        for word in ["inf", "infinity", "nan", "e", "1-2", "--1"] {
            assert_eq!(float(word), None, "{word}");
        }
    }

    #[test]
    fn a_name_for_a_number_is_never_a_word() {
        assert!(matches!(meaning("Off"), Meaning::Int(-1, None)));
        assert!(matches!(meaning("off"), Meaning::Words(_)));
        assert!(matches!(meaning("Infinity"), Meaning::Int(1_000_000_000, Some(_))));
        assert!(matches!(meaning("TRUE"), Meaning::Bool(true)));
        assert!(matches!(meaning("equipment"), Meaning::Nothing));
    }
}
