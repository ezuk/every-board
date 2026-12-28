//! Coordinates around the board, for players who ask for them.

use std::collections::BTreeMap;

use ludii_core::board::Board;

use super::board::Form;
use super::frame::Frame;
use super::shape::{Colour, Pos, Role, Shape, join, pos};

/// The coordinates of a board, outside it where they cover nothing: a letter for each of its lines in
/// one direction and a number for each in another. A board without such lines has each coordinate
/// written on its site. A game without a board has none. `drawn` is the board without them.
pub(crate) fn draw(board: &Board, form: Form, frame: &Frame, drawn: &[Shape]) -> Vec<Shape> {
    if form == Form::Boardless {
        return vec![];
    }
    let kind = board.default_site;
    let elements = board.topology.elements(kind);
    let sites: Vec<(&str, Pos)> = frame
        .sites(kind)
        .filter(|&(site, _)| !form.is_store(frame, kind, site))
        .filter_map(|(site, at)| {
            let element = elements.get(usize::try_from(site).ok()?)?;
            Some((element.label.as_str(), at))
        })
        .collect();
    let edges = drawn.iter().filter_map(Shape::bounds).reduce(join).unwrap_or(frame.bounds);
    // The number of the seeds is at the bottom of a hole.
    let low = if form == Form::Mancala { -0.7 } else { 0.55 };
    rulers(&sites, frame.radius, edges).unwrap_or_else(|| on_sites(&sites, frame.radius, low))
}

/// Every coordinate on its own site, `low` radii below the middle of it.
fn on_sites(sites: &[(&str, Pos)], radius: f32, low: f32) -> Vec<Shape> {
    let size = (radius * 0.55).max(1.2);
    let own = |&(label, at): &(&str, Pos)| {
        let mut text = Shape::text(label, at.moved(0.0, radius * low), size, Colour::hex(0x1B1C1F));
        if let Shape::Text { rim, .. } = &mut text {
            *rim = Some(Colour::hex(0xFFFFFF).into());
        }
        text
    };
    sites.iter().map(own).collect()
}

/// The sites that share a letter or a number, in the order of the other part of their coordinates.
type Line = Vec<(u32, Pos)>;

/// The letters and numbers around a board that is drawn between two corners. There are none if the
/// coordinates do not run along straight lines that end at the outline of the board.
fn rulers(sites: &[(&str, Pos)], radius: f32, edges: (Pos, Pos)) -> Option<Vec<Shape>> {
    let mut letters: BTreeMap<u32, Line> = BTreeMap::new();
    let mut numbers: BTreeMap<u32, Line> = BTreeMap::new();
    for &(label, at) in sites {
        let (letter, number) = parts(label)?;
        letters.entry(letter).or_default().push((number, at));
        numbers.entry(number).or_default().push((letter, at));
    }
    for line in letters.values_mut().chain(numbers.values_mut()) {
        line.sort_by_key(|&(order, _)| order);
        if !is_straight(line, radius) {
            return None;
        }
    }
    let ruler = |lines: BTreeMap<u32, Line>, usual: Pos, name: fn(u32) -> String| {
        let (names, lines): (Vec<_>, Vec<_>) =
            lines.into_iter().map(|(line, along)| (name(line), along)).unzip();
        let towards = direction(&lines, radius).unwrap_or(usual);
        beyond(&names, &lines, towards, sites, radius, edges).or_else(|| {
            let backwards: Vec<Line> =
                lines.iter().map(|line| line.iter().rev().copied().collect()).collect();
            beyond(&names, &backwards, pos(-towards.x, -towards.y), sites, radius, edges)
        })
    };
    let letters = ruler(letters, pos(0.0, 1.0), written)?;
    let numbers = ruler(numbers, pos(-1.0, 0.0), |number| number.to_string())?;
    let boxes = |shapes: &[Shape]| shapes.iter().filter_map(Shape::bounds).collect::<Vec<_>>();
    let clash = |a: &(Pos, Pos), b: &(Pos, Pos)| {
        a.0.x < b.1.x && b.0.x < a.1.x && a.0.y < b.1.y && b.0.y < a.1.y
    };
    let others = boxes(&numbers);
    let apart = boxes(&letters).iter().all(|a| !others.iter().any(|b| clash(a, b)));
    apart.then(|| letters.into_iter().chain(numbers).collect())
}

/// The names of some lines, each written in a direction from the first site of its line. There are
/// none if one of them would cover a site.
fn beyond(
    names: &[String],
    lines: &[Line],
    towards: Pos,
    sites: &[(&str, Pos)],
    radius: f32,
    edges: (Pos, Pos),
) -> Option<Vec<Shape>> {
    let size = (radius * 0.8).clamp(1.6, 4.0);
    let reach = radius * 1.15 + size * 0.7;
    let firsts = lines.iter().filter_map(|line| line.first());
    let mut ends: Vec<Pos> =
        firsts.map(|(_, at)| at.moved(towards.x * reach, towards.y * reach)).collect();
    align(&mut ends, towards, edges, size * 0.7);
    let is_free =
        |at: &Pos| sites.iter().all(|(_, site)| at.distance(*site) >= radius + size * 0.5);
    let shown = names.iter().zip(&ends).step_by(step(&ends, names, size));
    let written = shown.map(|(name, &at)| Shape::text(name, at, size, Role::Label));
    ends.iter().all(is_free).then(|| written.collect())
}

/// The direction in which some lines reach their first sites. Lines of one site have none.
fn direction(lines: &[Line], radius: f32) -> Option<Pos> {
    lines.iter().find_map(|line| {
        let (&(_, first), &(_, last)) = (line.first()?, line.last()?);
        let length = first.distance(last);
        (length > radius).then(|| pos((first.x - last.x) / length, (first.y - last.y) / length))
    })
}

/// Puts the names of level or upright lines in one row, as far out as the farthest, and at some
/// distance from the edges of the board.
fn align(ends: &mut [Pos], along: Pos, edges: (Pos, Pos), away: f32) {
    let far = |parts: &mut dyn Iterator<Item = f32>, sign: f32, (low, high): (f32, f32)| {
        let edge = if sign < 0.0 { -low } else { high };
        parts.map(|part| part * sign).fold(edge + away, f32::max) * sign
    };
    if along.x.abs() < 0.01 {
        let edges = (edges.0.y, edges.1.y);
        let y = far(&mut ends.iter().map(|end| end.y), along.y.signum(), edges);
        ends.iter_mut().for_each(|end| end.y = y);
    } else if along.y.abs() < 0.01 {
        let edges = (edges.0.x, edges.1.x);
        let x = far(&mut ends.iter().map(|end| end.x), along.x.signum(), edges);
        ends.iter_mut().for_each(|end| end.x = x);
    }
}

/// How many lines there are for each one that is named, so that the names do not run into each
/// other.
fn step(ends: &[Pos], names: &[String], size: f32) -> usize {
    let widest = names.iter().map(|name| name.chars().count()).max().unwrap_or(1) as f32;
    let fits = |every: usize| {
        let shown: Vec<&Pos> = ends.iter().step_by(every).collect();
        shown.windows(2).all(|pair| {
            let (across, down) = ((pair[0].x - pair[1].x).abs(), (pair[0].y - pair[1].y).abs());
            across >= size * 0.65 * widest || down >= size * 1.1
        })
    };
    [1, 2, 5, 10, 20].into_iter().find(|&every| fits(every)).unwrap_or(50)
}

/// Whether some sites are on one straight line.
fn is_straight(line: &Line, radius: f32) -> bool {
    let (Some(&(_, start)), Some(&(_, end))) = (line.first(), line.last()) else { return false };
    let length = start.distance(end);
    line.iter().all(|(_, at)| {
        let across = (end.x - start.x) * (at.y - start.y) - (end.y - start.y) * (at.x - start.x);
        across.abs() <= radius * 0.3 * length.max(0.01)
    })
}

/// The letters of a coordinate as a number, and its number. `A` is 1 and `AA` comes after `Z`.
fn parts(label: &str) -> Option<(u32, u32)> {
    let at = label.find(|c: char| c.is_ascii_digit())?;
    let (letters, number) = label.split_at(at);
    let value = |sum: u32, letter: u8| {
        letter.is_ascii_uppercase().then(|| sum * 26 + u32::from(letter - b'A') + 1)
    };
    let known = (1..=4).contains(&letters.len());
    let letters = letters.bytes().try_fold(0, value).filter(|_| known)?;
    Some((letters, number.parse().ok()?))
}

/// The letters that [`parts`] reads as a number.
fn written(mut letters: u32) -> String {
    let mut word = vec![];
    while letters > 0 {
        letters -= 1;
        word.push(char::from(b'A' + (letters % 26) as u8));
        letters /= 26;
    }
    word.iter().rev().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is written where, rounded to whole numbers.
    fn said(sites: &[(&str, Pos)], radius: f32) -> Option<Vec<String>> {
        let text = |shape: &Shape| match shape {
            Shape::Text { text, at, .. } => format!("{text} {:.0} {:.0}", at.x, at.y),
            Shape::Path { .. } => "?".into(),
        };
        let corners = sites.iter().map(|&(_, at)| (at, at)).reduce(join).unwrap_or_default();
        rulers(sites, radius, corners).map(|shapes| shapes.iter().map(text).collect())
    }

    #[test]
    fn a_grid_gets_one_letter_for_a_column_and_one_number_for_a_row() {
        let grid = [
            ("A1", pos(0.0, 10.0)),
            ("B1", pos(10.0, 10.0)),
            ("A2", pos(0.0, 0.0)),
            ("B2", pos(10.0, 0.0)),
        ];
        assert_eq!(said(&grid, 4.0).unwrap(), ["A 0 17", "B 10 17", "1 -7 10", "2 -7 0"]);
    }

    #[test]
    fn names_stay_clear_of_the_frame_of_a_board() {
        let sites = [("A1", pos(0.0, 0.0)), ("B1", pos(10.0, 0.0))];
        let shapes = rulers(&sites, 4.0, (pos(-9.0, -9.0), pos(19.0, 12.0))).unwrap();
        let places: Vec<(Pos, Pos)> = shapes.iter().filter_map(Shape::bounds).collect();
        assert!(places[..2].iter().all(|(low, _)| low.y > 12.0), "{places:?}");
        assert!(places[2].1.x < -9.0, "{places:?}");
    }

    #[test]
    fn slanted_lines_are_named_beyond_their_ends() {
        let slanted = [
            ("A1", pos(0.0, 20.0)),
            ("B1", pos(10.0, 20.0)),
            ("A2", pos(5.0, 10.0)),
            ("B2", pos(15.0, 10.0)),
        ];
        assert_eq!(said(&slanted, 4.0).unwrap(), ["A -3 26", "B 7 26", "1 -7 20", "2 -7 10"]);
    }

    #[test]
    fn a_board_without_straight_lines_gets_no_rulers() {
        let ring = [("A1", pos(0.0, 10.0)), ("A2", pos(10.0, 0.0)), ("A3", pos(20.0, 10.0))];
        assert_eq!(said(&ring, 4.0), None);
        assert_eq!(said(&[("1", pos(0.0, 0.0)), ("2", pos(10.0, 0.0))], 4.0), None);
    }

    #[test]
    fn names_that_would_run_into_each_other_are_left_out() {
        let labels: Vec<String> = (1..=100).map(|number| format!("A{number}")).collect();
        let sites: Vec<(&str, Pos)> =
            labels.iter().zip(0..).map(|(label, y)| (label.as_str(), pos(0.0, y as f32))).collect();
        let shown = said(&sites, 0.5).unwrap();
        assert_eq!(shown.len(), 1 + 50);
    }

    #[test]
    fn letters_count_on_after_z() {
        for (word, number) in [("A", 1), ("Z", 26), ("AA", 27), ("BC", 55)] {
            assert_eq!(parts(&format!("{word}7")), Some((number, 7)));
            assert_eq!(written(number), word);
        }
        assert_eq!(parts("a1"), None);
        assert_eq!(parts("12"), None);
    }
}
