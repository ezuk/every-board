//! Text that remembers where each of its bytes came from.

use std::ops::Range;

/// Some bytes of one file. File 0 is the game, the others are the library's definition files.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Place {
    pub(super) file: u32,
    pub(super) start: u32,
    pub(super) end: u32,
}

/// Where a run of text came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Origin {
    file: u32,
    start: u32,
    /// Zero for copied text, which advances with the run. Otherwise the run was made up from this
    /// many bytes of the file.
    made_from: u32,
    /// The place that called the definition or option the run came out of.
    used: Option<Place>,
}

impl Origin {
    fn advanced(self, by: u32) -> Self {
        Self { start: if self.made_from == 0 { self.start + by } else { self.start }, ..self }
    }

    fn place(self, offset: u32) -> Place {
        match self.made_from {
            0 => {
                Place { file: self.file, start: self.start + offset, end: self.start + offset + 1 }
            }
            n => Place { file: self.file, start: self.start, end: self.start + n },
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Run {
    /// First byte of the run in the text. It ends where the next one starts.
    at: u32,
    origin: Origin,
}

/// Text with the origin of every byte.
#[derive(Clone, Debug, Default)]
pub(super) struct Text {
    string: String,
    runs: Vec<Run>,
}

/// Positions fit in 32 bits because every text is limited to a few megabytes.
fn position(at: usize) -> u32 {
    u32::try_from(at).unwrap_or(u32::MAX)
}

impl Text {
    /// A whole file read as Java reads it, line by line: every line ends in `\n`.
    pub(super) fn from_file(file: u32, content: &str) -> Self {
        let mut text = Self::default();
        let mut from = 0;
        while from < content.len() {
            let rest = &content[from..];
            let line = rest.find(['\r', '\n']).unwrap_or(rest.len());
            let ending: u32 = match &rest.as_bytes()[line..] {
                [b'\r', b'\n', ..] => 2,
                [] => 0,
                _ => 1,
            };
            let origin = Origin { file, start: position(from), made_from: 0, used: None };
            text.add(origin, &rest[..line]);
            let end = position(from + line);
            // A lone `\n` is copied, so that a file of them stays one run.
            let copied = rest.as_bytes().get(line) == Some(&b'\n');
            let made_from = if copied { 0 } else { ending.max(1) };
            text.add(Origin { start: end, made_from, ..origin }, "\n");
            from += line + ending as usize;
        }
        text
    }

    pub(super) fn as_str(&self) -> &str {
        &self.string
    }

    pub(super) fn len(&self) -> usize {
        self.string.len()
    }

    /// Adds `piece`, joining it to the last run when it carries straight on from it.
    fn add(&mut self, origin: Origin, piece: &str) {
        if piece.is_empty() {
            return;
        }
        let at = position(self.string.len());
        let carries_on = self.runs.last().is_some_and(|last| {
            origin.made_from == 0 && last.origin.advanced(at - last.at) == origin
        });
        if !carries_on {
            self.runs.push(Run { at, origin });
        }
        self.string.push_str(piece);
    }

    /// The run holding byte `at`.
    fn run_at(&self, at: usize) -> usize {
        self.runs.partition_point(|run| run.at as usize <= at).saturating_sub(1)
    }

    /// Appends part of another text.
    pub(super) fn append(&mut self, other: &Text, range: Range<usize>) {
        if range.is_empty() {
            return;
        }
        let mut index = other.run_at(range.start);
        let mut from = range.start;
        while from < range.end {
            let run = other.runs[index];
            let next = other.runs.get(index + 1).map_or(other.len(), |r| r.at as usize);
            let to = next.min(range.end);
            let origin = run.origin.advanced(position(from) - run.at);
            self.add(origin, &other.string[from..to]);
            from = to;
            index += 1;
        }
    }

    /// Appends text that no file holds, standing for the byte at `at` of `other`.
    pub(super) fn append_made(&mut self, piece: &str, other: &Text, at: usize) {
        let origin = other.origin(at);
        self.add(Origin { made_from: origin.made_from.max(1), ..origin }, piece);
    }

    /// Part of this text as a text of its own.
    pub(super) fn slice(&self, range: Range<usize>) -> Text {
        let mut part = Text::default();
        part.append(self, range);
        part
    }

    /// Replaces the bytes in `range` with `other`.
    pub(super) fn replace(&mut self, range: Range<usize>, other: &Text) {
        let first = self.runs.partition_point(|run| (run.at as usize) < range.start);
        let after = self.runs.partition_point(|run| (run.at as usize) <= range.end);
        // What is left of the run that the range ends in.
        let tail = (range.end < self.len()).then(|| {
            let run = self.runs[after - 1];
            run.origin.advanced(position(range.end) - run.at)
        });
        let start = position(range.start);
        let end = start + position(other.len());
        let old_end = position(range.end);
        for run in &mut self.runs[after..] {
            run.at = run.at - old_end + end;
        }
        let shifted = other.runs.iter().map(|run| Run { at: run.at + start, ..*run });
        let tail = tail.map(|origin| Run { at: end, origin });
        self.runs.splice(first..after, shifted.chain(tail));
        self.string.replace_range(range, &other.string);
    }

    pub(super) fn remove(&mut self, range: Range<usize>) {
        self.replace(range, &Text::default());
    }

    fn origin(&self, at: usize) -> Origin {
        let none = Origin { file: 0, start: 0, made_from: 0, used: None };
        let Some(run) = self.runs.get(self.run_at(at)) else { return none };
        run.origin.advanced(position(at).saturating_sub(run.at))
    }

    /// The place byte `at` came from, and the place that brought it here. A position at the end of
    /// the text stands for the last byte.
    pub(super) fn places(&self, at: usize) -> (Place, Option<Place>) {
        let origin = self.origin(at.min(self.len().saturating_sub(1)));
        (origin.place(0), origin.used)
    }

    /// Records that this text, where it has no user yet, was brought in by `user`.
    pub(super) fn set_used(&mut self, user: Place) {
        for run in &mut self.runs {
            run.origin.used.get_or_insert(user);
        }
    }

    /// Who to record as the user of text brought in at byte `at`: the outermost call.
    pub(super) fn user_at(&self, at: usize) -> Place {
        let (place, used) = self.places(at);
        used.unwrap_or(place)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_origins_through_replacements() {
        let mut text = Text::from_file(0, "abc\r\ndef");
        assert_eq!(text.as_str(), "abc\ndef\n");
        assert_eq!(text.places(4).0.start, 5);
        let other = Text::from_file(1, "XY");
        text.replace(1..5, &other);
        assert_eq!(text.as_str(), "aXY\nef\n");
        assert_eq!(text.places(1).0, Place { file: 1, start: 0, end: 1 });
        assert_eq!(text.places(4).0, Place { file: 0, start: 6, end: 7 });
        assert_eq!(text.slice(4..6).places(1).0.start, 7);
    }
}
