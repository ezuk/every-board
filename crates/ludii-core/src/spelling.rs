//! Finds the name that an author probably meant.

/// The choice closest to `word`, if one is close enough to be a likely slip. Capitals do not count.
pub fn nearest<'a>(word: &str, choices: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    nearest_of(word, &choices.collect::<Vec<_>>())
}

fn nearest_of<'a>(word: &str, choices: &[&'a str]) -> Option<&'a str> {
    // A single letter is close to every other one.
    let allowed = if word.len() < 2 { 0 } else { 1 + word.len() / 5 };
    let scored = choices.iter().filter(|choice| choice.len().abs_diff(word.len()) <= allowed);
    let lower = word.to_ascii_lowercase();
    let scored = scored.map(|&choice| (distance(&lower, &choice.to_ascii_lowercase()), choice));
    scored.min().filter(|(distance, _)| *distance <= allowed).map(|(_, choice)| choice)
}

/// The number of letters to add, remove, change or swap to turn one word into the other.
fn distance(a: &str, b: &str) -> usize {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    // The rows for the two shorter starts of `a`.
    let mut before = vec![0; b.len() + 1];
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for i in 0..a.len() {
        let mut next = vec![i + 1; b.len() + 1];
        for j in 0..b.len() {
            let change = row[j] + usize::from(a[i] != b[j]);
            next[j + 1] = change.min(row[j + 1] + 1).min(next[j] + 1);
            if i > 0 && j > 0 && a[i] == b[j - 1] && a[i - 1] == b[j] {
                next[j + 1] = next[j + 1].min(before[j - 1] + 1);
            }
        }
        before = std::mem::replace(&mut row, next);
    }
    row[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suggests_close_words_only() {
        let choices = ["To", "Board", "Piece"];
        assert_eq!(nearest("too", choices.into_iter()), Some("To"));
        assert_eq!(nearest("baord", choices.into_iter()), Some("Board"));
        assert_eq!(nearest("zebra", choices.into_iter()), None);
        assert_eq!(nearest("x", ["D", "E"].into_iter()), None);
    }
}
