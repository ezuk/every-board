//! Colours that authors name.

use ludii_core::language::Arg;

use crate::scene::shape::Colour;

/// The colour that an argument names, if it names one. `Hidden` is fully see-through.
pub(super) fn colour(arg: &Arg) -> Option<Colour> {
    let call = arg.call().filter(|call| call.name() == "Colour")?;
    let part = |name| match call.arg(name) {
        Arg::Int(part) => Some((*part).clamp(0, 255) as u8),
        _ => None,
    };
    if let (Some(r), Some(g), Some(b)) = (part("r"), part("g"), part("b")) {
        return Some(Colour { rgb: [r, g, b], alpha: part("a").unwrap_or(255) });
    }
    match (call.arg("hexCode"), call.arg("type")) {
        (Arg::Text(code), _) => hex(code),
        (_, Arg::Word(word)) => named(word.name),
        _ => None,
    }
}

/// Reads `#RRGGBB`, with or without the first sign.
fn hex(code: &str) -> Option<Colour> {
    let digits = code.trim().trim_start_matches('#');
    let digits = Some(digits).filter(|digits| digits.len() == 6)?;
    u32::from_str_radix(digits, 16).ok().map(Colour::hex)
}

/// The colour that has a name in the language.
fn named(name: &str) -> Option<Colour> {
    const NAMES: [(&str, u32); 46] = [
        ("BabyBlue", 0x7FBFFF),
        ("Black", 0x000000),
        ("BlackSabbath", 0x000020),
        ("Blue", 0x007FFF),
        ("Bronze", 0xCD7F32),
        ("Brown", 0x8B4513),
        ("Burgundy", 0x3F0000),
        ("Cream", 0xFFFFE6),
        ("Cyan", 0x00FFFF),
        ("Dark", 0x1E1E1E),
        ("DarkBlue", 0x00007F),
        ("DarkBrown", 0x654321),
        ("DarkGreen", 0x007F00),
        ("DarkGrey", 0x646464),
        ("DarkRed", 0x7F0000),
        ("DeepPurple", 0x7F007F),
        ("Gold", 0xD4AF37),
        ("Green", 0x00C800),
        ("Grey", 0x969696),
        ("GunMetal", 0x2C3539),
        ("HumanDark", 0x6C563C),
        ("HumanLight", 0xCCB68C),
        ("IceBlue", 0xB7E2E4),
        ("KingCrimson", 0xDC143C),
        ("LightBlue", 0x7FBFFF),
        ("LightGreen", 0x7FFF7F),
        ("LightGrey", 0xC8C8C8),
        ("LightOrange", 0xFFBF00),
        ("LightRed", 0xFF7F7F),
        ("LightTan", 0xFAC864),
        ("Magenta", 0xFF00FF),
        ("Orange", 0xFF7F00),
        ("Pink", 0xFF00FF),
        ("PinkFloyd", 0xFF4B96),
        ("Purple", 0x7F007F),
        ("Red", 0xFF0000),
        ("Silver", 0xC0C0C0),
        ("TangerineDream", 0xF28500),
        ("Turquoise", 0x007F7F),
        ("VeryDarkBrown", 0x322110),
        ("VeryDarkGrey", 0x323232),
        ("VeryLightBlue", 0xCDEAED),
        ("VeryLightGrey", 0xE6E6E6),
        ("White", 0xFFFFFF),
        ("Yellow", 0xFFF500),
        ("Hidden", 0x000000),
    ];
    let (_, rgb) = NAMES.iter().find(|(known, _)| *known == name)?;
    let colour = Colour::hex(*rgb);
    Some(if name == "Hidden" { colour.faded(0) } else { colour })
}

#[cfg(test)]
mod tests {
    use ludii_core::language::table;

    use super::*;

    #[test]
    fn every_name_in_the_language_is_a_colour() {
        let names = table().words_of("metadata.graphics.util.colour.UserColourType");
        assert_eq!(names.len(), 46);
        for name in names {
            assert!(named(name).is_some(), "{name}");
        }
    }

    #[test]
    fn colours_written_as_digits_are_read() {
        assert_eq!(hex("#ff8001"), Some(Colour::hex(0xFF8001)));
        assert_eq!(hex("00000a"), Some(Colour::hex(0x00000A)));
        assert_eq!(hex("#12"), None);
        assert_eq!(hex("nothing"), None);
    }
}
