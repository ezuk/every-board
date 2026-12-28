//! Paints shapes into a PNG file, so that a program that can only look at pixels can see a board.

use ludii_app::scene::shape::{Dash, Ink, Path, Pos, Shape, Step, Stroke, pos};

use crate::picture::{PAPER, paint};

/// How many lines of samples each row of pixels has.
const SAMPLES: usize = 4;
/// How many straight lines stand for one curve.
const BENDS: usize = 12;
/// No picture is larger than this on either side.
const LARGEST: f32 = 4096.0;

/// A picture as rows of red, green and blue.
struct Canvas {
    width: usize,
    height: usize,
    pixels: Vec<u8>,
}

/// An outline made of straight lines, and whether it ends where it starts.
type Outline = (Vec<Pos>, bool);

/// Paints shapes from back to front and packs the picture as a PNG file.
pub(crate) fn png(width: f32, height: f32, shapes: &[Shape]) -> Vec<u8> {
    let side = |length: f32| length.clamp(1.0, LARGEST).ceil() as usize;
    let (width, height) = (side(width), side(height));
    let mut canvas = Canvas { width, height, pixels: PAPER.repeat(width * height) };
    for shape in shapes {
        match shape {
            Shape::Path { path, fill, stroke } => {
                let outlines = outlines(path);
                if let Some(ink) = fill {
                    canvas.fill(outlines.iter().map(|(points, _)| points.clone()).collect(), *ink);
                }
                if let Some(stroke) = stroke {
                    canvas.stroke(&outlines, *stroke);
                }
            }
            Shape::Text { text, at, size, ink, rim, bold } => {
                let letters = letters(text, *at, *size);
                let width = size * if *bold { 0.13 } else { 0.085 };
                if let Some(rim) = rim {
                    let stroke =
                        Stroke { ink: *rim, width: width + size * 0.18, dash: Dash::Solid };
                    canvas.stroke(&letters, stroke);
                }
                canvas.stroke(&letters, Stroke { ink: *ink, width, dash: Dash::Solid });
            }
        }
    }
    encode(&canvas)
}

impl Canvas {
    /// Paints everything that the outlines wind around.
    fn fill(&mut self, outlines: Vec<Vec<Pos>>, ink: Ink) {
        let (colour, solid) = paint(ink);
        // Each line that is not level, from top to bottom, with the way it went.
        let mut lines: Vec<(Pos, Pos, i32)> = vec![];
        for points in &outlines {
            let next = points.iter().cycle().skip(1);
            for (&a, &b) in points.iter().zip(next) {
                if a.y < b.y {
                    lines.push((a, b, 1));
                } else if a.y > b.y {
                    lines.push((b, a, -1));
                }
            }
        }
        let top = lines.iter().map(|line| line.0.y).fold(f32::INFINITY, f32::min);
        let bottom = lines.iter().map(|line| line.1.y).fold(f32::NEG_INFINITY, f32::max);
        if lines.is_empty() {
            return;
        }
        lines.sort_by(|a, b| a.0.y.total_cmp(&b.0.y));
        let rows = top.max(0.0) as usize..(bottom.max(0.0).ceil() as usize).min(self.height);
        let mut cover = vec![0.0f32; self.width];
        for row in rows {
            cover.fill(0.0);
            for sample in 0..SAMPLES {
                let y = row as f32 + (sample as f32 + 0.5) / SAMPLES as f32;
                let begun = lines.partition_point(|line| line.0.y <= y);
                let crossed = lines[..begun].iter().filter(|line| line.1.y > y);
                let mut crossings: Vec<(f32, i32)> = crossed
                    .map(|(a, b, way)| (a.x + (b.x - a.x) * (y - a.y) / (b.y - a.y), *way))
                    .collect();
                crossings.sort_by(|a, b| a.0.total_cmp(&b.0));
                let mut winding = 0;
                for pair in crossings.windows(2) {
                    winding += pair[0].1;
                    if winding != 0 {
                        add_span(&mut cover, pair[0].0, pair[1].0);
                    }
                }
            }
            let start = row * self.width * 3;
            let pixels = self.pixels[start..start + self.width * 3].as_chunks_mut::<3>().0;
            for (pixel, &cover) in pixels.iter_mut().zip(&cover) {
                let part = (cover / SAMPLES as f32).min(1.0) * solid;
                if part > 0.0 {
                    for (old, new) in pixel.iter_mut().zip(colour.rgb) {
                        let mixed = f32::from(*old) * (1.0 - part) + f32::from(new) * part;
                        *old = mixed.round() as u8;
                    }
                }
            }
        }
    }

    /// Paints a line along outlines, with round ends and corners.
    fn stroke(&mut self, outlines: &[Outline], stroke: Stroke) {
        let half = (stroke.width / 2.0).max(0.3);
        let mut parts = vec![];
        for (points, closed) in outlines {
            let mut points = points.clone();
            if *closed && let Some(&first) = points.first() {
                points.push(first);
            }
            for piece in broken(&points, stroke) {
                parts.extend(piece.iter().map(|&point| dot(point, half)));
                parts.extend(piece.windows(2).filter_map(|ends| bar(ends[0], ends[1], half)));
            }
        }
        self.fill(parts, stroke.ink);
    }
}

/// Adds one line of samples between two positions.
fn add_span(cover: &mut [f32], from: f32, to: f32) {
    let (from, to) = (from.clamp(0.0, cover.len() as f32), to.clamp(0.0, cover.len() as f32));
    let (first, last) = (from as usize, to as usize);
    if first == last {
        if let Some(cover) = cover.get_mut(first) {
            *cover += to - from;
        }
        return;
    }
    cover[first] += first as f32 + 1.0 - from;
    cover[first + 1..last].iter_mut().for_each(|cover| *cover += 1.0);
    if let Some(cover) = cover.get_mut(last) {
        *cover += to - last as f32;
    }
}

/// The corners of something close to a circle.
fn dot(middle: Pos, radius: f32) -> Vec<Pos> {
    const CORNERS: usize = 16;
    (0..CORNERS).map(|corner| middle.out(corner as f32 * 360.0 / CORNERS as f32, radius)).collect()
}

/// A line as a rectangle that winds the same way as [`dot`].
fn bar(a: Pos, b: Pos, half: f32) -> Option<Vec<Pos>> {
    let length = a.distance(b);
    if length < 1e-4 {
        return None;
    }
    let (dx, dy) = ((b.x - a.x) / length * half, (b.y - a.y) / length * half);
    let bar = vec![a.moved(-dy, dx), b.moved(-dy, dx), b.moved(dy, -dx), a.moved(dy, -dx)];
    let is_same_way = area(&bar) * area(&dot(a, half)) > 0.0;
    Some(if is_same_way { bar } else { bar.into_iter().rev().collect() })
}

fn area(points: &[Pos]) -> f32 {
    let next = points.iter().cycle().skip(1);
    points.iter().zip(next).map(|(a, b)| a.x * b.y - b.x * a.y).sum()
}

/// The pieces of a line that is broken up.
fn broken(points: &[Pos], stroke: Stroke) -> Vec<Vec<Pos>> {
    let (on, off) = match stroke.dash {
        Dash::Solid => return vec![points.to_vec()],
        Dash::Dashed => (stroke.width * 3.0, stroke.width * 3.0),
        Dash::Dotted => (0.0, stroke.width * 2.5),
    };
    let period = on + off;
    let length: f32 = points.windows(2).map(|ends| ends[0].distance(ends[1])).sum();
    if period.is_nan() || period <= 0.01 || length / period > 5000.0 {
        return vec![points.to_vec()];
    }
    let at = |wanted: f32| {
        let mut gone = 0.0;
        for ends in points.windows(2) {
            let step = ends[0].distance(ends[1]);
            if step > 0.0 && gone + step >= wanted {
                return Some(ends[0].towards(ends[1], (wanted - gone) / step));
            }
            gone += step;
        }
        points.last().copied()
    };
    let mut pieces = vec![];
    let mut start = 0.0;
    while start <= length {
        pieces.push(at(start).into_iter().chain(at((start + on).min(length))).collect());
        start += period;
    }
    pieces
}

/// The outlines of a path as straight lines.
fn outlines(Path(steps): &Path) -> Vec<Outline> {
    let mut outlines: Vec<Outline> = vec![];
    for step in steps {
        let from = outlines.last().and_then(|(points, _)| points.last().copied());
        let from = from.unwrap_or(pos(0.0, 0.0));
        let part = |bend: usize| bend as f32 / BENDS as f32;
        let mut go = |to: Vec<Pos>| match outlines.last_mut() {
            Some((points, false)) => points.extend(to),
            _ => outlines.push((std::iter::once(from).chain(to).collect(), false)),
        };
        match *step {
            Step::Move(to) => outlines.push((vec![to], false)),
            Step::Line(to) => go(vec![to]),
            Step::Quad(by, to) => go((1..=BENDS)
                .map(|bend| {
                    let t = part(bend);
                    from.towards(by, t).towards(by.towards(to, t), t)
                })
                .collect()),
            Step::Cubic(a, b, to) => go((1..=BENDS)
                .map(|bend| {
                    let t = part(bend);
                    let (p, q, r) = (from.towards(a, t), a.towards(b, t), b.towards(to, t));
                    p.towards(q, t).towards(q.towards(r, t), t)
                })
                .collect()),
            Step::Close => {
                if let Some((_, closed)) = outlines.last_mut() {
                    *closed = true;
                }
            }
        }
    }
    outlines
}

/// The lines of a text whose middle is on a point.
fn letters(text: &str, at: Pos, size: f32) -> Vec<Outline> {
    // A letter is 4 units wide and 6 high, and capitals are 0.72 of the size of the text.
    let unit = size * 0.72 / 6.0;
    let advance = 5.4 * unit;
    let count = text.chars().count() as f32;
    let left = at.x - (count * advance - 1.4 * unit) / 2.0;
    let mut lines = vec![];
    for (index, letter) in text.chars().enumerate() {
        let corner = pos(left + index as f32 * advance, at.y + 3.0 * unit);
        for line in glyph(letter).split('|').filter(|line| !line.is_empty()) {
            let points = line.split(' ').filter_map(|point| {
                let mut digits = point.chars();
                let x = digits.next()?.to_digit(10)? as f32;
                // Letters stand for what is below the line.
                let y = match digits.next()? {
                    'a' => -1.0,
                    'b' => -2.0,
                    digit => digit.to_digit(10)? as f32,
                };
                Some(corner.moved(x * unit, -y * unit))
            });
            lines.push((points.collect(), false));
        }
    }
    lines
}

/// The lines of a letter: points of two digits, the first counting to the right and the second up.
fn glyph(letter: char) -> &'static str {
    match letter {
        ' ' => "",
        'A' => "00 26 40|12 32",
        'B' => "00 06 36 45 44 33 03|33 42 41 30 00",
        'C' => "45 36 16 05 01 10 30 41",
        'D' => "00 06 26 44 42 20 00",
        'E' => "46 06 00 40|03 33",
        'F' => "46 06 00|03 33",
        'G' => "45 36 16 05 01 10 30 41 43 23",
        'H' => "00 06|40 46|03 43",
        'I' => "10 30|16 36|20 26",
        'J' => "46 41 30 10 01",
        'K' => "00 06|46 03 40",
        'L' => "06 00 40",
        'M' => "00 06 23 46 40",
        'N' => "00 06 40 46",
        'O' => "10 01 05 16 36 45 41 30 10",
        'P' => "00 06 36 45 44 33 03",
        'Q' => "10 01 05 16 36 45 41 30 10|22 40",
        'R' => "00 06 36 45 44 33 03|23 40",
        'S' => "45 36 16 05 04 13 33 42 41 30 10 01",
        'T' => "06 46|26 20",
        'U' => "06 01 10 30 41 46",
        'V' => "06 20 46",
        'W' => "06 10 23 30 46",
        'X' => "00 46|06 40",
        'Y' => "06 23 46|23 20",
        'Z' => "06 46 00 40",
        '0' => "10 01 05 16 36 45 41 30 10|11 35",
        '1' => "15 26 20|10 30",
        '2' => "05 16 36 45 44 00 40",
        '3' => "05 16 36 45 44 33 13|33 42 41 30 10 01",
        '4' => "30 36 02 42",
        '5' => "46 06 03 33 42 41 30 10 01",
        '6' => "45 36 16 05 01 10 30 41 42 33 03",
        '7' => "06 46 10",
        '8' => "13 04 05 16 36 45 44 33 13 02 01 10 30 41 42 33",
        '9' => "01 10 30 41 45 36 16 05 04 13 43",
        'a' => "03 14 34 43 40|42 12 01 10 30 41",
        'b' => "06 00|03 14 34 43 41 30 10 01",
        'c' => "43 34 14 03 01 10 30 41",
        'd' => "46 40|43 34 14 03 01 10 30 41",
        'e' => "02 42 43 34 14 03 01 10 30 41",
        'f' => "36 26 15 10|03 33",
        'g' => "44 4a 3b 1b 0a|43 34 14 03 01 10 30 41",
        'h' => "06 00|03 14 34 43 40",
        'i' => "20 24|26 26",
        'j' => "34 3a 2b 1b|36 36",
        'k' => "06 00|34 02 40",
        'l' => "26 20",
        'm' => "00 04|03 14 23 20|23 34 43 40",
        'n' => "00 04|03 14 34 43 40",
        'o' => "10 01 03 14 34 43 41 30 10",
        'p' => "04 0b|03 14 34 43 41 30 10 01",
        'q' => "44 4b|43 34 14 03 01 10 30 41",
        'r' => "00 04|02 14 34",
        's' => "43 34 14 03 12 32 41 30 10 01",
        't' => "16 11 20 30|04 34",
        'u' => "04 01 10 30 41|44 40",
        'v' => "04 20 44",
        'w' => "04 10 23 30 44",
        'x' | '×' => "00 44|04 40",
        'y' => "04 20|44 1b",
        'z' => "04 44 00 40",
        '-' | '−' | '–' => "03 43",
        '+' => "03 43|21 25",
        '=' => "02 42|04 44",
        '.' => "20 20",
        ',' => "20 1a",
        ':' => "21 21|24 24",
        '/' => "00 46",
        '\'' => "26 24",
        '!' => "26 22|20 20",
        '?' => "05 16 36 45 44 23 22|20 20",
        '(' => "36 24 22 30",
        ')' => "16 24 22 10",
        '%' => "00 46|05 05|41 41",
        '*' => "03 43|11 35|15 31",
        '♠' => "20 23|26 04 13 23 33 44 26",
        '♥' => "20 04 15 24 35 44 20",
        '♦' => "20 03 26 43 20",
        '♣' => "20 23|13 04 15 35 44 33 13",
        _ => "00 06 46 40 00",
    }
}

/// Packs a picture as a PNG file. Every row is written as its difference from the one above, which
/// is mostly nothing, and the runs in that are packed.
fn encode(canvas: &Canvas) -> Vec<u8> {
    let stride = canvas.width * 3;
    let mut raw = Vec::with_capacity((stride + 1) * canvas.height);
    let blank = vec![0; stride];
    let mut above = blank.as_slice();
    for row in canvas.pixels.chunks_exact(stride) {
        raw.push(2);
        raw.extend(row.iter().zip(above).map(|(new, old)| new.wrapping_sub(*old)));
        above = row;
    }
    let mut file = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut header = vec![];
    for side in [canvas.width, canvas.height] {
        header.extend(u32::try_from(side).unwrap_or(0).to_be_bytes());
    }
    // Eight bits for each of three colours, packed and filtered in the usual ways.
    header.extend([8, 2, 0, 0, 0]);
    chunk(&mut file, b"IHDR", &header);
    chunk(&mut file, b"IDAT", &packed(&raw));
    chunk(&mut file, b"IEND", &[]);
    file
}

fn chunk(file: &mut Vec<u8>, kind: &[u8; 4], content: &[u8]) {
    file.extend(u32::try_from(content.len()).unwrap_or(0).to_be_bytes());
    let from = file.len();
    file.extend(kind);
    file.extend(content);
    let mut crc = u32::MAX;
    for &byte in &file[from..] {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = if crc & 1 == 1 { (crc >> 1) ^ 0xedb8_8320 } else { crc >> 1 };
        }
    }
    file.extend((!crc).to_be_bytes());
}

/// Bits that are packed into bytes from the lowest up.
#[derive(Default)]
struct Bits {
    bytes: Vec<u8>,
    waiting: u32,
    count: u32,
}

impl Bits {
    fn add(&mut self, value: u32, count: u32) {
        self.waiting |= value << self.count;
        self.count += count;
        while self.count >= 8 {
            self.bytes.push(self.waiting as u8);
            self.waiting >>= 8;
            self.count -= 8;
        }
    }

    /// Adds a code, whose highest bit comes first.
    fn code(&mut self, code: u32, count: u32) {
        self.add(code.reverse_bits() >> (32 - count), count);
    }

    /// Adds a byte, the end mark or the length of a run, by the fixed table of the format.
    fn symbol(&mut self, symbol: u32) {
        match symbol {
            0..=143 => self.code(0x30 + symbol, 8),
            144..=255 => self.code(0x190 + symbol - 144, 9),
            256..=279 => self.code(symbol - 256, 7),
            _ => self.code(0xc0 + symbol - 280, 8),
        }
    }
}

/// Packs bytes in the zlib format, with long runs of one byte made short.
fn packed(raw: &[u8]) -> Vec<u8> {
    const LONGEST: usize = 258;
    let mut bits = Bits::default();
    // One last block with the fixed table.
    bits.add(1, 1);
    bits.add(1, 2);
    let mut at = 0;
    while at < raw.len() {
        let byte = raw[at];
        bits.symbol(u32::from(byte));
        at += 1;
        loop {
            let run = raw[at..].iter().take(LONGEST).take_while(|&&next| next == byte).count();
            // Only the longest run and those of 3 to 10 have a length without extra bits.
            let run = if run == LONGEST { run } else { run.min(10) };
            match run {
                0..=2 => break,
                LONGEST => bits.symbol(285),
                _ => bits.symbol(254 + run as u32),
            }
            // The run repeats the byte before it.
            bits.code(0, 5);
            at += run;
        }
    }
    bits.symbol(256);
    bits.add(0, 7);
    let (mut a, mut b) = (1u32, 0u32);
    for &byte in raw {
        a = (a + u32::from(byte)) % 65521;
        b = (b + a) % 65521;
    }
    let mut bytes = vec![0x78, 0x01];
    bytes.extend(bits.bytes);
    bytes.extend(((b << 16) | a).to_be_bytes());
    bytes
}
