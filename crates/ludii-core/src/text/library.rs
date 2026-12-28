//! The definitions and games that a text may refer to.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use super::defines::{self, Define};
use super::files::{File, Files, Job};
use super::tracked::Text;
use super::{MAX_TEXT, Source};
use crate::budget::Budget;
use crate::error::{Error, ErrorKind, Stage};
use crate::order::by_number;

/// The files a game may use, all supplied by the caller.
#[derive(Clone, Debug, Default)]
pub struct Library {
    files: Arc<Vec<Arc<File>>>,
    /// Shared definitions, by file name.
    shared: BTreeMap<String, Define>,
    /// Settings for computer players, by the name they are asked for under.
    players: BTreeMap<String, Define>,
    /// Games by path, without the extension.
    games: BTreeMap<String, String>,
}

/// A shared definition.
#[derive(Clone, Copy, Debug)]
pub struct Definition<'a> {
    /// What games call it.
    pub name: &'a str,
    /// The path of its file.
    pub file: &'a str,
    /// The whole file, with the comments of its author.
    pub content: &'a str,
    /// How many arguments it uses.
    pub takes: usize,
}

impl Library {
    /// A library with nothing in it.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a `.def` file. `name` is its path, such as `def/rules/play/moves/StepToEmpty.def`.
    ///
    /// A file whose name ends in `_ai.def` holds settings for a computer player and is only used by
    /// a game that asks for it. Leaving such files out is fine.
    pub fn add_definition(&mut self, name: &str, content: &str) -> Result<(), Error> {
        if content.len() > MAX_TEXT {
            let message = format!("The definition file {name} is too large");
            return Err(Error::new(ErrorKind::TooLarge, Stage::Expanding, message));
        }
        let file = Arc::new(File { name: name.to_owned(), content: content.to_owned() });
        let mut files = self.files.to_vec();
        files.push(file.clone());
        let number = u32::try_from(files.len()).unwrap_or(u32::MAX);
        let files = Files { game: file, definitions: Arc::new(files) };
        let budget = Budget::unlimited();
        let job = Job::new(files, &budget);
        let define = defines::read_file(&job, &Text::from_file(number, content))?;
        self.files = job.files.definitions;

        let file_name = name.rsplit(['/', '\\']).next().unwrap_or(name);
        match file_name.strip_suffix(".def").filter(|stem| stem.ends_with("_ai")) {
            Some(player) => self.players.insert(player.to_owned(), define),
            None => self.shared.insert(name.to_owned(), define),
        };
        Ok(())
    }

    /// Adds a game that a match may name. `name` is its path without `.lud`.
    pub fn add_game(&mut self, name: &str, content: &str) {
        self.games.insert(name.to_owned(), content.to_owned());
    }

    /// The game a match means by `name`: one with that file name, else the one with the shortest
    /// path that ends in it. Case does not matter.
    pub fn game(&self, name: &str) -> Option<Source<'_>> {
        let wanted = name.to_lowercase();
        let mut best: Option<(&String, &String)> = None;
        for (path, text) in &self.games {
            let lower = path.to_lowercase();
            if lower.rsplit('/').next() == Some(&wanted) {
                return Some(Source { name: path, text });
            }
            if lower.ends_with(&wanted) && best.is_none_or(|(best, _)| path.len() < best.len()) {
                best = Some((path, text));
            }
        }
        best.map(|(name, text)| Source { name, text })
    }

    /// The shared definitions, by the paths of their files.
    pub fn definitions(&self) -> impl Iterator<Item = Definition<'_>> {
        let files = self.files.iter().filter_map(|file| Some((self.shared.get(&file.name)?, file)));
        files.map(|(define, file)| Definition {
            name: define.name.trim_matches('"'),
            file: &file.name,
            content: &file.content,
            takes: define.takes(),
        })
    }

    pub(super) fn files(&self) -> Arc<Vec<Arc<File>>> {
        self.files.clone()
    }

    /// The shared definitions in the order Java applies them, which is that of its hash table.
    pub(super) fn shared(&self) -> Vec<&Define> {
        // Files are read in the order of their paths. A name that comes again replaces the earlier
        // definition but keeps its place.
        let mut order: Vec<&Define> = vec![];
        let mut places = HashMap::new();
        for define in self.shared.values() {
            match places.get(&define.name) {
                Some(&place) => order[place] = define,
                None => {
                    places.insert(&define.name, order.len());
                    order.push(define);
                }
            }
        }
        let mut size = 16;
        while order.len() * 4 > size * 3 {
            size *= 2;
        }
        by_number(order, |define| {
            let step = |hash: u32, unit| hash.wrapping_mul(31).wrapping_add(u32::from(unit));
            let hash = define.name.encode_utf16().fold(0, step);
            (hash ^ (hash >> 16)) as usize & (size - 1)
        })
    }

    pub(super) fn player(&self, name: &str) -> Option<&Define> {
        self.players.get(name)
    }
}
