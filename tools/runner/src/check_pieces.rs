//! Checks that the pieces of every game can be seen and told apart.

use std::collections::BTreeMap;

use ludii_app::scene::art::{best_match, name_for};
use ludii_app::scene::shape::{Colour, Ink, Shape};
use ludii_app::scene::{Painter, Preferences, Specimen, specimens};
use ludii_core::equipment::Component;
use ludii_core::text::{Library, Selection};

use crate::{art, pack, reference, suite};

/// What is wrong with the pieces of one game, by kind of trouble.
type Findings = BTreeMap<&'static str, Vec<String>>;

/// Looks at the opening equipment of every game and writes what it finds to
/// `target/checks/pieces.tsv`.
pub(crate) fn check() -> Result<bool, String> {
    let library = pack::library()?;
    let games = reference::games()?;
    let pictures = art::names().unwrap_or_else(|problem| {
        println!("pieces: not compared with the pictures of Java: {problem}");
        vec![]
    });
    let pictures: Vec<&str> = pictures.iter().map(String::as_str).collect();
    let results = suite::map(&games, |game| findings(game, &library, &pictures))?;
    let (mut report, mut totals) = (String::new(), BTreeMap::new());
    for (game, result) in games.iter().zip(results) {
        let found = result.unwrap_or_else(|problem| [("not drawn", vec![problem])].into());
        for (kind, pieces) in found {
            *totals.entry(kind).or_insert(0) += 1;
            report.push_str(&format!("{game}\t{kind}\t{}\n", pieces.join(", ")));
        }
    }
    suite::report("pieces", &report)?;
    println!("pieces: {} games looked at", games.len());
    for kind in ["not drawn", "same picture", "other picture", "no picture", "faint"] {
        println!("  {kind}: {} games", totals.get(kind).copied().unwrap_or(0));
    }
    // A piece without a picture is written out, so it can still be played with.
    let faults = ["not drawn", "same picture", "other picture", "faint"];
    Ok(!faults.iter().any(|kind| totals.contains_key(kind)))
}

/// Looks at the pieces of one game. `pictures` are the names of all pictures of Java, if known.
fn findings(game: &str, library: &Library, pictures: &[&str]) -> Result<Findings, String> {
    let loaded = pack::load_first(game, |_| Ok(Selection::default()), library)?;
    let (rules, looks) = pack::build_with_looks(&loaded, library).map_err(|e| e.to_string())?;
    let rules = rules.games().next().ok_or("there is no game")?;
    let look = looks.first().ok_or("there is no look")?;
    let components = &rules.equipment.components;
    let specimens = specimens(rules, look);
    let painter = Painter::new(rules, look, Preferences::default());
    let name = |specimen: &Specimen| {
        let component = components.get(specimen.component);
        component.map_or_else(String::new, |component| component.name.clone())
    };
    let mut found = Findings::new();
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    for specimen in &specimens {
        let Some(component) = components.get(specimen.component) else { continue };
        if !specimen.pictured {
            found.entry("no picture").or_default().push(format!(
                "{} as {}",
                name(specimen),
                specimen.name
            ));
        }
        let (ours, theirs) = (name_for(&specimen.name), best_match(&specimen.name, pictures));
        if !pictures.is_empty() && ours != theirs {
            found.entry("other picture").or_default().push(format!(
                "{} is {} and not {}",
                specimen.name,
                ours.unwrap_or("nothing"),
                theirs.unwrap_or("nothing")
            ));
        }
        if specimen.shapes.is_empty() {
            continue;
        }
        match seen.get(&specimen.looks) {
            Some(&other) if !components.get(other).is_some_and(|other| alike(other, component)) => {
                let other = components.get(other).map_or("", |other| other.name.as_str());
                found
                    .entry("same picture")
                    .or_default()
                    .push(format!("{other} = {}", name(specimen)));
            }
            Some(_) => {}
            None => {
                seen.insert(specimen.looks.clone(), specimen.component);
            }
        }
        // An author may ask for a piece that cannot be seen, or for walls that look like part of the board.
        let wall = component.owner == 0 && painted_as(&specimen.shapes, painter.ground());
        if !hidden(&specimen.shapes) && !wall && !stands_out(&specimen.shapes, painter.ground()) {
            found.entry("faint").or_default().push(name(specimen));
        }
    }
    Ok(found)
}

/// Whether the rules cannot tell two kinds of piece apart either.
fn alike(a: &Component, b: &Component) -> bool {
    let short = |c: &Component| c.name.trim_end_matches(|c: char| c.is_ascii_digit()).to_owned();
    a.kind == b.kind && a.owner == b.owner && a.walks == b.walks && short(a) == short(b)
}

/// Whether everything of a picture is painted with nothing.
fn hidden(shapes: &[Shape]) -> bool {
    let none = |ink: &Ink| matches!(ink, Ink::Colour(Colour { alpha: 0, .. }));
    shapes.iter().all(|shape| match shape {
        Shape::Path { fill, stroke, .. } => {
            fill.iter().all(none) && stroke.iter().all(|stroke| none(&stroke.ink))
        }
        Shape::Text { ink, .. } => none(ink),
    })
}

/// Whether a picture is filled with exactly this colour.
fn painted_as(shapes: &[Shape], under: Colour) -> bool {
    let same = |shape: &Shape| matches!(shape, Shape::Path { fill: Some(Ink::Colour(fill)), .. } if *fill == under);
    shapes.iter().any(same)
}

/// Whether anything of a picture differs enough from a background.
fn stands_out(shapes: &[Shape], under: Colour) -> bool {
    let differs = |ink: &Ink| match ink {
        Ink::Colour(colour) => {
            let bright = !colour.is_near(under);
            // A strong hue stands out without being brighter.
            let apart = |at: usize| (i32::from(colour.rgb[at]) - i32::from(under.rgb[at])).pow(2);
            colour.alpha > 100 && (bright || (0..3).map(apart).sum::<i32>() >= 150 * 150)
        }
        Ink::Role(_) => true,
    };
    shapes.iter().any(|shape| match shape {
        Shape::Path { fill, stroke, .. } => {
            fill.iter().any(differs) || stroke.iter().any(|stroke| differs(&stroke.ink))
        }
        Shape::Text { ink, .. } => differs(ink),
    })
}
