//! What there is to paint of a game, and a sample of games that has something of everything.

use std::collections::BTreeSet;
use std::fs;

use ludii_app::scene::shape::{Colour, Dash, Ink, Role, Shape, Step, Stroke, pos};
use ludii_app::scene::{Drawing, Preferences, Scene, Sprite, Use};
use ludii_core::budget::Budget;
use ludii_core::chance::Chance;
use ludii_core::text::Library;

use super::Art;
use crate::recording::Recording;
use crate::{pack, reference, suite, touch};

/// The games of the usual tests.
const SAMPLE: &str = "fixtures/painting.txt";
/// How many decisions are made before a game is painted in play.
const DECISIONS: usize = 9;

/// What of a game is painted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Moment {
    /// The table when the game begins.
    Opening,
    /// The table after some moves, with a piece picked if that can be done.
    Play,
    /// The board in the library.
    Picture,
}

impl Moment {
    pub(super) const ALL: [Self; 3] = [Self::Opening, Self::Play, Self::Picture];

    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Opening => "opening",
            Self::Play => "in play",
            Self::Picture => "picture",
        }
    }
}

/// What to paint of a game. Nothing if there is no board.
pub(super) fn art(game: &str, moment: Moment, library: &Library) -> Result<Option<Art>, String> {
    let mut session = match moment {
        Moment::Play => touch::session(game, &Recording::default(), library)?,
        Moment::Opening | Moment::Picture => touch::opening(game, library)?,
    };
    session.prefer(Preferences { dyed: true, ..Preferences::default() });
    if moment == Moment::Play {
        play(&mut session)?;
    }
    session.look();
    let scene = session.view().scene;
    if moment == Moment::Picture {
        return Ok(scene.picture().map(Art::Picture));
    }
    Ok(Some(Art::Scene(Box::new(still(scene)))))
}

/// Makes some moves, always the same ones, and picks something up.
pub(crate) fn play<C: Chance + Clone>(session: &mut ludii_app::Session<C>) -> Result<(), String> {
    let budget = Budget::unlimited();
    for number in 0..DECISIONS {
        let chooser = session.chooser();
        let moves = session.trial().legal().iter().enumerate();
        let moves = moves.filter(|(_, m)| chooser.is_none_or(|player| m.mover == player));
        let moves: Vec<_> = moves.map(|(choice, _)| choice).collect();
        if moves.is_empty() || session.trial().is_over() {
            break;
        }
        let choice = moves[(number * 7 + 3) % moves.len()];
        session.play(choice, &budget).map_err(|e| e.to_string())?;
    }
    for _ in 0..3 {
        session.look();
        let view = session.view();
        let panels = view.scene.panels.iter().enumerate();
        let mut open = panels.flat_map(|(panel, shown)| {
            let open = shown.spots.iter().filter(|spot| spot.usable == Use::Open);
            open.map(move |spot| (panel, spot.at))
        });
        let Some((panel, at)) = open.next().filter(|_| !view.picked && !view.over) else { break };
        session.touch(panel, at, &budget).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// A scene without what is not painted: where pieces came from and what can be touched.
fn still(mut scene: Scene) -> Scene {
    for panel in &mut scene.panels {
        panel.spots.clear();
        panel.pieces.iter_mut().for_each(|piece| piece.from = None);
    }
    scene
}

/// A made-up table with large letters of every kind, which no game has: thin, bold, with a line around
/// them, in the colour of labels, and on pieces that are turned.
pub(super) fn letters(library: &Library) -> Result<Art, String> {
    let opening = art("board/war/replacement/checkmate/chess/Chess", Moment::Opening, library)?;
    let Some(Art::Scene(mut scene)) = opening else { return Err("chess has no table".into()) };
    let ink = Colour::hex(0x203040);
    let large = |x: f32, rim: Option<Ink>, bold: bool, ink: Ink| Shape::Text {
        text: "E".into(),
        at: pos(x, 20.0),
        size: 18.0,
        ink,
        rim,
        bold,
    };
    scene.panels.truncate(1);
    let board = &mut scene.panels[0];
    (board.width, board.height) = (120.0, 80.0);
    board.backdrop = None;
    board.under = vec![
        large(18.0, None, false, Role::Label.into()),
        large(46.0, None, true, ink.into()),
        large(74.0, Some(Colour::hex(0xB3261E).into()), false, ink.into()),
        large(102.0, Some(Colour::hex(0xB3261E).into()), true, ink.into()),
    ];
    board.over.clear();
    let piece = board.pieces.first().cloned().ok_or("chess has no pieces")?;
    let turned = [0.0, 45.0, 90.0, 150.0, 270.0].into_iter().enumerate();
    board.pieces = turned
        .map(|(number, turn)| {
            let at = pos(15.0 + 22.5 * number as f32, 58.0);
            Sprite { drawing: "letter".into(), at, size: 18.0, turn, from: None, ..piece.clone() }
        })
        .collect();
    let letter = Shape::text("I", pos(0.0, -0.25), 0.8, ink);
    scene.drawings = vec![Drawing { name: "letter".into(), shapes: vec![letter], body: None }];
    Ok(Art::Scene(scene))
}

/// The games of the usual tests.
pub(super) fn sample() -> Result<Vec<String>, String> {
    let list = reference::read(&reference::root().join(SAMPLE))?;
    Ok(list.lines().filter(|line| !line.is_empty()).map(str::to_owned).collect())
}

/// Chooses the sample again if `accept`. Otherwise fails if the present one leaves something out.
pub(super) fn choose(accept: bool) -> Result<bool, String> {
    let (games, library) = (reference::games()?, pack::library()?);
    let found = suite::map(&games, |game| features(game, &library))?;
    let mut all = vec![];
    for (game, found) in games.iter().zip(found) {
        all.push((game, found.map_err(|problem| format!("{game}: {problem}"))?));
    }
    let everything: BTreeSet<_> = all.iter().flat_map(|(_, found)| found).cloned().collect();
    if !accept {
        let sample = sample()?;
        let has = |(game, _): &&(&String, _)| sample.contains(game);
        let held: BTreeSet<_> =
            all.iter().filter(has).flat_map(|(_, found)| found).cloned().collect();
        let missing: Vec<_> = everything.difference(&held).cloned().collect();
        println!("{} games have {} of {} features", sample.len(), held.len(), everything.len());
        missing.iter().for_each(|feature| println!("no game of the sample has {feature}"));
        return Ok(missing.is_empty());
    }
    let (mut left, mut chosen) = (everything.clone(), BTreeSet::new());
    while !left.is_empty() {
        let gain = |(game, found): &&(&String, BTreeSet<String>)| {
            (found.intersection(&left).count(), std::cmp::Reverse(game.len()))
        };
        let (game, found) = all.iter().max_by_key(gain).ok_or("there are no games")?;
        chosen.insert((*game).clone());
        left.retain(|feature| !found.contains(feature));
    }
    let list: String = chosen.iter().map(|game| format!("{game}\n")).collect();
    fs::write(reference::root().join(SAMPLE), list).map_err(|e| e.to_string())?;
    println!("{} games have all {} features", chosen.len(), everything.len());
    Ok(true)
}

/// Everything about a game that is painted in a way of its own.
fn features(game: &str, library: &Library) -> Result<BTreeSet<String>, String> {
    let mut found = styles(&pack::load_first(game, |_| Ok(<_>::default()), library)?.reading.text);
    for moment in Moment::ALL {
        match art(game, moment, library)? {
            Some(Art::Scene(scene)) => {
                for panel in &scene.panels {
                    found.insert(format!("a panel of kind {:?}", panel.kind));
                    let shapes = panel.backdrop.iter().flat_map(|shapes| shapes.iter());
                    let shapes = shapes.chain(&panel.under).chain(&panel.over);
                    shapes.for_each(|shape| look_at(shape, "on a board", &mut found));
                }
                let pieces = scene.drawings.iter().flat_map(|drawing| &drawing.shapes);
                pieces.for_each(|shape| look_at(shape, "on a piece", &mut found));
                let turned = scene.panels.iter().flat_map(|panel| &panel.pieces);
                if turned.into_iter().any(|piece| piece.turn != 0.0) {
                    found.insert("a turned piece".into());
                }
            }
            Some(Art::Picture(picture)) => {
                picture.shapes.iter().for_each(|shape| look_at(shape, "in a picture", &mut found));
            }
            None => {}
        }
    }
    Ok(found)
}

/// The styles of boards and pieces that a text names.
pub(super) fn styles(text: &ludii_core::text::Expanded) -> BTreeSet<String> {
    let Some(metadata) = &text.metadata else { return BTreeSet::new() };
    let mut words = metadata.as_str().split(|c: char| c.is_whitespace() || "(){}".contains(c));
    let mut styles = BTreeSet::new();
    while let Some(word) = words.next() {
        if word != "Style" {
            continue;
        }
        let bare = |word: &&str| word.starts_with(|c: char| c.is_ascii_uppercase());
        let names = words.by_ref().filter(|word| !word.is_empty() && !matches!(*word, "P1" | "P2"));
        if let Some(style) = names.take(6).find(bare) {
            styles.insert(format!("the style {style}"));
        }
    }
    styles
}

fn look_at(shape: &Shape, place: &str, found: &mut BTreeSet<String>) {
    let ink = |ink: Ink| match ink {
        Ink::Role(role) => format!("the role {role:?}"),
        Ink::Colour(colour) if colour.alpha < u8::MAX => "a see-through colour".into(),
        Ink::Colour(_) => "a colour".into(),
    };
    let mut add = |what: String| {
        found.insert(format!("{what} {place}"));
    };
    match shape {
        Shape::Path { path, fill, stroke } => {
            if let Some(fill) = fill {
                add(format!("a fill in {}", ink(*fill)));
            }
            if let Some(Stroke { ink: line, dash, .. }) = stroke {
                let dash = match dash {
                    Dash::Solid => "solid",
                    Dash::Dashed => "dashed",
                    Dash::Dotted => "dotted",
                };
                let ends = if path.0.contains(&Step::Close) { "closed" } else { "open" };
                add(format!("a {dash} {ends} line in {}", ink(*line)));
            }
            for step in &path.0 {
                match step {
                    Step::Quad(..) => add("a curve with one point".into()),
                    Step::Cubic(..) => add("a curve with two points".into()),
                    Step::Move(_) | Step::Line(_) | Step::Close => {}
                }
            }
        }
        Shape::Text { text, ink: letters, rim, bold, .. } => {
            let letter = if text.is_ascii() { "plain" } else { "foreign" };
            let rim = if rim.is_some() { "with" } else { "without" };
            let weight = if *bold { "bold" } else { "thin" };
            add(format!("{weight} {letter} text {rim} a rim in {}", ink(*letters)));
        }
    }
}
