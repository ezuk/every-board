//! The pictures that authors put behind and in front of a board.

use ludii_core::site::SiteType;

use super::pen::{Surface, sine_cosine};
use crate::scene::frame::SPAN;
use crate::scene::look::{BoardPart, Ground};
use crate::scene::palette;
use crate::scene::shape::{Path, Pos, Shape, join, pos};

/// The pictures behind the board, or those in front of it.
pub(super) fn draw(surface: &Surface<'_>, front: bool) -> Vec<Shape> {
    let grounds = surface.look.board.grounds.iter().filter(|ground| ground.front == front);
    grounds.filter_map(|ground| one(surface, ground)).collect()
}

fn one(surface: &Surface<'_>, ground: &Ground) -> Option<Shape> {
    let Some(image) = &ground.image else { return slab(surface, ground) };
    let (low, high) = surface.frame.bounds;
    let (across, down) = (ground.scale.0 * SPAN, ground.scale.1 * SPAN);
    let centre = low.towards(high, 0.5).moved(ground.offset.0 * SPAN, ground.offset.1 * SPAN);
    let corner = centre.moved(-across / 2.0, -down / 2.0);
    // Java turns a picture about the middle of a square as large as its longer side, and authors
    // place their pictures to suit that.
    let pivot = corner.moved(across.max(down) / 2.0, across.max(down) / 2.0);
    let (outline, rim) = outline(image)?;
    let fill = ground.fill.filter(|fill| fill.alpha > 0);
    let edge = ground.edge.filter(|edge| edge.alpha > 0);
    let edge = if fill.is_none() { edge.or(Some(surface.lines())) } else { edge };
    // The rim is part of the picture, so its line runs inside the outline.
    let edge = edge.filter(|edge| Some(*edge) != fill);
    let width = (rim * across.min(down)).max(surface.thin() * 0.5);
    let inset = if edge.is_some() { width } else { 0.0 };
    let place = |p: Pos| centre.moved(p.x * (across - inset), p.y * (down - inset));
    let outline = cropped(surface, &turned(&outline.map(place), pivot, ground.turn));
    match (fill, edge) {
        (Some(fill), Some(edge)) => Some(Shape::filled(outline, fill).edged(edge, width)),
        (Some(fill), None) => Some(Shape::filled(outline, fill)),
        (None, edge) => edge.map(|edge| Shape::lined(outline, edge, width)),
    }
}

/// A plain slab around the board.
fn slab(surface: &Surface<'_>, ground: &Ground) -> Option<Shape> {
    let (low, high) = surface.frame.bounds;
    let margin = surface.frame.radius * ground.scale.0.max(ground.scale.1);
    let fill = ground.fill.or_else(|| surface.colour(BoardPart::Phase(0), palette::PAPER))?;
    let across = high.x - low.x + 2.0 * margin;
    let down = high.y - low.y + 2.0 * margin;
    let slab = Path::rounded(low.moved(-margin, -margin), across, down, 2.0);
    let shape = Shape::filled(slab, fill);
    let edge = ground.edge.filter(|edge| edge.alpha > 0);
    Some(match edge {
        Some(edge) => shape.edged(edge, surface.thin()),
        None => shape,
    })
}

/// A path kept within the square that Java paints in. Authors rely on it to cut pictures off.
fn cropped(surface: &Surface<'_>, path: &Path) -> Path {
    let (low, high) = surface.frame.bounds;
    let middle = low.towards(high, 0.5);
    let usual = match surface.board.default_site {
        SiteType::Vertex => 0.8 - surface.frame.radius / SPAN,
        _ => 0.8,
    };
    let half = SPAN / surface.look.board.part_of_view(usual) / 2.0;
    path.map(|p| {
        pos(
            p.x.clamp(middle.x - half, middle.x + half),
            p.y.clamp(middle.y - half, middle.y + half),
        )
    })
}

/// A path turned clockwise about a point.
fn turned(path: &Path, pivot: Pos, degrees: f32) -> Path {
    if degrees == 0.0 {
        return path.clone();
    }
    let (sin, cos) = sine_cosine(degrees.to_radians());
    path.map(|p| {
        let (x, y) = (p.x - pivot.x, p.y - pivot.y);
        pivot.moved(x * cos - y * sin, x * sin + y * cos)
    })
}

/// The outline of a picture that authors name, around the middle of a square from -0.5 to 0.5, and
/// how wide its rim is.
fn outline(image: &str) -> Option<(Path, f32)> {
    let ngon = |sides: usize, from: f32| {
        let corner = |side: usize| {
            let angle = from + side as f32 / sides as f32 * std::f32::consts::TAU;
            let (sin, cos) = sine_cosine(angle);
            pos(cos, sin)
        };
        Path::polygon((0..sides).map(corner))
    };
    let slab =
        |height: f32, round: f32| Path::rounded(pos(-0.5, -height / 2.0), 1.0, height, round);
    // Petals point to the right first, then down.
    let petals = |numbers: std::ops::RangeInclusive<usize>| {
        let petal = |number: usize| {
            let angle = number as f32 / 8.0 * std::f32::consts::TAU;
            let (sin, cos) = sine_cosine(angle);
            let at =
                |along: f32, aside: f32| pos(cos * along - sin * aside, sin * along + cos * aside);
            Path::polygon([at(0.08, 0.0), at(0.3, 0.1), at(0.5, 0.0), at(0.3, -0.1)])
        };
        numbers.map(petal).fold(Path::default(), Path::and)
    };
    // How wide and high each picture is, compared with the square that Java fits it into.
    let (path, size, rim) = match image {
        "disc" => (Path::circle(pos(0.0, 0.0), 0.5), (0.978, 0.978), 0.055),
        "square" => (slab(1.0, 0.18), (0.968, 0.968), 0.033),
        "square-alt1" => (Path::rectangle(pos(-0.5, -0.5), 1.0, 1.0), (0.968, 0.968), 0.033),
        "rectangle" => (slab(0.62, 0.02), (0.996, 0.623), 0.042),
        "minus" => (slab(0.27, 0.135), (0.957, 0.261), 0.045),
        "triangle" => {
            let corners = [pos(0.0, -1.0), pos(1.0, 1.0), pos(-1.0, 1.0)];
            (Path::polygon(corners), (0.973, 0.785), 0.04)
        }
        "hex" => (ngon(6, std::f32::consts::FRAC_PI_2), (0.912, 0.996), 0.04),
        "heptagon" => (ngon(7, -std::f32::consts::FRAC_PI_2), (0.998, 0.973), 0.005),
        "flower" => (petals(0..=7), (0.973, 0.973), 0.0),
        "flowerhalf1" => (petals(4..=8), (0.973, 0.586), 0.0),
        "flowerhalf2" => (petals(0..=4), (0.973, 0.586), 0.0),
        _ => return None,
    };
    Some((fitted(&path, size), rim))
}

/// A path stretched to a width and height around the middle.
fn fitted(path: &Path, (width, height): (f32, f32)) -> Path {
    let bounds = path.positions().map(|at| (at, at)).reduce(join);
    let (low, high) = bounds.unwrap_or_default();
    let middle = low.towards(high, 0.5);
    let across = width / (high.x - low.x).max(0.001);
    let down = height / (high.y - low.y).max(0.001);
    path.map(|p| pos((p.x - middle.x) * across, (p.y - middle.y) * down))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_picture_that_games_put_under_boards_has_an_outline() {
        for name in [
            "disc",
            "square",
            "square-alt1",
            "rectangle",
            "minus",
            "triangle",
            "hex",
            "heptagon",
            "flower",
            "flowerhalf1",
            "flowerhalf2",
        ] {
            assert!(outline(name).is_some(), "{name}");
        }
        assert!(outline("nothing").is_none());
    }

    #[test]
    fn half_flowers_point_up_and_down() {
        // How low the petals to the sides are.
        let sides = |name: &str| {
            let (path, _) = outline(name).unwrap();
            path.positions().max_by(|a, b| a.x.total_cmp(&b.x)).unwrap().y
        };
        assert!(sides("flower").abs() < 0.01);
        assert!(sides("flowerhalf1") > 0.15);
        assert!(sides("flowerhalf2") < -0.15);
    }

    #[test]
    fn pictures_are_as_large_as_those_of_java() {
        // A disc has the same middle as its square and does not quite fill it.
        let reach = |name: &str| {
            let (path, _) = outline(name).unwrap();
            path.positions().map(|at| (at, at)).reduce(join).unwrap()
        };
        let (low, high) = reach("disc");
        assert!(
            (high.x - 0.489).abs() < 0.001 && (low.y + 0.489).abs() < 0.001,
            "{low:?} {high:?}"
        );
        let (low, high) = reach("heptagon");
        assert!((high.x - 0.499).abs() < 0.001 && (high.y - 0.4865).abs() < 0.001, "{high:?}");
        assert!((low.y + 0.4865).abs() < 0.001, "{low:?}");
    }
}
