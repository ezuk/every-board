//! One place for both apps to send commands to, as text.
//!
//! A command and its answer are JSON. The website sends them to a Worker and the iPhone app to a
//! background thread. `fixtures/protocol` holds one example of each, which the tests of both apps
//! read as well.

mod command;
mod reply;
mod report;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, PoisonError};

use ludii_ai::Search;
use ludii_core::budget::{Budget, CancelFlag};
use ludii_core::error::{Error, ErrorKind, Stage};
use ludii_core::game::Match;
use ludii_core::text::{self, Library, Selection, Source};

use crate::Session;
use crate::chance::{Dice, Luck};
use crate::load::{self, Origin, Title};
use crate::pack::Pack;
use crate::scene::Preferences;
use crate::scene::Scene;
use crate::session::{Act, Save};
use crate::tutor::Facts;
use command::{Command, Header, Source as ChanceSource, Start, Which};
use reply::{Failure, GamePage, Hello, Played, Problem, Reply, Thought};

/// The number of the format of commands and answers.
pub const PROTOCOL: u32 = 1;
/// The largest command that is read, in bytes. A save can hold a whole game text.
const LARGEST: usize = 16 << 20;
/// Work allowed for loading a game, restoring a save or going back to an earlier position.
const LOADING: u64 = 1 << 36;
/// Work allowed for one move.
const MOVING: u64 = 1 << 34;
/// What a button of a tutorial may cost, which includes looking for an ending to show.
const COACHING: u64 = 1 << 28;

/// The games, and everything being played.
#[derive(Debug)]
pub struct Engine {
    pack: Pack,
    library: Library,
    tables: BTreeMap<u32, Table>,
    last: u32,
    stopper: Stopper,
    /// Whether the next command is to fail on purpose.
    #[cfg(feature = "testing")]
    doomed: bool,
}

/// Stops whatever an [`Engine`] is doing, from another thread.
#[derive(Clone, Debug, Default)]
pub struct Stopper(Arc<Mutex<CancelFlag>>);

/// A session and what the app has been told about it.
#[derive(Debug)]
struct Table {
    session: Session<Luck>,
    shown: Shown,
    /// The search of the computer for one revision, with the chance that it plays with.
    search: Option<(u64, Search, Dice)>,
}

/// The parts of scenes that an app already has.
#[derive(Debug, Default)]
struct Shown {
    round: Option<usize>,
    drawings: BTreeSet<String>,
}

impl Stopper {
    /// Stops the command that is being carried out. Does nothing between commands.
    pub fn stop(&self) {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).cancel();
    }

    /// A new switch for the next command.
    fn arm(&self) -> CancelFlag {
        let flag = CancelFlag::new();
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = flag.clone();
        flag
    }
}

impl Engine {
    /// Reads the pack that comes with the apps.
    pub fn new(pack: &[u8]) -> Result<Self, Error> {
        let pack = Pack::read(pack)?;
        let library = pack.library()?;
        let (tables, stopper) = (BTreeMap::new(), Stopper::default());
        Ok(Self {
            pack,
            library,
            tables,
            last: 0,
            stopper,
            #[cfg(feature = "testing")]
            doomed: false,
        })
    }

    /// What stops a command from another thread.
    pub fn stopper(&self) -> Stopper {
        self.stopper.clone()
    }

    /// Carries out one command. Whatever is wrong with it comes back as part of the answer, and
    /// leaves every session as it was.
    pub fn answer(&mut self, request: &str) -> String {
        let cancel = self.stopper.arm();
        let header = serde_json::from_str::<Header>(request).ok();
        let result = read(request, header.as_ref()).and_then(|command| self.run(command, &cancel));
        write(&Reply::new(header.map(|header| header.request), result))
    }

    fn run(&mut self, command: Command, cancel: &CancelFlag) -> Result<Played, Failure> {
        let moving = || Budget::new(MOVING, cancel.clone());
        // Earlier positions may have to be played again, as those of a save are.
        let replaying = || Budget::new(LOADING, cancel.clone());
        #[cfg(feature = "testing")]
        if std::mem::take(&mut self.doomed) {
            crate::testing::panic();
        }
        match command {
            Command::Hello => Ok(Played::Hello(Hello::new(&self.pack))),
            Command::Library => {
                let games = self.pack.games.iter().map(|entry| entry.listing.clone());
                Ok(Played::Library {
                    games: games.collect(),
                    first: self.pack.first.clone(),
                    known: self.pack.known.clone(),
                })
            }
            Command::Page { game, options, ruleset } => {
                let selection = Selection { options, ruleset };
                self.page(&game, selection, cancel).map(Box::new).map(Played::Page)
            }
            Command::Open(start) => self.open(start, cancel),
            Command::Learn(start) => self.learn(start, cancel),
            Command::Coach { which, act } => self.coach(which, act, cancel),
            Command::Restore { save } => self.restore(&save, cancel),
            #[cfg(feature = "testing")]
            Command::Digest { session } => {
                let session = &self.table_of(session)?.session;
                Ok(Played::Digest { digest: crate::testing::digest(session) })
            }
            #[cfg(feature = "testing")]
            Command::Board { game, choice } => {
                let (source, library) = self.find(&game)?;
                let budget = Budget::new(LOADING, cancel.clone());
                let digest = crate::testing::boards::digest(source, &choice, &library, &budget)?;
                Ok(Played::Digest { digest })
            }
            #[cfg(feature = "testing")]
            Command::Panic { later: false } => crate::testing::panic(),
            #[cfg(feature = "testing")]
            Command::Panic { later: true } => {
                self.doomed = true;
                Ok(Played::Done {})
            }
            Command::Close { session } => {
                self.tables.remove(&session);
                Ok(Played::Done {})
            }
            Command::View { which, coordinates } => {
                let table = self.table(which)?;
                table.shown = Shown::default();
                if let Some(coordinates) = coordinates {
                    table.session.prefer(Preferences { coordinates, dyed: true });
                }
                self.view(which.session)
            }
            Command::Touch { which, panel, x, y, reach } => {
                let at = crate::scene::shape::pos(x, y);
                self.decide(which, |session| session.touch_within(panel, at, reach, &moving()))
            }
            Command::Pick { which, panel, spot } => {
                self.decide(which, |session| session.touch_spot(panel, spot, &moving()))
            }
            Command::Play { which, choice } => {
                self.decide(which, |session| session.play(choice, &moving()))
            }
            Command::Look(which) => self.change(which, |session| {
                session.look();
                Ok(())
            }),
            Command::Undo(which) => self.change(which, |session| session.undo(&replaying())),
            Command::Redo(which) => self.change(which, |session| session.redo(&replaying())),
            Command::Restart { which, seed } => {
                let dice = Luck::Fair(Dice::new(seed.0));
                self.change(which, |session| session.restart(dice, &moving()))
            }
            Command::Seats { which, seats } => self.change(which, |session| {
                session.set_seats(&seats);
                Ok(())
            }),
            Command::Think { which, seed, work, finish } => {
                self.think(which, seed.0, work, finish, cancel)
            }
            Command::Save { session } => {
                let session = &mut self.table_of(session)?.session;
                let no_dice =
                    || Failure::new(Problem::Refused, "A game with listed chance cannot be saved");
                let save = session.save_with(session.first_dice().dice().ok_or_else(no_dice)?);
                Ok(Played::Save { save: Box::new(save), picture: session.picture() })
            }
            Command::History { session } => {
                Ok(Played::History { turns: self.table_of(session)?.session.history() })
            }
            Command::Report(told) => {
                let hello = Hello::new(&self.pack);
                let session = match told.session {
                    Some(session) => Some(&mut self.table_of(session)?.session),
                    None => None,
                };
                let report = told.write(&hello, session);
                Ok(Played::Report { name: report.name, text: report.text })
            }
            Command::Recall { session, decisions } => {
                let table = self.table_of(session)?;
                let scene = table.session.recall(decisions, &replaying())?;
                let none = || Failure::new(Problem::Refused, "That position cannot be shown");
                // The app shows this apart from the game, so it gets everything.
                Ok(Played::Recall { scene: scene.ok_or_else(none)? })
            }
        }
    }

    /// The text of a game, and what it can refer to.
    fn find<'a>(&'a self, game: &'a Origin) -> Result<(Source<'a>, Library), Failure> {
        match game {
            Origin::Pack(id) => {
                let missing = || Failure::new(Problem::Missing, "There is no such game here");
                Ok((self.pack.game(id).ok_or_else(missing)?, self.library.clone()))
            }
            Origin::Own { file, definitions } => {
                let mut library = self.library.clone();
                for definition in definitions {
                    library.add_definition(&definition.name, &definition.text)?;
                }
                Ok((Source { name: &file.name, text: &file.text }, library))
            }
        }
    }

    /// What a game says about itself, without building it.
    fn page(
        &self,
        game: &Origin,
        selection: Selection,
        cancel: &CancelFlag,
    ) -> Result<GamePage, Failure> {
        let budget = Budget::new(LOADING, cancel.clone());
        let (source, library) = self.find(game)?;
        let menu = text::menu(source, &budget)?;
        let text = text::expand(source, &selection, &library, &budget)?;
        let about = load::about(&text, &budget);
        let title = Title::read(source.name, &text, &library, &budget);
        Ok(GamePage::new(title, about, &menu, selection, source.text))
    }

    fn open(&mut self, start: Start, cancel: &CancelFlag) -> Result<Played, Failure> {
        let Start { game, options, ruleset, seats, luck } = start;
        let budget = Budget::new(LOADING, cancel.clone());
        let selection = Selection { options, ruleset };
        let (dice, map) = match luck {
            ChanceSource::Seed(seed) => {
                let mut dice = Dice::new(seed.0);
                let map = dice.split();
                (Luck::Fair(dice), map)
            }
            #[cfg(feature = "testing")]
            ChanceSource::Chance(listed) => (Luck::Listed(listed), crate::testing::map()),
        };
        let (source, library) = self.find(&game)?;
        let loaded = load::load(game.clone(), source, selection, &library, map, &budget)?;
        let session = Session::new(Arc::new(loaded), seats, dice, &budget)?;
        self.seat(session)
    }

    /// Opens a game as a tutorial.
    fn learn(&mut self, start: Start, cancel: &CancelFlag) -> Result<Played, Failure> {
        let Start { game, options, ruleset, seats: _, luck } = start;
        let budget = Budget::new(LOADING, cancel.clone());
        let selection = Selection { options, ruleset };
        let (dice, map, own) = match luck {
            ChanceSource::Seed(seed) => {
                let mut dice = Dice::new(seed.0);
                let (map, own) = (dice.split(), dice.split());
                (Luck::Fair(dice), map, own)
            }
            #[cfg(feature = "testing")]
            ChanceSource::Chance(listed) => {
                (Luck::Listed(listed), crate::testing::map(), Dice::new([1; 32]))
            }
        };
        let (source, library) = self.find(&game)?;
        let reading = load::Reading::new(source, &selection, &library, &budget)?;
        // What is taught of a match is its first game.
        let first = Match::round_names(&reading.call).into_iter().next();
        let call = match first {
            Some(round) => load::Reading::of_round(round, &library, &budget)?.call,
            None => reading.call,
        };
        let loaded = load::load(game.clone(), source, selection, &library, map, &budget)?;
        if loaded.game.games().any(|game| game.layout.features().players == 0) {
            let why = "Nobody takes turns in this game, so there is no playing it to learn";
            return Err(Failure::new(Problem::Refused, why));
        }
        let facts = Arc::new(Facts::new(&loaded, &call));
        let mut session = Session::new(Arc::new(loaded), vec![], dice, &budget)?;
        session.teach(facts, own);
        self.seat(session)
    }

    fn coach(&mut self, which: Which, act: Act, cancel: &CancelFlag) -> Result<Played, Failure> {
        let budget = Budget::new(COACHING, cancel.clone());
        self.change(which, |session| session.coach(act, &budget))
    }

    fn restore(&mut self, save: &Save, cancel: &CancelFlag) -> Result<Played, Failure> {
        save.check()?;
        let budget = Budget::new(LOADING, cancel.clone());
        let (source, library) = self.find(&save.game)?;
        let (game, map) = (save.game.clone(), save.map.clone());
        let loaded = load::load(game, source, save.selection(), &library, map, &budget)?;
        let session = Session::restore(Arc::new(loaded), save, &budget)?;
        self.seat(session)
    }

    /// Gives a new session a number and shows it.
    fn seat(&mut self, mut session: Session<Luck>) -> Result<Played, Failure> {
        session.prefer(Preferences { dyed: true, ..Preferences::default() });
        self.last += 1;
        self.tables.insert(self.last, Table { session, shown: Shown::default(), search: None });
        self.view(self.last)
    }

    fn table_of(&mut self, session: u32) -> Result<&mut Table, Failure> {
        let missing = || Failure::new(Problem::Missing, "That game is not open any more");
        self.tables.get_mut(&session).ok_or_else(missing)
    }

    /// The session, if it is still as the app saw it when it sent the command.
    fn table(&mut self, which: Which) -> Result<&mut Table, Failure> {
        let table = self.table_of(which.session)?;
        match which.revision {
            Some(revision) if revision != table.session.revision() => {
                Err(Failure::new(Problem::Stale, "The game has moved on since then"))
            }
            _ => Ok(table),
        }
    }

    /// Changes a session and shows it. If something goes wrong it stays as it was.
    fn change(
        &mut self,
        which: Which,
        change: impl FnOnce(&mut Session<Luck>) -> Result<(), Error>,
    ) -> Result<Played, Failure> {
        change(&mut self.table(which)?.session)?;
        self.view(which.session)
    }

    /// A change that a person makes by choosing, which has to be that person's turn.
    fn decide(
        &mut self,
        which: Which,
        change: impl FnOnce(&mut Session<Luck>) -> Result<(), Error>,
    ) -> Result<Played, Failure> {
        if self.table(which)?.session.waits_for_computer() {
            return Err(Failure::new(Problem::Refused, "It is the computer's turn"));
        }
        self.change(which, change)
    }

    fn view(&mut self, session: u32) -> Result<Played, Failure> {
        let table = self.table_of(session)?;
        let mut view = table.session.view();
        let round = table.session.trial().round();
        table.shown.trim(&mut view.scene, round);
        let loaded = table.session.loaded();
        Ok(Played::View { session, name: loaded.name.clone(), view: Box::new(view) })
    }

    /// Lets the computer think for a while. With `finish` it makes the best move found so far.
    fn think(
        &mut self,
        which: Which,
        seed: [u8; 32],
        work: u64,
        finish: bool,
        cancel: &CancelFlag,
    ) -> Result<Played, Failure> {
        let table = self.table(which)?;
        let session = &mut table.session;
        if !session.waits_for_computer() {
            return Err(Failure::new(Problem::Refused, "It is not the computer's turn"));
        }
        let revision = session.revision();
        let (search, dice) = match table.search.take() {
            Some((at, search, dice)) if at == revision => (search, dice),
            _ => (Search::new(session.mover().unwrap_or(1)), Dice::new(seed)),
        };
        let (_, search, dice) = table.search.insert((revision, search, dice));
        let game = &session.loaded().game;
        search.think(game, session.trial(), dice, work, cancel);
        if cancel.is_cancelled() {
            return Err(Error::new(ErrorKind::Cancelled, Stage::Playing, "Stopped").into());
        }
        if !finish {
            let done = search.is_done(game, session.trial());
            return Ok(Played::Thinking(Thought { playouts: search.playouts(), done }));
        }
        let nothing = || {
            let message = "The computer sees no way to solve this from here";
            Failure::new(Problem::Refused, message)
        };
        let choice = search.best(game, session.trial()).ok_or_else(nothing)?;
        session.play(choice, &Budget::new(MOVING, cancel.clone()))?;
        // A search that has solved a puzzle goes on with it.
        table.search = table.search.take().and_then(|(_, mut search, dice)| {
            search.go_on().then_some((session.revision(), search, dice))
        });
        self.view(which.session)
    }
}

/// The answer to a command that made the engine itself fail. The app should go on from its last save.
pub fn broken(request: &str) -> String {
    let header = serde_json::from_str::<Header>(request).ok();
    let failure = Failure::new(Problem::Broken, "Something went wrong inside the engine");
    write(&Reply::new(header.map(|header| header.request), Err(failure)))
}

fn write(reply: &Reply) -> String {
    serde_json::to_string(reply)
        .unwrap_or_else(|_| r#"{"v":1,"request":null,"ok":false}"#.to_owned())
}

fn read(request: &str, header: Option<&Header>) -> Result<Command, Failure> {
    if request.len() > LARGEST {
        return Err(Failure::new(Problem::Request, "The command is too long"));
    }
    if header.is_some_and(|header| header.v != PROTOCOL) {
        let message = format!("This engine speaks version {PROTOCOL}");
        return Err(Failure::new(Problem::Request, message));
    }
    serde_json::from_str(request)
        .map_err(|why| Failure::new(Problem::Request, format!("The command cannot be read: {why}")))
}

impl Shown {
    /// Takes out what the app already has, and remembers what it gets now.
    fn trim(&mut self, scene: &mut Scene, round: usize) {
        scene.complete = self.round != Some(round);
        if scene.complete {
            *self = Self { round: Some(round), drawings: BTreeSet::new() };
        } else {
            scene.panels.iter_mut().for_each(|panel| panel.backdrop = None);
        }
        scene.drawings.retain(|drawing| self.drawings.insert(drawing.name.clone()));
    }
}
