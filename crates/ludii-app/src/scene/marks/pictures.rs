//! The pictures of symbols, in the square from -0.5 to 0.5. Plain forms are drawn here, with few
//! points, since a board can have hundreds of them. All others come from Ludii's art.

use super::super::art::{self, Part};
use super::super::shape::{Colour, Path, Pos, Shape, Step, pos};

/// How wide the lines of the plain forms are.
const LINE: f32 = 0.05;

/// How a plain form takes the colours.
enum Form {
    /// An outline, with an inside only if a fill colour is given.
    Hollow(Path),
    /// Filled with the fill colour, or else with the colour of its edge.
    Solid(Path),
    /// A line this wide.
    Line(Path, f32),
}

/// The picture with a name, with the author's colours.
pub(super) fn picture(name: &str, fill: Option<Colour>, edge: Colour) -> Option<Vec<Shape>> {
    let lower = name.to_ascii_lowercase();
    if let Some(form) = form(lower.trim_end_matches(".svg")) {
        return Some(vec![match form {
            Form::Hollow(path) => match fill {
                Some(fill) => Shape::filled(path, fill).edged(edge, LINE),
                None => Shape::lined(path, edge, LINE),
            },
            Form::Solid(path) => Shape::filled(path, fill.unwrap_or(edge)).edged(edge, LINE),
            Form::Line(path, width) => Shape::lined(path, edge, width),
        }]);
    }
    let painted = art::find(name)?.into_iter().filter_map(|layer| {
        let colour = match layer.part {
            Part::Fill | Part::Inside => fill.filter(|&fill| layer.shows(fill))?,
            Part::Edge => edge,
        };
        Some(Shape::filled(layer.path, colour))
    });
    Some(painted.collect())
}

fn form(name: &str) -> Option<Form> {
    use Form::{Hollow, Line, Solid};
    let middle = pos(0.0, 0.0);
    Some(match name {
        "disc" => Hollow(Path::circle(middle, 0.45)),
        "dot" => Solid(Path::circle(middle, 0.25)),
        "square" => Hollow(Path::rounded(pos(-0.45, -0.45), 0.9, 0.9, 0.15)),
        "square-alt1" => Hollow(Path::rectangle(pos(-0.45, -0.45), 0.9, 0.9)),
        "rectangle" => Hollow(Path::rectangle(pos(-0.46, -0.3), 0.92, 0.6)),
        "hex" => Hollow(polygon(6, 0.5, 0.0)),
        "star" => Solid(star(5, 0.5, 0.21)),
        "staroutline" => Hollow(star(5, 0.47, 0.2)),
        "starfour" => Hollow(star(4, 0.5, 0.1)),
        "sun" => Hollow(star(8, 0.48, 0.3)),
        "thincross" => Line(cross(0.42), LINE),
        "cross" => Hollow(saltire()),
        "minus" => Hollow(Path::rounded(pos(-0.48, -0.13), 0.96, 0.26, 0.13)),
        "waves" | "water" => Line(waves(), 0.07),
        "stick" => Line(Path::line([pos(-0.3, 0.3), pos(0.3, -0.3)]), 0.12),
        _ => return None,
    })
}

/// A point on a circle, clockwise from the top.
fn on_circle(parts: usize, at: usize, radius: f32) -> Pos {
    let degrees = 360.0 * at as f32 / parts as f32;
    pos(0.0, 0.0).toward(degrees - 90.0, radius)
}

fn polygon(sides: usize, radius: f32, start: f32) -> Path {
    let turn = |at| pos(0.0, 0.0).toward(start - 90.0 + 360.0 * at as f32 / sides as f32, radius);
    Path::polygon((0..sides).map(turn))
}

fn star(points: usize, outer: f32, inner: f32) -> Path {
    let radius = |at| if at % 2 == 0 { outer } else { inner };
    Path::polygon((0..points * 2).map(|at| on_circle(points * 2, at, radius(at))))
}

/// The outline of a broad diagonal cross.
fn saltire() -> Path {
    let (end, side, middle) = (0.42, 0.27, 0.15);
    let quarter = [(end, -side), (side, -end), (0.0, -middle)];
    let turns: [fn(f32, f32) -> Pos; 4] =
        [|x, y| pos(x, y), |x, y| pos(y, -x), |x, y| pos(-x, -y), |x, y| pos(-y, x)];
    Path::polygon(turns.iter().flat_map(|turn| quarter.map(|(x, y)| turn(x, y))))
}

fn cross(reach: f32) -> Path {
    Path::line([pos(-reach, -reach), pos(reach, reach)])
        .and(Path::line([pos(reach, -reach), pos(-reach, reach)]))
}

fn waves() -> Path {
    let wave = |y: f32| {
        let part = |x: f32, up: f32| Step::Quad(pos(x + 0.1, y + up), pos(x + 0.2, y));
        let start = Step::Move(pos(-0.4, y));
        let steps = [part(-0.4, -0.1), part(-0.2, 0.1), part(0.0, -0.1), part(0.2, 0.1)];
        Path([start].into_iter().chain(steps).collect())
    };
    [-0.22, 0.0, 0.22].into_iter().map(wave).fold(Path::default(), Path::and)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pictures_that_games_put_on_boards_are_there() {
        let names = [
            "disc",
            "thinCross",
            "Disc.svg",
            "corn",
            "waves",
            "stick",
            "square",
            "knotSquare",
            "dot",
            "StarFour",
            "Hex",
            "starFour.svg",
            "star",
            "knotTriangle",
            "flower",
            "door",
            "castle",
            "Square",
            "Minus",
            "Hex.svg",
            "Base",
            "Barn",
            "wolf",
            "water",
            "tiger",
            "sun",
            "square-alt1.svg",
            "rat",
            "mountain",
            "lion",
            "leopard",
            "horus",
            "forest",
            "elephant",
            "dog",
            "cross",
            "cat",
            "StarOutline",
            "Rectangle",
            "Atom",
            "3nefer",
            "3flags",
            "2flags",
        ];
        let edge = Colour::hex(0);
        let missing: Vec<_> =
            names.iter().filter(|name| picture(name, None, edge).is_none()).collect();
        assert!(missing.is_empty(), "{missing:?}");
    }

    #[test]
    fn an_outline_has_an_inside_only_with_a_fill_colour() {
        let inside = |fill| match picture("disc", fill, Colour::hex(0)).as_deref() {
            Some([Shape::Path { fill, .. }]) => fill.is_some(),
            _ => false,
        };
        assert!(!inside(None));
        assert!(inside(Some(Colour::hex(0xFF0000))));
    }
}
