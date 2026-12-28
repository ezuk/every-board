//! What the author asks to have on the board: coloured sites, lines, symbols and the like.

use std::collections::{BTreeMap, BTreeSet};

use ludii_core::budget::{Budget, CancelFlag};
use ludii_core::game::{Flags, Game};
use ludii_core::play::{Place, Play};
use ludii_core::region::Region;
use ludii_core::site::SiteType;
use ludii_core::state::State;

use super::super::frame::{Frame, SPAN};
use super::super::look::{BoardPart, Curve, Line, Look, RegionColour, Symbol, Weight, Which};
use super::super::shape::{Colour, Path, Pos, Shape, Step, pos};
use super::super::{Sight, palette};
use super::pictures;

/// Far more work than the settings of a game need. All of them share it.
const WORK: u64 = 1 << 24;
/// With this many shapes, the settings that are left are not drawn. No game comes near it.
const MOST: usize = 20_000;
/// How far a curve is pulled along the direction it leaves in, as a part of its length.
const PULL: f32 = 0.333;
/// Symbols whose author names no colour.
const SYMBOL: Colour = Colour::hex(0x3F4937);
/// How wide a space is in the font that Java writes with, compared with the height of its letters.
const SPACE: f32 = 0.278;

/// What goes into one layer of the board.
#[derive(Debug, Default)]
pub(crate) struct Decor {
    /// The colours that the author gives to cells.
    fills: BTreeMap<i32, Colour>,
    /// Edges of the board that the author draws in their own way.
    replaced: BTreeSet<usize>,
    /// What is painted over the empty board.
    pub(crate) over: Vec<Shape>,
}

/// What there is to work with.
#[derive(Clone, Copy)]
struct Scope<'a> {
    game: &'a Game,
    look: &'a Look,
    frame: &'a Frame,
    play: &'a Play,
    /// What the rules of all settings may take together.
    budget: &'a Budget,
    /// Whether settings count that stay the same all game.
    fixed: bool,
    /// Whether settings count that can change during play.
    changing: bool,
}

impl Decor {
    /// The settings that stay the same all game, or else those that can change with the position.
    pub(crate) fn new(game: &Game, look: &Look, frame: &Frame, play: Option<&Play>) -> Self {
        let changing = play.is_some();
        let empty;
        let play = match play {
            Some(play) => play,
            None => {
                empty = Play::new(State::new(game.layout.clone()));
                &empty
            }
        };
        let budget = &Budget::new(WORK, CancelFlag::new());
        let scope = Scope { game, look, frame, play, budget, fixed: !changing, changing };
        // What lies on cells that can change is painted again over their new colours.
        let above = match look.marks.regions.iter().any(|region| region.repaints(game)) {
            true => Scope { fixed: changing, ..scope },
            false => scope,
        };
        let mut decor = Self::default();
        for region in &look.marks.regions {
            decor.region(if region.kind == SiteType::Cell { scope } else { above }, region);
        }
        if look.marks.region_owner {
            decor.owners(scope);
        }
        look.marks.lines.iter().for_each(|line| decor.replace(game, line));
        if above.fixed {
            look.marks.lines.iter().for_each(|line| decor.line(above, line));
        }
        for symbol in &look.marks.symbols {
            decor.symbol(above, symbol);
        }
        // A region without sites has an outline without a line.
        decor.over.retain(|shape| shape.bounds().is_some());
        decor
    }

    /// The coloured cells. They leave `gap` free along their outlines, where there may be lines.
    pub(crate) fn cells<'a>(&'a self, frame: &'a Frame, gap: f32) -> impl Iterator<Item = Shape> {
        let outline = move |(&cell, &colour): (&i32, &Colour)| {
            let middle = frame.centre(SiteType::Cell, cell)?;
            let inner = |p: Pos| {
                let away = p.distance(middle);
                if away > gap { p.towards(middle, gap / away) } else { p }
            };
            Some(Shape::filled(frame.outline(cell)?.map(inner), colour))
        };
        self.fills.iter().filter_map(outline)
    }

    /// Whether a site has a colour of its own.
    pub(crate) fn colours(&self, place: Place) -> bool {
        place.kind == SiteType::Cell && self.fills.contains_key(&place.site)
    }

    /// Whether the board should leave out an edge, which is drawn in the author's way instead.
    pub(crate) fn replaces(&self, edge: usize) -> bool {
        self.replaced.contains(&edge)
    }

    /// Gives words on points a rim in the colour of the board, which parts them from its lines.
    pub(crate) fn part_from_lines(&mut self, game: &Game, ground: Colour) {
        if game.default_site == SiteType::Cell {
            return;
        }
        for shape in &mut self.over {
            if let Shape::Text { rim, .. } = shape {
                rim.get_or_insert(ground.into());
            }
        }
    }

    fn is_full(&self) -> bool {
        self.over.len() >= MOST
    }

    fn region(&mut self, scope: Scope<'_>, region: &RegionColour) {
        if self.is_full() {
            return;
        }
        let Scope { game, look, frame, .. } = scope;
        for (owner, sites) in scope.sites(&region.which) {
            let owner = owner.filter(|&owner| owner > 0);
            let usual = owner.map(|owner| look.players.colour(owner));
            match region.kind {
                // Java has no way to show sites of one kind as another, except cells by their edges.
                kind if kind != region.of && !region.is_outline() => {}
                SiteType::Cell => {
                    let colour = region.colour.or(usual.map(tint)).unwrap_or(tint(SYMBOL));
                    for &site in &sites {
                        self.fills.insert(site, colour);
                    }
                }
                SiteType::Vertex => {
                    let colour = region.colour.or(usual).unwrap_or(SYMBOL);
                    let at = sites.iter().filter_map(|&site| frame.centre(SiteType::Vertex, site));
                    let dots = at.map(|at| Path::circle(at, frame.radius * 0.55));
                    self.over.push(Shape::filled(dots.fold(Path::default(), Path::and), colour));
                }
                SiteType::Edge => {
                    let colour = region.colour.or(usual).unwrap_or(SYMBOL);
                    let edges = match region.is_outline() {
                        true => outer_edges(game, &sites),
                        false => sites.iter().filter_map(|&e| usize::try_from(e).ok()).collect(),
                    };
                    let path = edges.into_iter().filter_map(|edge| frame.edge(edge).cloned());
                    let width = line_width(game, frame) * 2.0 * region.scale;
                    let path = path.fold(Path::default(), Path::and);
                    self.over.push(Shape::lined(path, colour, width));
                }
            }
        }
    }

    /// The sites of each player in the player's colour.
    fn owners(&mut self, scope: Scope<'_>) {
        let Scope { game, look, frame, .. } = scope;
        for (owner, sites) in scope.regions(|_, owner| owner > 0) {
            let colour = look.players.colour(owner);
            if game.default_site == SiteType::Cell {
                for site in sites.iter() {
                    self.fills.insert(site, tint(colour));
                }
            } else {
                for site in sites.iter() {
                    if let Some(at) = frame.centre(SiteType::Vertex, site) {
                        let dot = Path::circle(at, frame.radius * 0.6);
                        let ring = Shape::filled(dot, colour)
                            .edged(Colour::hex(0x7F7F7F), frame.radius * 0.1);
                        self.over.push(ring);
                    }
                }
            }
        }
    }

    /// Notes the edges of the board that a line is drawn in place of.
    fn replace(&mut self, game: &Game, line: &Line) {
        if line.kind != SiteType::Vertex {
            return;
        }
        let edges = game.equipment.board.topology.edges.iter().enumerate();
        let ends = line.ends.map(|end| usize::try_from(end).ok());
        let joins = |vertices: &[usize]| {
            ends.iter().all(|end| end.is_some_and(|end| vertices.contains(&end)))
        };
        let same = edges.filter(|(_, edge)| joins(&edge.vertices));
        self.replaced.extend(same.map(|(number, _)| number));
    }

    fn line(&mut self, scope: Scope<'_>, line: &Line) {
        if self.is_full() {
            return;
        }
        let Scope { game, look, frame, .. } = scope;
        let [from, to] = line.ends;
        let ends = frame.centre(line.kind, from).zip(frame.centre(line.kind, to));
        let Some((start, end)) = ends else { return };
        let Some((weight, dash)) = line.style else { return };
        // Between points, an added line is one more line of the board. On spaces it has to stand out
        // from the grid.
        let on_points = game.default_site != SiteType::Cell;
        let board = |part| look.board.colour(part);
        let usual = match on_points {
            true => board(BoardPart::InnerEdges).unwrap_or(palette::LINES),
            false => palette::EDGE,
        };
        let colour = line.colour.or_else(|| board(BoardPart::OuterEdges)).unwrap_or(usual);
        if colour.alpha == 0 {
            return;
        }
        let thick = match weight {
            Weight::Thick if on_points => 1.0,
            Weight::Thin if on_points => 0.7,
            Weight::Thick => 1.4,
            Weight::Thin => 1.0,
        };
        let step = match line.curve {
            None => Step::Line(end),
            Some(([ax, ay, bx, by], Curve::Spline)) => {
                let reach = start.distance(end) * PULL;
                let pulled = |p: Pos, x: f32, y: f32| p.moved(x * reach, -y * reach);
                Step::Cubic(pulled(start, ax, ay), pulled(end, bx, by), end)
            }
            Some(([ax, ay, bx, by], Curve::Bezier)) => {
                Step::Cubic(unit(frame, ax, ay), unit(frame, bx, by), end)
            }
        };
        let path = Path(vec![Step::Move(start), step]);
        let width = line_width(game, frame) * thick * line.scale;
        self.over.push(Shape::lined(path, colour, width).broken(dash));
    }

    fn symbol(&mut self, scope: Scope<'_>, symbol: &Symbol) {
        if self.is_full() {
            return;
        }
        let Scope { look, frame, .. } = scope;
        // A picture with a colour of its own has dark lines, like a piece.
        let usual = if symbol.fill.is_some() { palette::EDGE } else { SYMBOL };
        let paint = symbol.edge.or_else(|| look.board.colour(BoardPart::Symbols)).unwrap_or(usual);
        let side = frame.radius * 2.0;
        // A name of one letter or digit stands for itself.
        let image = symbol.image.as_deref();
        let letters = image.filter(|name| name.chars().count() == 1);
        let image = image.filter(|_| letters.is_none());
        let picture = image.and_then(|name| pictures::picture(name, symbol.fill, paint));
        // How high the words are compared with the site. A picture that there is no drawing of is
        // named, as small as it takes to fit.
        let (wide, high) = symbol.scale;
        let unknown = image.filter(|_| picture.is_none());
        let words = letters.map(|letters| (letters, lettering(high)));
        let words = words.or(symbol.text.as_deref().map(|text| (text, high * 0.425)));
        let fitting = |name: &str| (1.5 / name.chars().count() as f32).min(0.5);
        let words = words.or(unknown.map(|name| (name, high * fitting(name))));
        // Words take the fill colour, as in Java.
        let ink = symbol.fill.unwrap_or(paint);
        for (_, sites) in scope.sites(&symbol.which) {
            for site in sites {
                let Some(at) = frame.centre(symbol.kind, site) else { continue };
                let at = at.moved(symbol.offset.0 * side, symbol.offset.1 * side);
                for shape in picture.iter().flatten() {
                    self.over.push(stretched(shape, at, side * wide, side * high, symbol.turn));
                }
                if let Some((words, size)) = words {
                    let size = side * size;
                    let at = at.moved(indent(words) * size, 0.0);
                    self.over.push(Shape::text(words.trim(), at, size, ink));
                }
            }
        }
    }
}

/// How high the font of a letter that stands for itself is, compared with the site. The letter is as
/// high as a picture, as in Java, but leaves room for marks around it on the site.
fn lettering(high: f32) -> f32 {
    /// How high a capital letter is, compared with its font.
    const CAPITAL: f32 = 0.74;
    (high / CAPITAL).min(high.max(1.0) * 0.85)
}

/// How far spaces around words move them to the right, compared with the height of the letters.
fn indent(words: &str) -> f32 {
    let (left, right) = (words.trim_end().chars(), words.trim_start().chars().rev());
    let spaces = |count: usize| count as f32 * SPACE;
    let before = spaces(left.take_while(|letter| letter.is_whitespace()).count());
    let after = spaces(right.take_while(|letter| letter.is_whitespace()).count());
    (before - after) / 2.0
}

impl Scope<'_> {
    /// The board sites of a setting that count here, in the groups the author made, each with the
    /// player who owns it.
    fn sites(self, which: &Which) -> Vec<(Option<i32>, Vec<i32>)> {
        let counts = match which {
            Which::Sites(_) => self.fixed,
            Which::Rule(rule) if rule.changes() => self.changing,
            Which::Rule(_) => self.fixed,
            Which::Named(..) => self.fixed || self.changing,
        };
        if !counts {
            return vec![];
        }
        match which {
            Which::Sites(sites) => vec![(None, sites.clone())],
            Which::Rule(rule) => {
                vec![(None, rule.sites(self.game, self.play, self.budget).iter().collect())]
            }
            Which::Named(name, owner) => {
                let regions = self.regions(|found, whose| {
                    found == name && owner.is_none_or(|owner| owner == whose)
                });
                let listed = |(owner, sites): (i32, Region)| (Some(owner), sites.iter().collect());
                regions.into_iter().map(listed).collect()
            }
        }
    }

    /// The named regions that count here and that a test of name and owner holds for, with their
    /// owners.
    fn regions(self, wanted: impl Fn(&str, i32) -> bool) -> Vec<(i32, Region)> {
        let layers = [(self.fixed, false), (self.changing, true)];
        let layers = layers.into_iter().filter(|&(counts, _)| counts);
        let found =
            |(_, changing)| self.game.region_sites(&wanted, changing, self.play, self.budget);
        layers.flat_map(found).collect()
    }
}

/// What each site costs, where the author asks for it to be written. Signs of sites that are close
/// to each other are smaller.
pub(crate) fn costs(sight: &Sight<'_>, look: &Look, frame: &Frame) -> Vec<Shape> {
    if !look.marks.cost {
        return vec![];
    }
    let sites = SiteType::ALL.into_iter().flat_map(|kind| {
        frame.sites(kind).map(move |(site, at)| (sight.play.cost(kind, site), at))
    });
    let costs: Vec<(i32, Pos)> = sites.filter(|&(cost, _)| cost != 0).collect();
    let room = closest(costs.iter().map(|&(_, at)| at).collect());
    let size = (frame.radius * 0.6).min(room * 0.75).max(1.8);
    let sign = |(cost, at): (i32, Pos)| {
        let chip = Shape::filled(Path::circle(at, size * 0.65), Colour::hex(0xFFFFFF));
        let digits = cost.to_string().len().max(2) as f32;
        let text = Shape::text(cost.to_string(), at, size * 2.0 / digits, palette::EDGE);
        [chip.edged(SYMBOL, size * 0.08), text]
    };
    costs.into_iter().flat_map(sign).collect()
}

/// The distance between the two positions that are closest to each other, apart from equal ones.
fn closest(mut spots: Vec<Pos>) -> f32 {
    // How far along a slanted line a position is. Two of them are at least as far apart as these.
    let along = |at: &Pos| at.x * 0.8 + at.y * 0.6;
    spots.sort_by(|a, b| along(a).total_cmp(&along(b)));
    let mut least = f32::INFINITY;
    for (index, spot) in spots.iter().enumerate() {
        for other in &spots[index + 1..] {
            if along(other) - along(spot) >= least {
                break;
            }
            let away = spot.distance(*other);
            if away > 0.01 {
                least = least.min(away);
            }
        }
    }
    least
}

/// Where a king is in check, or whatever else the author names.
pub(crate) fn checked(sight: &Sight<'_>, look: &Look, frame: &Frame) -> Vec<Place> {
    let game = sight.game;
    // In a game with secrets a mark could give away what threatens.
    if look.marks.checks.is_empty() || game.flags.has(Flags::HIDDEN) {
        return vec![];
    }
    let budget = Budget::new(WORK, CancelFlag::new());
    let kind = game.default_site;
    let is_checked = |site: i32| {
        let what = usize::try_from(sight.play.state.what(kind, site)).unwrap_or(0);
        let Some(component) = game.equipment.components.get(what) else { return false };
        look.marks.checks.iter().any(|check| check.covers(&component.name, component.owner))
            && game.threatens(sight.play, kind, site, &budget)
    };
    let sites = frame.sites(kind).map(|(site, _)| site).filter(|&site| is_checked(site));
    sites.map(|site| Place::new(kind, site)).collect()
}

/// The pieces that ended a game: those of its line, chain, ring or pattern.
pub(crate) fn decisive(sight: &Sight<'_>) -> Vec<Place> {
    let game = sight.game;
    // In a game with secrets a mark could give away what is there.
    if game.flags.has(Flags::HIDDEN) {
        return vec![];
    }
    game.deciding_pieces(sight.play, &Budget::new(WORK, CancelFlag::new()))
}

/// How wide the lines of the board are.
pub(crate) fn line_width(game: &Game, frame: &Frame) -> f32 {
    let base = (frame.radius * 0.08).clamp(0.15, 0.7);
    if game.default_site == SiteType::Cell { base } else { base * 1.6 }
}

/// A colour light enough to stand behind pieces.
fn tint(colour: Colour) -> Colour {
    colour.mixed(Colour::hex(0xFFFFFF), 0.55)
}

/// The edges around some cells: those that only one of them has.
fn outer_edges(game: &Game, cells: &[i32]) -> Vec<usize> {
    let topology = &game.equipment.board.topology;
    let mut uses: BTreeMap<usize, usize> = BTreeMap::new();
    for cell in cells.iter().filter_map(|&cell| usize::try_from(cell).ok()) {
        let edges = topology.cells.get(cell).map_or(&[][..], |cell| &cell.edges);
        edges.iter().for_each(|&edge| *uses.entry(edge).or_default() += 1);
    }
    uses.into_iter().filter(|&(_, times)| times == 1).map(|(edge, _)| edge).collect()
}

/// Where a point is that Java writes with (0, 0) at the bottom left of the board and (1, 1) at the
/// top right.
fn unit(frame: &Frame, x: f32, y: f32) -> Pos {
    let (low, high) = frame.bounds;
    let middle = low.towards(high, 0.5);
    middle.moved((x - 0.5) * SPAN, (0.5 - y) * SPAN)
}

/// A shape of a picture, put somewhere with its own width and height.
fn stretched(shape: &Shape, at: Pos, wide: f32, high: f32, turn: f32) -> Shape {
    let side = wide.max(high);
    if side <= 0.0 {
        return shape.placed(at, 0.0, turn);
    }
    let squashed = shape.map(|p| pos(p.x * wide / side, p.y * high / side));
    squashed.placed(at, side, turn)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_closest_positions_are_found_wherever_they_are() {
        let grid =
            |step: f32| (0..100).map(move |at| pos((at % 10) as f32, (at / 10) as f32 * step));
        assert_eq!(closest(grid(3.0).collect()), 1.0);
        assert!((closest(grid(0.4).collect()) - 0.4).abs() < 0.001);
        assert_eq!(closest(vec![pos(1.0, 1.0), pos(1.0, 1.0), pos(4.0, 5.0)]), 5.0);
        assert_eq!(closest(vec![pos(1.0, 1.0)]), f32::INFINITY);
    }
}
