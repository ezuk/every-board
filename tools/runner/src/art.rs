//! Makes the pictures that come with the apps from the SVG files of Ludii.
//!
//! The files are read the way Java reads them: only the outlines of `path` elements, a closed or
//! clockwise part of which is the silhouette, and each of which is then painted whole as the lines
//! and details.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use ludii_app::scene::art::{self, MAGIC, Part, UNITS};

use crate::reference;

/// Our own pictures, in place of those of Ludii with the same names.
const OURS: &str = "art";

/// One step of an outline, in the positions of its file.
#[derive(Clone, Copy, Debug)]
enum Op {
    Move(Point, bool),
    Line(Point, bool),
    Across(f64, bool),
    Down(f64, bool),
    Quad(Point, Point, bool),
    Cubic(Point, Point, Point, bool),
    Smooth(Point, bool),
    Close,
}

#[derive(Clone, Copy, Debug, Default)]
struct Point {
    x: f64,
    y: f64,
}

/// A step with its positions worked out.
#[derive(Clone, Copy, Debug)]
enum Drawn {
    Move(Point),
    Line(Point),
    Quad(Point, Point),
    Cubic(Point, Point, Point),
    Close,
}

impl Drawn {
    /// Where it ends, unless it goes back to the start.
    fn end(self) -> Option<Point> {
        match self {
            Self::Move(p) | Self::Line(p) | Self::Quad(_, p) | Self::Cubic(_, _, p) => Some(p),
            Self::Close => None,
        }
    }
}

/// The names of all pictures of Ludii, in the order that Java looks through them.
pub(crate) fn names() -> Result<Vec<String>, String> {
    Ok(pictures()?.into_iter().map(|(name, _)| name).collect())
}

/// Writes the data that `ludii-app` includes, holding the pictures that the games can ask for.
pub(crate) fn write(file: &str) -> Result<bool, String> {
    let pictures = pictures()?;
    let all: Vec<&str> = pictures.iter().map(|(name, _)| name.as_str()).collect();
    let wanted = wanted()?;
    let reached: BTreeSet<&str> =
        wanted.iter().filter_map(|name| art::best_match(name, &all)).collect();

    let mut data = MAGIC.to_vec();
    number(&mut data, reached.len());
    for (name, path) in pictures.iter().filter(|(name, _)| reached.contains(name.as_str())) {
        let picture = picture(&reference::read(Path::new(path))?);
        text_to(&mut data, name);
        number(&mut data, picture.len());
        data.extend(picture);
    }
    let types = reference::ludii().join("ViewController/src/view/component/custom/types");
    for name in ["ShogiType.java", "XiangqiType.java"] {
        let rows = characters(&reference::read(&types.join(name))?);
        number(&mut data, rows.len());
        for row in rows {
            row.iter().for_each(|field| text_to(&mut data, field));
        }
    }
    fs::write(file, &data).map_err(|e| format!("{file}: {e}"))?;
    println!("{} of {} pictures, {} bytes", reached.len(), pictures.len(), data.len());
    Ok(true)
}

/// Every picture that there is with the path of its file, in Java's order. Our own files replace
/// those of Ludii with the same names.
fn pictures() -> Result<Vec<(String, String)>, String> {
    let mut files = vec![];
    find_files(&reference::ludii().join("Common/res/img/svg"), &mut files)?;
    // Java sorts the full paths, which decides between names of the same length.
    files.sort();
    let mut pictures: Vec<(String, String)> = vec![];
    for path in files {
        let name = stem(&path).split('.').next().unwrap_or("").to_lowercase();
        if !pictures.iter().any(|(other, _)| *other == name) {
            pictures.push((name, path));
        }
    }
    let mut ours = vec![];
    find_files(&reference::root().join(OURS), &mut ours)?;
    for path in ours {
        let theirs = pictures.iter_mut().find(|(name, _)| *name == stem(&path));
        let (_, theirs) = theirs.ok_or_else(|| format!("{path} replaces nothing"))?;
        *theirs = path;
    }
    Ok(pictures)
}

/// The name of a file without its folder and its last ending.
fn stem(path: &str) -> &str {
    Path::new(path).file_stem().and_then(|stem| stem.to_str()).unwrap_or("")
}

/// The data of one picture.
fn picture(svg: &str) -> Vec<u8> {
    let layers = layers(svg);
    let mut data = vec![];
    number(&mut data, layers.len());
    for (part, steps) in layers {
        data.push(part as u8);
        let bytes = encode(&steps);
        number(&mut data, bytes.len());
        data.extend(bytes);
    }
    data
}

fn find_files(folder: &Path, found: &mut Vec<String>) -> Result<(), String> {
    let explain = |e: std::io::Error| format!("{}: {e}", folder.display());
    for entry in fs::read_dir(folder).map_err(explain)? {
        let path = entry.map_err(explain)?.path();
        if path.is_dir() {
            find_files(&path, found)?;
        } else if path.extension().is_some_and(|e| e == "svg") {
            found.push(path.to_string_lossy().into_owned());
        }
    }
    Ok(())
}

/// Every name that a piece of a game could be looked up by.
fn wanted() -> Result<BTreeSet<String>, String> {
    let root = reference::root().join("games");
    let mut asked = Asked::default();
    for file in reference::pack()? {
        asked.read(&reference::read(&root.join(&file))?);
    }
    // Names that the drawing code asks for itself.
    let ours = ["shogi_blank", "disc", "square", "rectangle", "paddle", "triangle"];
    asked.texts.extend(ours.map(str::to_owned));
    Ok(asked.names())
}

/// What game files say that names of pictures are made of.
#[derive(Debug, Default)]
struct Asked {
    /// Any text could be the name of a piece.
    texts: BTreeSet<String>,
    /// Sets of pictures, whose names follow after a line.
    families: BTreeSet<String>,
    /// What games add to names.
    endings: BTreeSet<String>,
}

impl Asked {
    fn read(&mut self, text: &str) {
        for setting in text.split("(piece Families").skip(1) {
            self.families.extend(quoted(setting).next().map(str::to_owned));
        }
        for setting in text.split("(piece ExtendName").skip(1) {
            let setting = setting.split(')').next().unwrap_or("");
            self.endings.extend(quoted(setting).last().map(str::to_owned));
        }
        self.texts.extend(quoted(text).map(str::to_owned));
    }

    /// Every text, alone, with an ending, with a family or with a state after it.
    fn names(&self) -> BTreeSet<String> {
        let mut names = BTreeSet::new();
        for text in &self.texts {
            let stripped = text.trim_end_matches(|c: char| c.is_ascii_digit()).to_owned();
            for name in [text.clone(), stripped] {
                names.extend(self.endings.iter().map(|ending| format!("{name}{ending}")));
                names.extend(self.families.iter().map(|family| format!("{name}_{family}")));
                names.extend((0..10).map(|state| format!("{name}{state}")));
                names.insert(name);
            }
        }
        names
    }
}

/// The texts between quotation marks.
fn quoted(text: &str) -> impl Iterator<Item = &str> {
    text.split('"').skip(1).step_by(2).filter(|part| !part.is_empty() && part.len() < 60)
}

/// The rows of a Java list such as `KING("玉将", "gyokushō", "King")`.
fn characters(java: &str) -> Vec<[String; 4]> {
    let row = |line: &str| {
        let (name, rest) = line.trim().split_once('(')?;
        let constant = !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric());
        let fields: Vec<&str> = rest.split('"').skip(1).step_by(2).collect();
        let [kanji, romaji, english] = fields[..] else { return None };
        constant.then(|| {
            [name.to_lowercase(), romaji.to_lowercase(), english.to_owned(), kanji.to_owned()]
        })
    };
    java.lines().filter_map(row).collect()
}

/// The layers of a picture: first all silhouettes, then every outline as a whole.
fn layers(svg: &str) -> Vec<(Part, Vec<Drawn>)> {
    let outlines: Vec<Vec<Op>> = svg
        .split("<path")
        .skip(1)
        .filter_map(|element| {
            let start = element.find(" d=\"").or_else(|| element.find("\nd=\""))?;
            let data = &element[start + 4..];
            Some(operations(&tokens(&data[..data.find('"')?])))
        })
        .collect();
    let size = bounds(&outlines);
    let mut fills = vec![];
    let mut edges = vec![];
    for ops in &outlines {
        let (silhouettes, whole) = draw(ops);
        fills.extend(silhouettes);
        edges.push(whole);
    }
    let normal = |outlines: Vec<Vec<Drawn>>| {
        let outlines = outlines.into_iter().filter(|steps| steps.len() > 1);
        let normal = |steps: Vec<Drawn>| steps.iter().map(|&step| normal(step, size)).collect();
        outlines.map(|steps| straighter(normal(steps))).collect::<Vec<_>>()
    };
    let fills = normal(fills);
    let parts = parts(&fills);
    let fills = parts.into_iter().zip(fills);
    fills.chain(normal(edges).into_iter().map(|steps| (Part::Edge, steps))).collect()
}

/// Curves without a bend as lines. What is lost is less than the data can hold.
fn straighter(mut steps: Vec<Drawn>) -> Vec<Drawn> {
    let mut last = Point::default();
    for step in &mut steps {
        let is_straight =
            |to: Point, pulls: &[Point]| pulls.iter().all(|&p| is_between(last, p, to));
        match *step {
            Drawn::Quad(a, to) if is_straight(to, &[a]) => *step = Drawn::Line(to),
            Drawn::Cubic(a, b, to) if is_straight(to, &[a, b]) => *step = Drawn::Line(to),
            _ => {}
        }
        last = step.end().unwrap_or(last);
    }
    steps
}

/// Whether a point is on the line between two others, as closely as positions are written.
fn is_between(from: Point, at: Point, to: Point) -> bool {
    let (x, y) = (to.x - from.x, to.y - from.y);
    let length = (x * x + y * y).sqrt();
    let (dx, dy) = (at.x - from.x, at.y - from.y);
    let (along, beside) = ((dx * x + dy * y) / length, (dx * y - dy * x) / length);
    beside.abs() <= 1.0 / f64::from(UNITS) && (0.0..=length).contains(&along)
}

/// Which silhouettes lie inside another one.
fn parts(silhouettes: &[Vec<Drawn>]) -> Vec<Part> {
    let mut outer: Vec<(usize, Vec<Point>)> = vec![];
    for (number, steps) in silhouettes.iter().enumerate() {
        let corners = corners(steps);
        if !outer.iter().any(|(_, other)| covers(other, &corners)) {
            outer.retain(|(_, other)| !covers(&corners, other));
            outer.push((number, corners));
        }
    }
    let is_outer = |number| outer.iter().any(|&(other, _)| other == number);
    let part = |number| if is_outer(number) { Part::Fill } else { Part::Inside };
    (0..silhouettes.len()).map(part).collect()
}

/// How many straight lines stand for a curve.
const PARTS: u32 = 12;

/// An outline with straight sides that is almost the same.
fn corners(steps: &[Drawn]) -> Vec<Point> {
    let towards = |a: Point, b: Point, part: f64| Point {
        x: a.x + (b.x - a.x) * part,
        y: a.y + (b.y - a.y) * part,
    };
    let quad = |a: Point, b: Point, c: Point, part: f64| {
        towards(towards(a, b, part), towards(b, c, part), part)
    };
    let mut last = Point::default();
    let mut corners = vec![];
    for step in steps {
        for part in (1..=PARTS).map(|n| f64::from(n) / f64::from(PARTS)) {
            corners.push(match *step {
                Drawn::Move(p) => p,
                Drawn::Line(p) => towards(last, p, part),
                Drawn::Quad(a, p) => quad(last, a, p, part),
                Drawn::Cubic(a, b, p) => towards(quad(last, a, b, part), quad(a, b, p, part), part),
                Drawn::Close => break,
            });
        }
        last = step.end().unwrap_or(last);
    }
    corners
}

/// Whether all of one outline is inside another, or the two are the same.
fn covers(outer: &[Point], inner: &[Point]) -> bool {
    let same = |(a, b): (&Point, &Point)| (a.x - b.x).abs() < 1e-9 && (a.y - b.y).abs() < 1e-9;
    if outer.len() == inner.len() && outer.iter().zip(inner).all(same) {
        return true;
    }
    inner.iter().all(|&at| is_inside(outer, at)) && !outer.iter().any(|&at| is_inside(inner, at))
}

fn is_inside(corners: &[Point], at: Point) -> bool {
    let next = corners.iter().cycle().skip(1);
    let crossed = corners.iter().zip(next).filter(|(a, b)| {
        (a.y > at.y) != (b.y > at.y) && at.x < (b.x - a.x) * (at.y - a.y) / (b.y - a.y) + a.x
    });
    crossed.count() % 2 == 1
}

/// Commands and numbers, split the way Java splits them.
fn tokens(data: &str) -> Vec<String> {
    let chars: Vec<char> = data.chars().collect();
    let numeric = |c: char| c.is_ascii_digit() || matches!(c, '.' | '-' | 'e');
    let mut tokens = vec![];
    let mut at = 0;
    while at < chars.len() {
        let c = chars[at];
        if "aAcChHlLmMqQsStTvVzZ".contains(c) {
            tokens.push(c.to_string());
        } else if numeric(c) {
            let mut end = at;
            let mut dots = usize::from(c == '.');
            while end + 1 < chars.len() && numeric(chars[end + 1]) {
                let next = chars[end + 1];
                if next == '.' && dots > 0 || next == '-' && chars[end] != 'e' {
                    break;
                }
                dots += usize::from(next == '.');
                end += 1;
            }
            let token: String = chars[at..=end].iter().collect();
            tokens.push(if token.contains('e') { "0".into() } else { token });
            at = end;
        }
        at += 1;
    }
    tokens
}

/// The operations of one outline. As in Java, a command whose numbers are the last of the outline is
/// dropped, and so is a final close.
fn operations(tokens: &[String]) -> Vec<Op> {
    let mut ops = vec![];
    let (mut at, mut command) = (0, '?');
    while at < tokens.len() {
        let symbol = tokens[at].chars().next().filter(char::is_ascii_alphabetic);
        if let Some(symbol) = symbol {
            command = symbol;
            at += 1;
            if at >= tokens.len() {
                break;
            }
        }
        let absolute = command.is_ascii_uppercase();
        let needed = match command.to_ascii_lowercase() {
            'm' | 'l' | 't' => 2,
            'h' | 'v' => 1,
            'q' | 's' => 4,
            'c' => 6,
            'z' => {
                ops.push(Op::Close);
                if symbol.is_none() {
                    break;
                }
                continue;
            }
            _ => break,
        };
        let number = |i: usize| tokens.get(at + i).and_then(|t| t.parse::<f64>().ok());
        // Java wants at least one more token after the numbers.
        if at + needed >= tokens.len() {
            break;
        }
        let Some(numbers) = (0..needed).map(number).collect::<Option<Vec<f64>>>() else { break };
        let point = |i: usize| Point { x: numbers[i], y: numbers[i + 1] };
        ops.push(match command.to_ascii_lowercase() {
            'm' => Op::Move(point(0), absolute),
            'l' => Op::Line(point(0), absolute),
            'h' => Op::Across(numbers[0], absolute),
            'v' => Op::Down(numbers[0], absolute),
            'q' => Op::Quad(point(0), point(2), absolute),
            'c' => Op::Cubic(point(0), point(2), point(4), absolute),
            's' => Op::Smooth(point(2), absolute),
            _ => Op::Smooth(point(0), absolute),
        });
        at += needed;
    }
    ops
}

/// The corners of the box around the ends of the steps, as Java measures it.
fn bounds(outlines: &[Vec<Op>]) -> (Point, Point) {
    let mut low = Point { x: 1e6, y: 1e6 };
    let mut high = Point { x: -1e6, y: -1e6 };
    for ops in outlines {
        let (mut last, mut at) = (Point::default(), Point::default());
        for &op in ops {
            let base = |absolute: bool| if absolute { Point::default() } else { last };
            let plus = |p: Point, a: bool| Point { x: p.x + base(a).x, y: p.y + base(a).y };
            match op {
                Op::Move(p, a) | Op::Line(p, a) | Op::Smooth(p, a) => at = plus(p, a),
                Op::Quad(_, p, a) | Op::Cubic(_, _, p, a) => at = plus(p, a),
                Op::Across(x, a) => at.x = x + base(a).x,
                Op::Down(y, a) => at.y = y + base(a).y,
                Op::Close => at = last,
            }
            last = at;
            low = Point { x: low.x.min(at.x), y: low.y.min(at.y) };
            high = Point { x: high.x.max(at.x), y: high.y.max(at.y) };
        }
    }
    (low, high)
}

/// The silhouettes of an outline, and the whole of it.
fn draw(ops: &[Op]) -> (Vec<Vec<Drawn>>, Vec<Drawn>) {
    let (mut fills, mut whole) = (vec![], vec![]);
    let mut part = vec![];
    // The written numbers of the ends, which decide which way Java thinks a part goes round.
    let mut ends: Vec<Point> = vec![];
    let (mut last, mut start, mut control) = (Point::default(), Point::default(), None);
    for &op in ops {
        let base = |absolute: bool| if absolute { Point::default() } else { last };
        let plus = |p: Point, a: bool| Point { x: p.x + base(a).x, y: p.y + base(a).y };
        let (step, end) = match op {
            Op::Move(p, a) => {
                if clockwise(&ends) {
                    part.push(Drawn::Close);
                    fills.push(std::mem::take(&mut part));
                }
                part.clear();
                ends.clear();
                start = plus(p, a);
                (Drawn::Move(start), p)
            }
            Op::Line(p, a) => (Drawn::Line(plus(p, a)), p),
            Op::Across(x, a) => {
                let to = Point { x: x + base(a).x, y: last.y };
                (Drawn::Line(to), Point { x, y: 0.0 })
            }
            Op::Down(y, a) => {
                let to = Point { x: last.x, y: y + base(a).y };
                (Drawn::Line(to), Point { x: 0.0, y })
            }
            Op::Quad(c, p, a) => (Drawn::Quad(plus(c, a), plus(p, a)), p),
            Op::Cubic(c, d, p, a) => (Drawn::Cubic(plus(c, a), plus(d, a), plus(p, a)), p),
            // Java draws a curve with one control point: the last one seen from the other side.
            Op::Smooth(p, a) => {
                let from: Point = control.unwrap_or(last);
                let mirrored = Point { x: 2.0 * last.x - from.x, y: 2.0 * last.y - from.y };
                (Drawn::Quad(mirrored, plus(p, a)), p)
            }
            Op::Close => {
                part.push(Drawn::Close);
                whole.push(Drawn::Close);
                fills.push(std::mem::take(&mut part));
                ends.clear();
                (last, control) = (start, None);
                continue;
            }
        };
        control = Some(match step {
            Drawn::Quad(c, _) | Drawn::Cubic(_, c, _) => c,
            _ => last,
        });
        if part.is_empty() && !matches!(step, Drawn::Move(_)) {
            part.push(Drawn::Move(last));
        }
        last = match step {
            Drawn::Move(p) | Drawn::Line(p) | Drawn::Quad(_, p) | Drawn::Cubic(_, _, p) => p,
            Drawn::Close => last,
        };
        part.push(step);
        whole.push(step);
        ends.push(end);
    }
    (fills, whole)
}

fn clockwise(points: &[Point]) -> bool {
    let before = points.iter().cycle().skip(points.len().saturating_sub(1));
    let sum: f64 = points.iter().zip(before).map(|(n, m)| (n.x - m.x) * (n.y + m.y)).sum();
    sum < 0.0
}

/// A step in the square from -0.5 to 0.5, with a margin of one unit of the file as in Java.
fn normal(step: Drawn, (low, high): (Point, Point)) -> Drawn {
    let (width, height) = (high.x - low.x + 2.0, high.y - low.y + 2.0);
    let side = width.max(height);
    let middle = Point { x: (low.x + high.x) / 2.0, y: (low.y + high.y) / 2.0 };
    let to = |p: Point| Point { x: (p.x - middle.x) / side, y: (p.y - middle.y) / side };
    match step {
        Drawn::Move(p) => Drawn::Move(to(p)),
        Drawn::Line(p) => Drawn::Line(to(p)),
        Drawn::Quad(a, p) => Drawn::Quad(to(a), to(p)),
        Drawn::Cubic(a, b, p) => Drawn::Cubic(to(a), to(b), to(p)),
        Drawn::Close => Drawn::Close,
    }
}

/// An outline as operations and the way from each position to the next, leaving out steps that are
/// too short to see.
fn encode(steps: &[Drawn]) -> Vec<u8> {
    let mut bytes = vec![];
    let mut at = (0i64, 0i64);
    let round = |p: Point| {
        let scale = f64::from(UNITS);
        ((p.x * scale).round() as i64, (p.y * scale).round() as i64)
    };
    for &step in steps {
        let (code, points): (u8, Vec<Point>) = match step {
            Drawn::Close => (0, vec![]),
            Drawn::Move(p) => (1, vec![p]),
            Drawn::Line(p) => (2, vec![p]),
            Drawn::Quad(a, p) => (3, vec![a, p]),
            Drawn::Cubic(a, b, p) => (4, vec![a, b, p]),
        };
        if code > 1 && points.iter().all(|&p| round(p) == at) {
            continue;
        }
        bytes.push(code);
        for point in points {
            let next = round(point);
            for delta in [next.0 - at.0, next.1 - at.1] {
                number(&mut bytes, ((delta << 1) ^ (delta >> 63)) as usize);
            }
            at = next;
        }
    }
    bytes
}

fn number(out: &mut Vec<u8>, mut value: usize) {
    while value >= 0x80 {
        out.push((value & 0x7F) as u8 | 0x80);
        value >>= 7;
    }
    out.push(value as u8);
}

fn text_to(out: &mut Vec<u8>, text: &str) {
    number(out, text.len());
    out.extend(text.as_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_that_a_game_extends_are_looked_for() {
        let mut asked = Asked::default();
        asked.read(r#"(piece "Ma" Each) (piece ExtendName piece:"Ma" "Janggi")"#);
        asked.read(r#"(piece "King" Each) (piece Families {"Western"})"#);
        let names = asked.names();
        for name in ["Ma", "MaJanggi", "King", "King_Western"] {
            assert!(names.contains(name), "{name}");
        }
    }

    #[test]
    fn a_final_close_and_a_command_at_the_end_are_dropped_as_in_java() {
        let ops = operations(&tokens("M0 0L10 0 10 10z"));
        assert_eq!(ops.len(), 3);
        // A close in the middle stays.
        assert_eq!(operations(&tokens("M0 0 5 5z m1 1 2 2z")).len(), 5);
    }

    #[test]
    fn curves_without_a_bend_become_lines() {
        let svg =
            r#"<path d="M0 0C10 0 20 0 30 0C40 0 40 20 30 20Q20 20.001 0 20C0 30 0 40 0 0z"/>"#;
        let kinds = |steps: &[Drawn]| -> String {
            let kind = |step: &Drawn| match step {
                Drawn::Move(_) => 'M',
                Drawn::Line(_) => 'L',
                Drawn::Quad(..) => 'Q',
                Drawn::Cubic(..) => 'C',
                Drawn::Close => 'Z',
            };
            steps.iter().map(kind).collect()
        };
        let layers = layers(svg);
        // The last curve goes past its end and comes back.
        assert_eq!(kinds(&layers[0].1), "MLCLC");
    }

    #[test]
    fn a_silhouette_inside_another_is_marked() {
        let count = |svg: &str| layers(svg).iter().filter(|(part, _)| *part == Part::Fill).count();
        let (large, small) = ("M0 0h90v90h-90z", "M20 20h10v10h-10z");
        let beside = "M80 20h30v10h-30z";
        // The last command of a file is dropped, and here it is one that draws nothing.
        let path = |data: &str| format!("<path d=\"{data}M0 0\"/>");
        assert_eq!(count(&(path(large) + &path(small))), 1);
        assert_eq!(count(&(path(small) + &path(large) + &path(large))), 1);
        assert_eq!(count(&(path(large) + &path(beside))), 2);
        // A frame that is bent around a square does not cover it.
        let frame = "M0 0h90v90h-90v-10h80v-70h-80z";
        assert_eq!(count(&(path(frame) + &path(small))), 2);
    }

    #[test]
    fn numbers_may_run_into_each_other() {
        assert_eq!(tokens("c1.5.5-2,3e-4"), ["c", "1.5", ".5", "-2", "0"]);
    }
}
