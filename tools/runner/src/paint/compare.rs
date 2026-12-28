//! Compares what an app painted with what the engine meant.
//!
//! Browsers and phones smooth edges in ways of their own. So a pixel is as it should be if its colour
//! lies between those of the pixels around the same place in the other image, or close to that. This
//! is asked both ways, so that nothing can be missing and nothing can be there that should not be.

use std::collections::HashSet;

use tiny_skia::{Pixmap, PremultipliedColorU8};

use super::raster::Writing;

/// How far a colour may be from those around it in the other image, in each of red, green and blue.
const NEAR: u8 = 60;
/// The same for what covers more than edges, and for small letters, which are smoothed away.
const FAINT: u8 = 16;
/// How many pixels in any square of [`BLOCK`] pixels may be further off than some distance: hardly
/// any if that is plain to see, and half of them if it is faint, as it often is along edges.
const LIMITS: [(u8, usize); 2] = [(NEAR, 12), (FAINT, BLOCK * BLOCK / 2)];
const BLOCK: usize = 12;
/// Text of fewer pixels than this is only looked for, and not measured.
const READABLE: f32 = 12.0;
/// Text of fewer pixels than this, or on a ground like its letters, is measured roughly and together
/// with the line around it.
const CLEAR: f32 = 20.0;
/// How thick the strokes of thin letters are at most, for a size of 1, and those of bold ones at
/// least. It is only measured in letters that are [`LARGE`] and [`straight`](is_straight).
const THIN: f32 = 0.115;
const LARGE: f32 = 30.0;

/// Three colours of a pixel.
type Rgb = [u8; 3];

pub(super) struct Image {
    width: usize,
    height: usize,
    pixels: Vec<Rgb>,
}

impl Image {
    pub(super) fn new(image: &Pixmap) -> Self {
        let rgb = |pixel: &PremultipliedColorU8| [pixel.red(), pixel.green(), pixel.blue()];
        let pixels = image.pixels().iter().map(rgb).collect();
        Self { width: image.width() as usize, height: image.height() as usize, pixels }
    }

    fn at(&self, x: usize, y: usize) -> Rgb {
        self.pixels[y * self.width + x]
    }

    /// The least and the most of each colour among the pixels next to each one, and itself.
    fn around(&self) -> Vec<(Rgb, Rgb)> {
        let join = |a: (Rgb, Rgb), b: (Rgb, Rgb)| {
            let least = std::array::from_fn(|c| a.0[c].min(b.0[c]));
            (least, std::array::from_fn(|c| a.1[c].max(b.1[c])))
        };
        let spread = |from: &[(Rgb, Rgb)], step: usize, line: usize| {
            let near = |at: usize| {
                let place = at / step % line;
                let before = (place > 0).then(|| from[at - step]);
                let after = (place + 1 < line).then(|| from[at + step]);
                before.into_iter().chain(after).fold(from[at], join)
            };
            (0..from.len()).map(near).collect::<Vec<_>>()
        };
        let alone: Vec<_> = self.pixels.iter().map(|&pixel| (pixel, pixel)).collect();
        spread(&spread(&alone, 1, self.width), self.width, self.height)
    }
}

/// How two images differ.
#[derive(Debug, Default)]
pub(super) struct Difference {
    /// The pixels that are not as they should be.
    pub(super) wrong: Vec<(usize, usize)>,
    /// Where too many of them are together, and how many.
    worst: Option<((usize, usize), usize)>,
    /// What is wrong with the texts.
    pub(super) texts: Vec<String>,
}

impl Difference {
    /// What to say about it, or nothing if the images show the same.
    pub(super) fn problem(&self) -> Option<String> {
        if let Some(((x, y), count)) = self.worst {
            let all = self.wrong.len();
            return Some(format!("{all} pixels are wrong, {count} of them close to {x},{y}"));
        }
        let text = self.texts.first()?;
        Some(format!(
            "{text}{}",
            match self.texts.len() {
                1 => String::new(),
                count => format!(", and {} more texts", count - 1),
            }
        ))
    }
}

/// Compares an app's image with the engine's, which has no text. `writings` says what text there is.
pub(super) fn compare(engine: &Image, app: &Image, writings: &[Writing]) -> Difference {
    let (width, height) = (engine.width, engine.height);
    let (ours, theirs) = (engine.around(), app.around());
    let mut hidden = vec![false; width * height];
    let mut texts = vec![];
    for (at, writing) in writings.iter().enumerate().filter(|(_, writing)| !writing.text.is_empty())
    {
        let zone: Vec<_> = inside(writing.zone(), engine).collect();
        zone.iter().for_each(|&(x, y)| hidden[y * width + x] = true);
        let is_alone =
            || writings.iter().enumerate().all(|(o, other)| o == at || !writing.touches(other));
        let is_whole = || writing.is_within(width as f32, height as f32);
        // What cannot be told apart from something else is left to the other texts of the kind.
        let Some(ink) = writing.ink.filter(|_| !writing.covered && is_whole() && is_alone()) else {
            continue;
        };
        let stands_out = |&&(x, y): &&(usize, usize)| apart(engine.at(x, y), ink) > 2 * NEAR;
        if zone.iter().filter(stands_out).count() * 2 > zone.len() {
            let near = if writing.size < READABLE { FAINT } else { NEAR };
            let is_new = |&(x, y): &(usize, usize)| off(app.at(x, y), ours[y * width + x]) > near;
            let painted: Vec<_> = zone.into_iter().filter(is_new).collect();
            let problem = misprint(writing, ink, engine, app, &painted);
            texts.extend(problem.map(|problem| {
                format!(
                    "the text \"{}\" at {:.0},{:.0} {problem}",
                    writing.text, writing.x, writing.y
                )
            }));
        }
    }
    let off: Vec<_> = (0..width * height)
        .filter(|&at| !hidden[at])
        .map(|at| (at, off(app.pixels[at], ours[at]).max(off(engine.pixels[at], theirs[at]))))
        .collect();
    let mut difference = Difference { texts, ..Difference::default() };
    for (near, few) in LIMITS {
        let wrong = off.iter().filter(|(_, off)| *off > near);
        difference.wrong = wrong.map(|(at, _)| (at % width, at / width)).collect();
        difference.worst = crowd(&difference.wrong, width).filter(|&(_, count)| count > few);
        if difference.worst.is_some() {
            break;
        }
    }
    difference
}

/// How far a colour is from being between some others, in the worst of red, green and blue.
fn off(pixel: Rgb, (least, most): (Rgb, Rgb)) -> u8 {
    let off = |c: usize| least[c].saturating_sub(pixel[c]).max(pixel[c].saturating_sub(most[c]));
    (0..3).map(off).max().unwrap_or(0)
}

/// The square with the most of some pixels, by its middle. Squares overlap by half.
fn crowd(pixels: &[(usize, usize)], width: usize) -> Option<((usize, usize), usize)> {
    let half = BLOCK / 2;
    let across = width / half + 2;
    let mut squares = std::collections::BTreeMap::<usize, usize>::new();
    for &(x, y) in pixels {
        for (right, down) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            *squares.entry((y / half + down) * across + x / half + right).or_default() += 1;
        }
    }
    let (square, count) =
        squares.into_iter().max_by_key(|&(square, count)| (count, usize::MAX - square))?;
    Some(((square % across * half, square / across * half), count))
}

fn inside(
    [left, top, right, bottom]: [f32; 4],
    image: &Image,
) -> impl Iterator<Item = (usize, usize)> + use<> {
    let span = |low: f32, high: f32, most: usize| {
        let end = (high.ceil().max(0.0) as usize).min(most);
        (low.floor().max(0.0) as usize).min(end)..end
    };
    let (across, down) = (span(left, right, image.width), span(top, bottom, image.height));
    down.flat_map(move |y| across.clone().map(move |x| (x, y)))
}

fn apart(a: Rgb, b: Rgb) -> u8 {
    (0..3).map(|c| a[c].abs_diff(b[c])).max().unwrap_or(0)
}

/// The part of an image that some pixels span: left, top, right and bottom.
fn span(pixels: &[(usize, usize)]) -> Option<[f32; 4]> {
    let reach = |of: fn(&(usize, usize)) -> usize| {
        let (low, high) = (pixels.iter().map(of).min()?, pixels.iter().map(of).max()?);
        Some((low as f32, high as f32 + 1.0))
    };
    let ((left, right), (top, bottom)) = (reach(|at| at.0)?, reach(|at| at.1)?);
    Some([left, top, right, bottom])
}

/// What is wrong with a text, of which these pixels were painted.
fn misprint(
    writing: &Writing,
    ink: Rgb,
    engine: &Image,
    app: &Image,
    painted: &[(usize, usize)],
) -> Option<String> {
    let &Writing { ref text, x, y, size, rim, edge, bold, .. } = writing;
    let Some([_, highest, _, lowest]) = span(painted) else { return Some("is missing".into()) };
    if size < READABLE {
        return None;
    }
    // Whether nothing in the zone looks like the letters, or like the line around them.
    let is_far = |colour: Rgb| {
        inside(writing.zone(), engine).all(|(x, y)| apart(engine.at(x, y), colour) > 2 * NEAR)
    };
    let is_clear = size >= CLEAR && is_far(ink);
    // The letters themselves, without the line around them: what is closer to their colour than to
    // the one next to them.
    let is_letter = |&&(x, y): &&(usize, usize)| {
        let next = edge.unwrap_or(engine.at(x, y));
        !is_clear || apart(app.at(x, y), ink) <= apart(next, ink) / 2
    };
    let letters: Vec<_> = painted.iter().filter(is_letter).copied().collect();
    let closest = letters.iter().map(|&(x, y)| apart(app.at(x, y), ink)).min();
    let Some([left, top, right, bottom]) = span(&letters).filter(|_| closest <= Some(NEAR)) else {
        return Some("has another colour".into());
    };
    // Capitals and digits are about as tall in every font, and stand on the line.
    let is_tall = |c: char| c.is_ascii_digit() || c.is_ascii_uppercase() && !matches!(c, 'J' | 'Q');
    if text.chars().all(is_tall) {
        let (tall, usual) = (bottom - top, 0.72 * size);
        let (slack, around) =
            if is_clear { (0.04 * size + 1.5, 0.0) } else { (0.1 * size + 2.0, rim) };
        if tall < usual - slack || tall > usual + around + slack {
            return Some(format!("is {tall:.0} pixels tall and not {usual:.0}"));
        }
        let low = f32::midpoint(top, bottom) - y;
        if low.abs() > 0.08 * size + 1.5 {
            return Some(format!("is {low:.1} pixels too low"));
        }
    }
    let aside = f32::midpoint(left, right) - x;
    if aside.abs() > 0.12 * size + 1.5 {
        return Some(format!("is {aside:.1} pixels too far to the right"));
    }
    if is_clear && edge.is_some_and(is_far) {
        let around = (lowest - highest) - (bottom - top);
        if (around - rim).abs() > 0.5 * rim + 1.5 {
            return Some(format!("has a line of {around:.0} pixels around it and not {rim:.0}"));
        }
    }
    if is_clear && size >= LARGE && text.chars().all(is_straight) {
        let thick = thickness(&letters) / size;
        if (thick > THIN) != bold {
            return Some(format!("is {}", if bold { "not bold" } else { "bold" }));
        }
    }
    None
}

/// Whether a letter has only strokes that go across or down.
fn is_straight(letter: char) -> bool {
    matches!(letter, 'E' | 'F' | 'H' | 'I' | 'L' | 'T')
}

/// How thick the strokes of straight letters are: the shorter way through most of their pixels.
fn thickness(letters: &[(usize, usize)]) -> f32 {
    let all: HashSet<_> = letters.iter().copied().collect();
    let way = |(x, y): (usize, usize), (across, down): (usize, usize)| {
        let on = |by: &usize| all.contains(&(x + by * across, y + by * down));
        let back = |by: &usize| {
            let at = x.checked_sub(by * across).zip(y.checked_sub(by * down));
            at.is_some_and(|at| all.contains(&at))
        };
        (0..).take_while(on).count() + (1..).take_while(back).count()
    };
    let mut ways: Vec<_> = letters.iter().map(|&at| way(at, (1, 0)).min(way(at, (0, 1)))).collect();
    ways.sort_unstable();
    ways.get(ways.len() / 2).map_or(0.0, |&way| way as f32)
}
