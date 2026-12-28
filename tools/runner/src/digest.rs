//! Short forms of the traces that are committed. A digest stands in for each large value.

use std::path::Path;

use crate::json::Json;
use crate::reference;

/// The values of a turn or end line that a short trace holds only the digest of.
const LARGE: [&str; 3] = ["legal", "containers", "owned"];

/// Writes a trace again with a digest in place of each large value.
pub(crate) fn shorten(from: &str, to: &str) -> Result<bool, String> {
    let text = reference::read(Path::new(from))?;
    let mut short = String::new();
    for line in text.lines() {
        let mut value = Json::read(line).map_err(|problem| format!("{from}: {problem}"))?;
        if let Json::Object(entries) = &mut value {
            let large = entries.iter_mut().filter(|(name, _)| LARGE.contains(&name.as_str()));
            large.for_each(|(_, value)| *value = digest(value));
        }
        short.push_str(&format!("{value}\n"));
    }
    std::fs::write(to, short).map_err(|e| format!("{to}: {e}"))?;
    Ok(true)
}

/// The length of a list and the 64-bit FNV-1a hash of its text.
fn digest(value: &Json) -> Json {
    let hash = value.to_string().bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3)
    });
    Json::object([
        ("count", value.list().len().into()),
        ("digest", Json::Text(format!("{hash:016x}"))),
    ])
}

/// Whether a value of a trace is only the digest of Java's value.
pub(crate) fn is_digest(value: &Json) -> bool {
    value.get("digest").is_some()
}

/// Compares a value with the digest of Java's.
pub(crate) fn same(what: &str, ours: &Json, java: &Json) -> Result<(), String> {
    let ours = digest(ours);
    if ours == *java {
        return Ok(());
    }
    let again = "Trace the game again to see how";
    Err(format!("{what} differs from the digest of Java's: ours {ours}, Java's {java}. {again}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_digest_is_the_length_and_the_published_hash() {
        // The hash of "[]", worked out apart from this code.
        let empty = Json::List(vec![]);
        assert_eq!(digest(&empty).to_string(), r#"{"count":0,"digest":"09612b07b5ecb5a5"}"#);
        let one: Json = [7].into_iter().collect();
        assert!(is_digest(&digest(&one)) && !is_digest(&one));
        same("a list", &one, &digest(&one)).unwrap();
        same("a list", &one, &digest(&empty)).unwrap_err();
    }
}
