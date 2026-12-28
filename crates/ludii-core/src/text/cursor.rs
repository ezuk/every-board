//! A text in the middle of having one definition applied to it.

use super::files::Job;
use super::scan::{find, matching_bracket};
use super::tracked::Text;
use crate::error::Error;

/// The text while one definition is applied to it: what is finished, then what is still to do.
/// Replacing calls in one long string would move the rest of it every time.
#[derive(Default)]
pub(super) struct Cursor {
    pub(super) done: Text,
    pub(super) rest: Text,
    /// Bytes of `rest` that have been moved to `done` or replaced.
    pub(super) taken: usize,
    /// Where in `rest` to look for the next call.
    pub(super) from: usize,
    /// What follows `rest`, nearest last, with how much of each is taken. A replacement that holds
    /// further calls is read on its own, without moving everything after it.
    later: Vec<(Text, usize)>,
    /// Bytes still to do in `later`.
    waiting: usize,
}

impl Cursor {
    /// Starts on `text`. A call at the very start of a text is never found.
    pub(super) fn new(text: Text) -> Self {
        Self { rest: text, from: 1, ..Self::default() }
    }

    pub(super) fn len(&self) -> usize {
        self.done.len() + self.rest.len() - self.taken + self.waiting
    }

    fn pop_later(&mut self) -> Option<(Text, usize)> {
        let (text, taken) = self.later.pop()?;
        self.waiting -= text.len() - taken;
        Some((text, taken))
    }

    /// The next call of `name`, moving on through `later` as each text is used up.
    pub(super) fn next(&mut self, job: &Job, name: &str) -> Result<Option<usize>, Error> {
        loop {
            let found = find(self.rest.as_str(), name, self.from);
            let reached = found.map_or(self.rest.len(), |at| at + name.len());
            job.scan(reached.saturating_sub(self.from))?;
            if found.is_some() {
                return Ok(found);
            }
            let Some((rest, taken)) = self.pop_later() else { return Ok(None) };
            self.take(self.rest.len());
            (self.rest, self.taken, self.from) = (rest, taken, taken);
        }
    }

    /// Moves everything before `to` to `done`.
    pub(super) fn take(&mut self, to: usize) {
        self.done.append(&self.rest, self.taken..to);
        self.taken = to;
    }

    /// Moves the bracket that `done` ends with back to `rest`, and says where it is there. `at` is
    /// the first byte after it.
    pub(super) fn take_back_bracket(&mut self, at: usize) -> usize {
        let last = self.done.len() - 1..self.done.len();
        let mut bracket = self.done.slice(last.clone());
        self.done.remove(last);
        if at > 0 && self.rest.as_str().as_bytes()[at - 1] == b'(' {
            return at - 1;
        }
        // It was the end of a replacement, which is no longer in `rest`.
        bracket.append(&self.rest, at..self.rest.len());
        (self.rest, self.taken) = (bracket, 0);
        0
    }

    /// The bracket that closes the one at `at`, bringing in what follows if the call runs on past
    /// the replacement it starts in.
    pub(super) fn closing(&mut self, job: &Job, at: usize) -> Result<Option<usize>, Error> {
        loop {
            let end = matching_bracket(self.rest.as_str(), at, true);
            job.scan(end.unwrap_or(self.rest.len()) - at)?;
            if end.is_some() {
                return Ok(end);
            }
            let Some((later, taken)) = self.pop_later() else { return Ok(None) };
            self.rest.append(&later, taken..later.len());
        }
    }

    /// Reads `body`, which stands for the bytes of `rest` up to `after`, before going on.
    pub(super) fn enter(&mut self, body: Text, after: usize) {
        self.waiting += self.rest.len() - after;
        let rest = std::mem::replace(&mut self.rest, body);
        self.later.push((rest, after));
        (self.taken, self.from) = (0, 1);
    }

    /// The whole text.
    pub(super) fn finish(mut self) -> Text {
        self.take(self.rest.len());
        while let Some((rest, taken)) = self.pop_later() {
            self.done.append(&rest, taken..rest.len());
        }
        self.done
    }
}
