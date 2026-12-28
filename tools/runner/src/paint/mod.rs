//! Finds out whether the apps paint what the engine means.
//!
//! `write` puts scenes and pictures into a folder, as the apps get them, with where they go in an
//! image. Each app paints them with its own code into a folder of images. `check` compares those
//! with the images that the engine made of the same shapes.

mod cases;
mod compare;
mod raster;

use std::fs;
use std::path::Path;

use ludii_app::scene::Scene;
use ludii_app::scene::picture::Picture;
use serde::{Deserialize, Serialize};
use tiny_skia::{Color, Pixmap, PixmapPaint, Transform};

use crate::{pack, reference, suite};
use cases::Moment;
pub(crate) use cases::play;
use compare::{Image, compare};
use raster::{Canvas, Spot, Writing};

/// How long the longer side of a board is, in pixels.
const SIDE: f32 = 600.0;
/// The room around panels, in pixels. Tall stacks rise into it.
const GAP: f32 = 48.0;

/// What there is to paint in a folder. The apps read all but the writings.
#[derive(Debug, Serialize, Deserialize)]
struct Index {
    cases: Vec<Case>,
}

/// One image to paint. What to paint is in a file of the same number, and so is the engine's image.
#[derive(Debug, Serialize, Deserialize)]
struct Case {
    /// The number that its files are named after.
    file: String,
    /// The game, and what of it.
    name: String,
    /// Whether the surroundings are dark. Boards are then painted in their colours by night.
    dark: bool,
    /// The size of the image in pixels.
    width: u32,
    height: u32,
    /// Where each panel is, or the picture.
    places: Vec<Spot>,
    /// The texts, which the engine's image does not have.
    writings: Vec<Writing>,
}

/// What a case paints.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
enum Art {
    Scene(Box<Scene>),
    Picture(Picture),
}

/// Writes what the apps have to paint, and how the engine means it, into a folder: without any words
/// the sample and a table with every kind of letters, with `all` the opening of every game, or else
/// games whose names hold one of the texts.
pub(crate) fn write(folder: &str, wanted: &[&str]) -> Result<bool, String> {
    let (games, moments): (Vec<_>, &[_]) = match wanted {
        [] => (cases::sample()?, &Moment::ALL),
        ["all"] => (reference::games()?, &[Moment::Opening, Moment::Picture]),
        parts => {
            let mut games = reference::games()?;
            games.retain(|game| parts.iter().any(|part| game.contains(part)));
            (games, &Moment::ALL)
        }
    };
    let (folder, library) = (Path::new(folder), pack::library()?);
    if folder.join("index.json").exists() {
        fs::remove_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    }
    fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    let each = |(number, game): (usize, &String)| {
        let case = move |(at, &moment): (usize, &Moment)| {
            (number * moments.len() + at, game.clone(), moment)
        };
        moments.iter().enumerate().map(case).collect::<Vec<_>>()
    };
    let all: Vec<_> = games.iter().enumerate().flat_map(each).collect();
    let made = suite::map(&all, |(number, game, moment)| {
        let Some(art) = cases::art(game, *moment, &library)? else { return Ok(None) };
        let name = format!("{game}, {}", moment.name());
        // Every other game is painted in the dark.
        let dark = number / moments.len() % 2 == 1;
        make(folder, format!("{number:04}"), name, dark, &art).map(Some)
    })?;
    let mut index = Index { cases: vec![] };
    for ((_, game, moment), made) in all.iter().zip(made) {
        let case = made.map_err(|problem| format!("{game}, {}: {problem}", moment.name()))?;
        index.cases.extend(case);
    }
    if wanted.is_empty() {
        let (file, name) = (format!("{:04}", all.len()), "every kind of letters".into());
        index.cases.push(make(folder, file, name, false, &cases::letters(&library)?)?);
    }
    save(&folder.join("index.json"), &index)?;
    println!(
        "{} images of {} games to paint, in {}",
        index.cases.len(),
        games.len(),
        folder.display()
    );
    Ok(true)
}

/// Writes the files of a case.
fn make(folder: &Path, file: String, name: String, dark: bool, art: &Art) -> Result<Case, String> {
    let (width, height, places) = layout(art);
    let mut canvas = Canvas::new(width, height, dark)?;
    match art {
        Art::Scene(scene) => {
            for (panel, &place) in scene.panels.iter().zip(&places) {
                canvas.panel(scene, panel, place);
            }
        }
        Art::Picture(picture) => canvas.picture(picture, places[0])?,
    }
    save(&folder.join(format!("{file}.json")), art)?;
    let image = folder.join(format!("{file}.png"));
    canvas.image.save_png(&image).map_err(|e| format!("{}: {e}", image.display()))?;
    Ok(Case { file, name, dark, width, height, places, writings: canvas.writings })
}

/// The size of an image and where the panels are in it, one below the other.
fn layout(art: &Art) -> (u32, u32, Vec<Spot>) {
    let sizes = match art {
        Art::Scene(scene) => scene.panels.iter().map(|panel| (panel.width, panel.height)).collect(),
        Art::Picture(picture) => vec![(picture.width, picture.height)],
    };
    // Whatever lies beside a board is as large as the board makes it, if there is room.
    let board = sizes.first().map_or(1.0, |&(width, height)| SIDE / width.max(height).max(1.0));
    let (mut places, mut y, mut across) = (vec![], GAP, SIDE);
    for (width, height) in sizes {
        let scale = board.min(SIDE / width.max(1.0));
        places.push(Spot { x: GAP, y, scale });
        y = (y + height * scale + GAP).ceil();
        across = across.max(width * scale);
    }
    ((across + 2.0 * GAP).ceil() as u32, y as u32, places)
}

/// Compares the images that an app has painted with the engine's. Where they differ, an image next to
/// the app's shows both and what is wrong.
pub(crate) fn check(folder: &str, painted: &str) -> Result<bool, String> {
    let (folder, painted) = (Path::new(folder), Path::new(painted));
    let index = reference::read(&folder.join("index.json"))?;
    let index: Index = serde_json::from_str(&index).map_err(|e| format!("index.json: {e}"))?;
    if index.cases.is_empty() {
        return Err("there is nothing to compare".into());
    }
    suite::run(
        "paint",
        &index.cases,
        |case| case.name.clone(),
        |case| {
            let load = |folder: &Path| {
                let file = folder.join(format!("{}.png", case.file));
                Pixmap::load_png(&file).map_err(|e| format!("{}: {e}", file.display()))
            };
            let (engine, app) = (load(folder)?, load(painted)?);
            let size = |image: &Pixmap| (image.width(), image.height());
            if size(&app) != size(&engine) {
                return Err(format!(
                    "the image is {:?} and not {:?} pixels",
                    size(&app),
                    size(&engine)
                ));
            }
            let difference = compare(&Image::new(&engine), &Image::new(&app), &case.writings);
            let shown = painted.join(format!("{}.wrong.png", case.file));
            let Some(problem) = difference.problem() else {
                let _ = fs::remove_file(shown);
                return Ok(());
            };
            side_by_side(&engine, &app, &difference.wrong)?
                .save_png(&shown)
                .map_err(|e| e.to_string())?;
            Err(format!("{problem} ({})", shown.display()))
        },
    )
}

/// The engine's image, the app's, and the app's again, pale and with the wrong pixels in red.
fn side_by_side(engine: &Pixmap, app: &Pixmap, wrong: &[(usize, usize)]) -> Result<Pixmap, String> {
    let (width, height) = (engine.width(), engine.height());
    let mut all = Pixmap::new(3 * width, height).ok_or("the image is too large")?;
    all.fill(Color::WHITE);
    for (at, (image, opacity)) in [(engine, 1.0), (app, 1.0), (app, 0.3)].into_iter().enumerate() {
        let paint = PixmapPaint { opacity, ..PixmapPaint::default() };
        let x = at as i32 * width as i32;
        all.draw_pixmap(x, 0, image.as_ref(), &paint, Transform::identity(), None);
    }
    let red = Color::from_rgba8(255, 0, 0, 255).premultiply().to_color_u8();
    let line = all.width() as usize;
    for &(x, y) in wrong {
        all.pixels_mut()[y * line + 2 * width as usize + x] = red;
    }
    Ok(all)
}

fn save(path: &Path, what: &impl Serialize) -> Result<(), String> {
    let bytes = serde_json::to_vec(what).map_err(|e| e.to_string())?;
    fs::write(path, bytes).map_err(|e| format!("{}: {e}", path.display()))
}

/// Chooses the sample again, or fails if the present one leaves something out that a game has.
pub(crate) fn sample(accept: bool) -> Result<bool, String> {
    cases::choose(accept)
}

#[cfg(test)]
mod tests;
