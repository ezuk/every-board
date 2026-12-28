//! The automatic display check: whether what a game gives the apps to paint is right.
//!
//! It plays the first recording of a game and inspects the scenes on the way. Every
//! position gets the cheap checks, and the opening, the middle and the end get all of them. Games
//! with secrets are inspected for every viewer. The position is read straight from the engine, so
//! nothing here relies on the drawing code to say what should be there.
//!
//! `docs/TESTING.md` says what each check asks for and why.

mod labels;
mod layout;
mod looks;
mod marks;
mod numbers;
mod picture;
mod pieces;
mod position;
#[cfg(test)]
mod trial;
mod writing;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::time::Instant;

use ludii_app::Session;
use ludii_app::picker::Offer;
use ludii_app::scene::Scene;
use ludii_app::session::{PlayerView, View};
use ludii_core::budget::{Budget, CancelFlag};
use ludii_core::chance::Chance;
use ludii_core::game::Flags;
use ludii_core::play::Move;
use ludii_core::text::Library;

use crate::{pack, recording, reference, replay, suite, touch};
use position::{Position, Site, Viewer};

/// Far more work than any single move needs.
const WORK: u64 = 1 << 32;

/// One way in which what is painted can be wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Cause {
    NotFinite,
    NoSize,
    NoBackdrop,
    NoOutline,
    PanelMissing,
    NoDrawing,
    Invisible,
    PieceMissing,
    Buried,
    PieceExtra,
    CountMissing,
    Leak,
    Outside,
    SameLook,
    NoLabel,
    SameLabel,
    WrongLabel,
    SpotMissing,
    WrongMark,
    HiddenMark,
    SpotsCoincide,
    TouchMisses,
    TextTooWide,
    Unreadable,
    SitesTooSmall,
    SceneTooLarge,
    Unsteady,
}

impl Cause {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::NotFinite => "a number is not finite",
            Self::NoSize => "a panel has no size",
            Self::NoBackdrop => "a panel has no backdrop",
            Self::NoOutline => "an outline is empty",
            Self::PanelMissing => "a board, hand, deck or dice are not shown",
            Self::NoDrawing => "a piece names a drawing that is not there",
            Self::Invisible => "a picture is empty or too small to see",
            Self::PieceMissing => "a piece is not shown on its site",
            Self::Buried => "a piece under others in a stack is not shown",
            Self::PieceExtra => "a picture stands where there is no piece to see",
            Self::CountMissing => "the number of pieces on a site is not written",
            Self::Leak => "something the viewer may not know is shown",
            Self::Outside => "something reaches outside its panel",
            Self::SameLook => "pieces that differ look the same",
            Self::NoLabel => "a label is empty",
            Self::SameLabel => "two places or choices have the same label",
            Self::WrongLabel => "a label does not say what is on its site",
            Self::SpotMissing => "a site cannot be touched or read out",
            Self::WrongMark => "the places marked for a touch are not those that can be chosen",
            Self::HiddenMark => "a mark of play cannot be seen under the pieces",
            Self::SpotsCoincide => "spots of two sites coincide",
            Self::TouchMisses => "touching a spot reaches another place",
            Self::TextTooWide => "text is wider than its place",
            Self::Unreadable => "a mark or part of a piece covers something written",
            Self::SitesTooSmall => "sites are too small for a finger on a phone",
            Self::SceneTooLarge => "a scene is too large to send",
            Self::Unsteady => "the same position gives another scene",
        }
    }
}

/// What was found in one game, with the first example of each kind.
#[derive(Debug, Default)]
pub(crate) struct Findings(BTreeMap<Cause, String>);

impl Findings {
    fn add(&mut self, cause: Cause, example: impl FnOnce() -> String) {
        self.0.entry(cause).or_insert_with(example);
    }

    /// Takes over what was found in one scene, and says whose scene it was.
    fn take(&mut self, found: Self, viewer: Viewer) {
        for (cause, example) in found.0 {
            self.add(cause, || example + &viewer.whose());
        }
    }
}

/// Everything learnt about one game.
#[derive(Debug, Default)]
pub(crate) struct Report {
    pub(crate) findings: Findings,
    /// Why the game could not be played to the end of its first recording.
    pub(crate) unplayed: Option<String>,
    /// How large the smallest site is on a phone at the closest zoom, in points.
    smallest: Option<f32>,
    /// The bytes of the largest scene, as JSON.
    largest: usize,
    /// How long the check took.
    seconds: f64,
}

/// What the check remembers from one position of a game to the next.
#[derive(Debug, Default)]
struct Inspector {
    report: Report,
    /// The pictures and labels of the game and the pieces they have stood for.
    memory: pieces::Memory,
    /// Where each viewer sees pieces in this position, and saw them before the last move.
    seen: HashMap<Viewer, HashSet<Site>>,
    seen_before: HashMap<Viewer, HashSet<Site>>,
}

/// What a scene is inspected for.
struct Task<'a> {
    viewer: Viewer,
    players: &'a [PlayerView],
    /// What the viewer can choose now.
    offer: Offer,
    thorough: bool,
}

impl Inspector {
    /// Inspects the scene that one viewer gets.
    fn scene<C: Chance + Clone>(
        &mut self,
        session: &mut Session<C>,
        scene: &Scene,
        task: Task<'_>,
    ) {
        let painter = session.painter();
        let position = Position::of(session, task.viewer, task.players);
        let mut found = Findings::default();
        layout::cheap(&position, scene, &mut found);
        writing::check(scene, &mut found);
        marks::check(scene, &mut found);
        let before = self.seen_before.get(&task.viewer);
        layout::marks(&position, before, scene, &task.offer, &mut found);
        self.seen.insert(task.viewer, position.seen());
        pieces::check(&position, &painter, scene, &mut self.memory, &mut found);
        self.report.findings.take(found, task.viewer);
        if task.thorough {
            layout::thorough(&painter, scene, &mut self.report);
        }
    }

    /// Inspects what the app shows now, and returns it.
    fn view<C: Chance + Clone>(
        &mut self,
        session: &mut Session<C>,
        viewer: Viewer,
        thorough: bool,
    ) -> View {
        let view = session.view();
        self.report.findings.words(&view);
        let offer = if view.pass_to.is_some() { Offer::default() } else { session.offer() };
        let task = Task { viewer, players: &view.players, offer, thorough };
        self.scene(session, &view.scene, task);
        view
    }

    /// Inspects everything that can be seen of the position as it is. In a game with secrets the
    /// player who chooses takes the device on the way.
    fn position<C: Chance + Clone>(&mut self, session: &mut Session<C>, thorough: bool) {
        self.seen_before = std::mem::take(&mut self.seen);
        let secret = has_secrets(session) && !session.trial().is_over();
        let mover = session.mover().and_then(|mover| usize::try_from(mover).ok());
        let player = mover.filter(|_| secret).map_or(Viewer::All, Viewer::Player);
        let passing = secret && session.view().pass_to.is_some();
        let viewer = if passing { Viewer::Nobody } else { player };
        let view = self.view(session, viewer, thorough);
        if thorough {
            let again = session.view().scene;
            if json(&again) != json(&view.scene) {
                self.report.findings.add(Cause::Unsteady, || "asked twice in a row".into());
            }
        }
        if !secret {
            return;
        }
        if passing {
            session.look();
            self.view(session, player, thorough);
        }
        for player in 1..=session.seats().len() {
            let scene = session.scene_of(player);
            let (viewer, offer) = (Viewer::Player(player), Offer::default());
            let task = Task { viewer, players: &view.players, offer, thorough };
            self.scene(session, &scene, task);
        }
    }

    /// Adds what only shows over the whole game.
    fn finish(mut self) -> Report {
        self.memory.looks.judge(&mut self.report.findings);
        self.report
    }
}

/// Whether the players of the present round keep things from each other.
fn has_secrets<C: Chance + Clone>(session: &Session<C>) -> bool {
    let flags = session.loaded().game.game(session.trial()).flags;
    flags.has(Flags::HIDDEN) || flags.has(Flags::SIMULTANEOUS)
}

/// The bytes of a scene as an app gets it.
fn json(scene: &Scene) -> Vec<u8> {
    serde_json::to_vec(scene).unwrap_or_default()
}

/// Inspects a game at its opening and, as far as it can be played, after every turn of its first
/// recording. Fails if the game cannot even be drawn.
pub(crate) fn inspect(name: &str, library: &Library) -> Result<Report, String> {
    let mut inspector = Inspector::default();
    let paths = recording::paths(name);
    let recording = match paths.first() {
        Some(path) => recording::load(path)?,
        None => recording::Recording::default(),
    };
    let playable = match paths.first() {
        Some(_) => touch::session(name, &recording, library),
        None => Err("there is no recording to play".into()),
    };
    let mut session = match playable {
        Ok(session) => session,
        Err(problem) => {
            inspector.report.unplayed = Some(problem);
            let mut session = touch::opening(name, library)?;
            inspector.position(&mut session, true);
            return Ok(inspector.finish());
        }
    };
    let first = session.view().scene;
    inspector.position(&mut session, true);
    if json(&touch::session(name, &recording, library)?.view().scene) != json(&first) {
        inspector.report.findings.add(Cause::Unsteady, || "loaded twice".into());
    }
    let turns = touch::turns(&session, &recording);
    for (number, java) in turns.iter().enumerate() {
        if let Err(problem) = advance(&mut session, java) {
            inspector.report.unplayed = Some(format!("move {}: {problem}", number + 1));
            break;
        }
        let thorough = number + 1 == turns.len() || number + 1 == turns.len() / 2;
        inspector.position(&mut session, thorough);
    }
    Ok(inspector.finish())
}

/// Makes one recorded move. Whether it can be made by touch is the business of another step.
fn advance<C: Chance + Clone>(session: &mut Session<C>, java: &Move) -> Result<(), String> {
    let budget = || Budget::new(WORK, CancelFlag::new());
    let game = &session.loaded().game;
    let java = replay::as_written_today(java, game, session.trial());
    for choice in replay::choose(game, session.trial(), &java, session.dice(), &budget())? {
        if has_secrets(session) {
            session.look();
        }
        session.play(choice, &budget()).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Whether a game passes, and if not, all the reasons.
pub(crate) fn check(name: &str, library: &Library) -> Result<(), String> {
    let report = inspect(name, library)?;
    if let Some(problem) = report.unplayed {
        return Err(format!("cannot be played: {problem}"));
    }
    let causes: Vec<_> = report.findings.0.keys().map(|cause| cause.name()).collect();
    if causes.is_empty() { Ok(()) } else { Err(causes.join("; ")) }
}

/// Inspects every game that can be drawn, or those whose names hold one of some texts, and prints
/// how many games each cause is found in. Writes every example to `target/checks/display.tsv`, with
/// the games that cannot be drawn or played. Succeeds if nothing is wrong.
///
/// Games that cannot be played yet are inspected at their opening, which the scoreboard does not do.
pub(crate) fn survey(wanted: &[&str]) -> Result<bool, String> {
    let library = pack::library()?;
    let mut games = reference::games()?;
    games.retain(|game| wanted.is_empty() || wanted.iter().any(|text| game.contains(text)));
    let reports = suite::map(&games, |game| {
        let start = Instant::now();
        let mut report = inspect(game, &library)?;
        report.seconds = start.elapsed().as_secs_f64();
        Ok(report)
    })?;
    let mut rows = String::new();
    let mut row = |game: &str, cause: &str, example: &str| {
        rows += &format!("{game}\t{cause}\t{}\n", example.replace(['\n', '\t'], " "));
    };
    let mut drawn: Vec<(&String, &Report)> = vec![];
    let mut causes = BTreeMap::<Cause, (usize, usize)>::new();
    for (game, report) in games.iter().zip(&reports) {
        let report = match report {
            Ok(report) => report,
            Err(problem) => {
                row(game, "cannot be drawn", problem);
                continue;
            }
        };
        drawn.push((game, report));
        if let Some(problem) = &report.unplayed {
            row(game, "cannot be played", problem);
        }
        for (&cause, example) in &report.findings.0 {
            let counts = causes.entry(cause).or_default();
            counts.0 += 1;
            counts.1 += usize::from(report.unplayed.is_none());
            row(game, cause.name(), example);
        }
    }
    let played = drawn.iter().filter(|(_, report)| report.unplayed.is_none());
    let right = played.clone().filter(|(_, report)| report.findings.0.is_empty()).count();
    let played = played.count();
    println!("{} of {} games can be drawn, {played} can be played", drawn.len(), games.len());
    println!("{right} of those have nothing wrong");
    println!("games  playable  cause");
    for (cause, (all, playable)) in &causes {
        println!("{all:>5}{playable:>10}  {}", cause.name());
    }
    worst(&drawn);
    suite::report("display", &rows)?;
    Ok(right == games.len() && !games.is_empty())
}

/// Prints the boards with the smallest sites and the largest scene.
fn worst(drawn: &[(&String, &Report)]) {
    let mut small: Vec<_> =
        drawn.iter().filter_map(|(game, report)| Some((report.smallest?, game))).collect();
    small.sort_by(|a, b| a.0.total_cmp(&b.0));
    println!("Smallest sites on a phone at the closest zoom, in points:");
    for (size, game) in small.iter().take(8) {
        println!("{size:>7.1}  {game}");
    }
    let mut large: Vec<_> = drawn.iter().map(|(game, report)| (report.largest, game)).collect();
    large.sort_by_key(|&(bytes, _)| std::cmp::Reverse(bytes));
    let mut slow: Vec<_> = drawn.iter().map(|(game, report)| (report.seconds, game)).collect();
    slow.sort_by(|a, b| b.0.total_cmp(&a.0));
    let all: f64 = slow.iter().map(|(seconds, _)| seconds).sum();
    println!("Seconds of work in all: {all:.0}. Slowest:");
    for (seconds, game) in slow.iter().take(8) {
        println!("{seconds:>7.1}  {game}");
    }
    println!("Largest scenes, in bytes:");
    for (bytes, game) in large.iter().take(5) {
        println!("{bytes:>9}  {game}");
    }
}
