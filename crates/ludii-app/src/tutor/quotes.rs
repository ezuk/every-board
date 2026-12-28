//! Picks sentences from the rules text that comes with a game, to be quoted as they stand.

use crate::about::{About, sentence_end};

/// A longer quote than this is not read.
const LONGEST: usize = 240;

/// The rules text of a game, one sentence or clause at a time.
#[derive(Clone, Debug, Default)]
pub(crate) struct Quotes {
    sentences: Vec<String>,
}

/// Words that a sentence about how a game ends uses.
const ENDING: [&str; 10] =
    ["win", "wins", "winner", "won", "goal", "object", "objective", "aim", "draw", "loses"];

impl Quotes {
    pub(crate) fn new(about: &About) -> Self {
        let mut sentences = vec![];
        for line in about.rules.lines() {
            let mut rest = line.trim();
            while !rest.is_empty() {
                let end = sentence_end(rest).unwrap_or(rest.len());
                let (first, after) = rest.split_at(end);
                sentences.push(first.trim().to_owned());
                rest = after.trim_start();
            }
        }
        Self { sentences }
    }

    /// Up to two sentences about how the game is won.
    pub(crate) fn about_winning(&self) -> Option<String> {
        let wanted: Vec<&str> = self
            .sentences
            .iter()
            .map(String::as_str)
            .filter(|sentence| ENDING.iter().any(|word| has_word(sentence, word)))
            .collect();
        // What is said last is most often the answer.
        let from = wanted.len().saturating_sub(2);
        let joined = wanted[from..].join(" ");
        let one = wanted.last().map(|&sentence| sentence.to_owned());
        Some(joined).filter(|text| fits(text)).or(one).filter(|text| fits(text))
    }

    /// The first sentence that says plainly how pieces are moved or put down.
    pub(crate) fn about_moving(&self) -> Option<String> {
        const DOES: [&str; 6] = ["move", "moves", "moving", "place", "places", "placing"];
        const WHAT: [&str; 6] = ["piece", "pieces", "player", "players", "counter", "counters"];
        let found = self.sentences.iter().find(|sentence| {
            // Exceptions and special cases do not say how things are usually done.
            !has_word(sentence, "not")
                && !sentence.starts_with("If ")
                && DOES.iter().any(|word| has_word(sentence, word))
                && WHAT.iter().any(|word| has_word(sentence, word))
        });
        found.filter(|text| fits(text)).cloned()
    }

    /// The first sentence about sowing.
    pub(crate) fn about_sowing(&self) -> Option<String> {
        const SOWS: [&str; 4] = ["sow", "sows", "sowing", "sown"];
        let found =
            self.sentences.iter().find(|sentence| SOWS.iter().any(|word| has_word(sentence, word)));
        found.filter(|text| fits(text)).cloned()
    }

    /// What the text says about a piece by name.
    pub(crate) fn about_piece(&self, name: &str) -> Option<String> {
        const DOES: [&str; 8] =
            ["move", "moves", "can", "jump", "capture", "slide", "step", "take"];
        let plural = format!("{name}s");
        let clauses = self.sentences.iter().flat_map(|sentence| sentence.split(';'));
        let found = clauses.map(str::trim).find(|clause| {
            (has_word(clause, name) || has_word(clause, &plural))
                && DOES.iter().any(|word| has_word(clause, word))
        })?;
        // What leads up to the name is left out, as in "Pieces differ: Rooks can ...".
        let at = found.to_ascii_lowercase().find(&name.to_ascii_lowercase()).unwrap_or(0);
        let start = found[..at].rfind(": ").map_or(0, |colon| colon + 2);
        Some(found[start..].trim_end_matches('.').to_owned()).filter(|text| fits(text))
    }

    /// The first sentence about taking turns.
    pub(crate) fn about_turns(&self) -> Option<String> {
        const TURNS: [&str; 5] = ["turn", "turns", "alternate", "alternately", "alternating"];
        let found = self
            .sentences
            .iter()
            .find(|sentence| TURNS.iter().any(|word| has_word(sentence, word)));
        found.filter(|text| fits(text)).cloned()
    }
}

fn fits(text: &str) -> bool {
    !text.is_empty() && text.len() <= LONGEST
}

/// Whether a text has a word, whatever its capitals.
fn has_word(text: &str, word: &str) -> bool {
    text.split(|c: char| !c.is_alphanumeric()).any(|other| other.eq_ignore_ascii_case(word))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quotes(rules: &str) -> Quotes {
        Quotes::new(&About { rules: rules.into(), ..About::default() })
    }

    #[test]
    fn finds_the_sentences_that_speak_of_a_thing() {
        let chess = quotes(
            "Played on a board. Pawns (8): can move one space forward; Rooks (2): can move any \
             number of spaces. Player wins when they checkmate the other player's king.",
        );
        let rook = chess.about_piece("rook").expect("told");
        assert_eq!(rook, "Rooks (2): can move any number of spaces");
        let goal = chess.about_winning().expect("told");
        assert_eq!(goal, "Player wins when they checkmate the other player's king.");
        assert_eq!(chess.about_piece("queen"), None);
        assert_eq!(quotes("").about_winning(), None);
    }
}
