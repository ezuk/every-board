//! The marks of play: what can be done, what is picked, what has just happened and what is in
//! danger.
//!
//! Every mark has a shape of its own, so none of them depends on colour alone. Each line has a
//! light or dark seam under it, which keeps it visible on any board and on any piece.

use ludii_core::game::{Flags, Game};
use ludii_core::maths;
use ludii_core::play::{Effect, Move, Place, Play};
use ludii_core::site::SiteType;

use super::super::board::Form;
use super::super::frame::Frame;
use super::super::piece::number_width;
use super::super::shape::{Colour, Ink, Path, Pos, Role, Shape, Step};
use super::super::{Panel, Sprite, Use};
use crate::picker;

/// The seams of marks that every player sees. Those of the marks that help have a role.
const SEAM: Colour = Colour::hex(0xFFFFFF).faded(215);
const DARK_SEAM: Colour = Colour::hex(0x1B1C1F).faded(215);

/// What stands out about one site.
#[derive(Clone, Copy, Debug)]
pub(in crate::scene) struct Mark<'a> {
    pub(in crate::scene) place: Place,
    /// Where the marks for the player go.
    pub(in crate::scene) at: Pos,
    /// How far marks around the pieces reach from there.
    pub(in crate::scene) room: f32,
    /// Where the mark of the last move goes.
    pub(in crate::scene) last: Pos,
    /// The layout of the board.
    pub(in crate::scene) form: Form,
    pub(in crate::scene) usable: Use,
    /// Whether what is on it would be taken.
    pub(in crate::scene) taken: bool,
    /// Whether it holds a piece that is in check.
    pub(in crate::scene) checked: bool,
    /// Whether the last move went from or to it.
    pub(in crate::scene) recent: bool,
    /// Whether the site has a colour that can matter, which a tint would change.
    pub(in crate::scene) is_coloured: bool,
    /// Whether its pieces ended the game.
    pub(in crate::scene) decisive: bool,
    /// The pieces on it.
    pub(in crate::scene) pieces: &'a [Sprite],
    /// The sides of a piece on it that covers other sites as well.
    pub(in crate::scene) large: Option<&'a Path>,
    /// How much of a ring around it lies on these pieces, from 0 to 1.
    pub(in crate::scene) covered: f32,
    /// Whether these pieces hide such a ring and are as wide in every direction.
    pub(in crate::scene) is_round: bool,
    /// Whether these pieces hide such a ring and have corners outside it.
    pub(in crate::scene) has_corners: bool,
    /// Whether something is written on these pieces where such a ring goes.
    pub(in crate::scene) written_around: bool,
    /// Whether something is written on the board in the middle of the site.
    pub(in crate::scene) written_below: bool,
}

/// How large the ring around a site that can be touched is, in radii of the site.
pub(in crate::scene) const RING: f32 = 0.93;
/// Where only corners are, in the same radii.
pub(in crate::scene) const CORNERS: f32 = 1.1;
/// If more of a ring there lies on a piece, the piece is large and round.
pub(in crate::scene) const ROUND: f32 = 0.95;
/// If more of a ring than this lies on a piece, it cuts off corners, and a square looks round.
const CUT: f32 = 0.5;
/// Where writing begins to be in the way of marks, in the same radii.
pub(in crate::scene) const WRITING: f32 = 0.8;
/// How large the dot on a free site is, in the same radii.
pub(in crate::scene) const DOT: f32 = 0.26;
/// If more of a ring than this lies on a piece, it would be hidden below the piece.
pub(in crate::scene) const HIDDEN: f32 = 0.8;

/// Adds the marks of one site to a panel.
pub(in crate::scene) fn draw(panel: &mut Panel, frame: &Frame, mark: &Mark<'_>) {
    let Mark { place, at, form, pieces, .. } = *mark;
    let edge = (place.kind == SiteType::Edge)
        .then(|| usize::try_from(place.site).ok().and_then(|edge| frame.edge(edge)))
        .flatten();
    // Whether its pieces would hide what is marked below them.
    let is_hidden = mark.large.is_some() || edge.is_none() && mark.covered >= HIDDEN;
    // The pieces under a raised place would hide what is marked below it.
    let raised = frame.height(place.kind, place.site) > 0;
    if mark.recent && raised {
        let r = frame.radius;
        seamed(&mut panel.over, Path::circle(at, r * 0.97), SEAM, Role::Selected, r * 0.09);
    } else if mark.recent {
        let own = form.outline(frame, place, mark.last);
        if !mark.is_coloured || edge.is_some() {
            panel.under.push(fill(frame, mark, mark.last, own.as_ref(), edge, Role::Recent));
        }
        let marks = if is_hidden { &mut panel.over } else { &mut panel.under };
        let own = mark.large.cloned().or(own).or_else(|| suited(frame, mark, is_hidden));
        recent(marks, frame, mark, own.as_ref());
    }
    let own = mark.large.cloned().or_else(|| form.outline(frame, place, at));
    let around = Around::new(frame, mark, own.as_ref());
    let r = around.room;
    let is_below = around.is_below && !raised;
    if mark.usable == Use::Picked {
        if !raised {
            panel.under.push(fill(frame, mark, at, own.as_ref(), edge, Role::Selected));
        }
        if mark.decisive && is_hidden {
            // A line around a piece that fills its site is hard to see among others.
            let wide = r.max(frame.half_as_wide(place.kind, place.site));
            let dot = Shape::filled(Path::circle(at, wide * 0.35), Role::Selected);
            panel.over.push(dot.edged(DARK_SEAM, wide * 0.1));
        } else if edge.is_none() {
            // Nothing can be touched any more, so the pieces that ended the game stay whole.
            let is_below = is_below || (mark.decisive && !raised);
            let marks = if is_below { &mut panel.under } else { &mut panel.over };
            seamed(marks, around.path(at, r * 0.96), DARK_SEAM, Role::Selected, r * 0.16);
        }
    }
    // Marks around a piece leave what is written on it as it is, unless the piece would hide them.
    let is_under = mark.written_around && mark.covered < HIDDEN && !raised;
    if mark.checked {
        let marks = if is_under { &mut panel.under } else { &mut panel.over };
        seamed(marks, spikes(at, r), SEAM, Role::Danger, r * 0.13);
    }
    // Only what the viewer sees can be said to be in danger.
    let taken = mark.taken && !pieces.is_empty();
    if taken {
        let marks = if is_under { &mut panel.under } else { &mut panel.over };
        seamed(marks, reticle(at, r * 1.02), Role::Edge, Role::Taken, r * 0.15);
    }
    if mark.usable != Use::Open {
        return;
    }
    match edge {
        // A line for each of many crossing edges would hide the board.
        // A line would go through a piece in the middle of an edge.
        Some(edge) if pieces.is_empty() || mark.covered > 0.0 => {
            let (line, wide) =
                if frame.tangled { (dash(edge, at), 1.4) } else { (middle_of(edge), 2.4) };
            let marks = if is_under { &mut panel.under } else { &mut panel.over };
            seamed(marks, line, Role::Edge, Role::Target, (r * 0.3).min(wide));
        }
        // A dot would hide what is written here.
        _ if pieces.is_empty() && mark.written_below => {
            let ring = Path::circle(at, r * RING);
            seamed(&mut panel.over, ring, Role::Edge, Role::Target, r * 0.11);
        }
        // On a rack the place where a piece would land is free, whatever is below it.
        _ if pieces.is_empty() || form == Form::Rack => {
            // A large cell among small ones has a larger dot.
            let larger =
                frame.half_as_wide(place.kind, place.site).max(frame.radius) / frame.radius;
            let dot = (frame.radius * DOT).min(r * 0.5) * larger;
            let dot = Shape::filled(Path::circle(at, dot), Role::Target);
            panel.over.push(dot.edged(Role::Edge, r * 0.08 * larger));
        }
        // The reticle already says that it can be touched.
        _ if taken => {}
        _ => {
            let marks = if is_below { &mut panel.under } else { &mut panel.over };
            seamed(marks, around.path(at, r * RING), Role::Edge, Role::Target, r * 0.11);
        }
    }
}

/// The line of the last move around a piece that hides its site, if the usual line would cut into
/// the piece.
fn suited(frame: &Frame, mark: &Mark<'_>, is_hidden: bool) -> Option<Path> {
    let (at, r) = (mark.last, frame.radius);
    match mark.place.kind {
        _ if !is_hidden => None,
        _ if mark.is_round => Some(Path::circle(at, r * 0.97)),
        SiteType::Vertex if mark.has_corners => Some(frame_around(at, r * RING, None)),
        _ => None,
    }
}

/// The line around what is on a site, which leaves its pieces and numbers as they are.
struct Around {
    /// The outline of a place in a hand.
    ring: Option<Path>,
    /// The sides of the site, if they suit it better than a ring.
    sides: Option<Path>,
    /// How far marks can reach from the middle.
    room: f32,
    /// Whether it lies on a tile that fills the site, which a ring would hide more of.
    is_framed: bool,
    /// The middle and the width of a number in the corner that it would lie on.
    number: Option<(Pos, f32)>,
    /// Whether it goes below the pieces.
    is_below: bool,
}

impl Around {
    fn new(frame: &Frame, mark: &Mark<'_>, own: Option<&Path>) -> Self {
        let Mark { place, at, form, pieces, covered, has_corners, .. } = *mark;
        let r = mark.room;
        let is_cut = covered > CUT && (covered < HIDDEN || has_corners);
        let is_tray = matches!(form, Form::Tray { .. });
        let (ring, own) = if is_tray { (own, None) } else { (None, own) };
        let cell = sides(frame, place, at, pieces, is_cut).filter(|_| ring.or(own).is_none());
        let room = cell.as_ref().map_or(r, |&(room, _)| room);
        let sides = own.cloned().or(cell.map(|(_, sides)| sides));
        let width =
            |piece: &Sprite| number_width(piece).filter(|_| piece.at.distance(at) > r * 0.5);
        let number = pieces.iter().find_map(|piece| Some((piece.at, width(piece)?)));
        // Pieces that lie around the middle of a cell leave enough of its sides free.
        let is_apart = pieces.iter().any(|piece| piece.at.distance(at) > r * 0.5);
        let is_written = mark.written_around && covered < HIDDEN;
        let is_below = is_written
            || match sides {
                Some(_) if own.is_none() => is_apart,
                Some(_) => number.is_some() && mark.large.is_none(),
                None => (is_cut || is_tray || is_apart) && covered < HIDDEN,
            };
        let is_framed = has_corners && covered >= HIDDEN;
        Self {
            ring: ring.cloned(),
            sides,
            room,
            is_framed,
            number: number.filter(|_| !is_below),
            is_below,
        }
    }

    fn path(&self, at: Pos, radius: f32) -> Path {
        match (&self.sides, self.number) {
            (Some(sides), _) => sides.clone(),
            (None, number) if self.is_framed => frame_around(at, radius, number),
            (None, Some(number)) => open_ring(at, radius, number),
            (None, None) => self.ring.clone().unwrap_or_else(|| Path::circle(at, radius)),
        }
    }
}

/// How large marks can be in a cell, and its outline a little further in, if a ring of the usual
/// size would reach past it, if its pieces lie around the ring or if the ring cuts them.
fn sides(
    frame: &Frame,
    place: Place,
    at: Pos,
    pieces: &[Sprite],
    is_cut: bool,
) -> Option<(f32, Path)> {
    let cell = (place.kind == SiteType::Cell).then_some(place.site)?;
    let (outline, room) = (frame.outline(cell)?, frame.clearance(cell, at)?);
    let is_narrow = room < frame.radius * 0.75;
    let is_wide = pieces.iter().any(|piece| piece.at.distance(at) > frame.radius)
        && pieces.iter().all(|piece| outline.contains(piece.at));
    // A site can be close to a side of a cell that is not narrow itself.
    let room = room.max(frame.radius / 2.0).min(frame.radius);
    (is_narrow || is_wide || is_cut).then(|| (room, inset(outline, at)))
}

/// The outline of a cell, drawn a little towards its middle.
fn inset(outline: &Path, middle: Pos) -> Path {
    outline.map(|p| p.towards(middle, 0.09))
}

/// A line with a wider one under it.
fn seamed(shapes: &mut Vec<Shape>, path: Path, seam: impl Into<Ink>, role: Role, width: f32) {
    shapes.push(Shape::lined(path.clone(), seam, width * 1.8));
    shapes.push(Shape::lined(path, role, width));
}

/// A site filled with the colour of a role.
fn fill(
    frame: &Frame,
    mark: &Mark<'_>,
    at: Pos,
    own: Option<&Path>,
    edge: Option<&Path>,
    role: Role,
) -> Shape {
    let place = mark.place;
    match place.kind {
        _ if own.is_some() => Shape::filled(own.cloned().unwrap_or_default(), role),
        SiteType::Cell => {
            let outline = frame.outline(place.site).cloned();
            Shape::filled(outline.unwrap_or_default(), role)
        }
        SiteType::Edge => {
            let width = (frame.radius * 0.6).min(5.0);
            Shape::lined(edge.cloned().unwrap_or_default(), role, width)
        }
        // The tint of the last move lies below its neighbours and is as large as usual.
        SiteType::Vertex if role == Role::Recent => {
            Shape::filled(Path::circle(at, frame.radius), role)
        }
        SiteType::Vertex => Shape::filled(Path::circle(at, mark.room), role),
    }
}

/// The frame around a site of the last move.
fn recent(marks: &mut Vec<Shape>, frame: &Frame, mark: &Mark<'_>, own: Option<&Path>) {
    let (r, place, at) = (mark.room, mark.place, mark.last);
    let outline = match place.kind {
        _ if own.is_some() => own.cloned(),
        SiteType::Cell => frame.outline(place.site).map(|outline| inset(outline, at)),
        SiteType::Vertex => Some(Path::circle(at, r * 0.97)),
        SiteType::Edge => None,
    };
    if let Some(outline) = outline {
        seamed(marks, outline, SEAM, Role::Selected, r * 0.09);
    }
}

/// The cosine of half the angle that a short arc takes up.
const COS_24: f32 = 0.913_545_5;

/// Four short arcs, one towards each corner.
fn reticle(at: Pos, radius: f32) -> Path {
    let arc = |quarter: usize| {
        let middle = 45.0 + 90.0 * quarter as f32;
        let on = |degrees, reach| at.toward(degrees, reach);
        Path(vec![
            Step::Move(on(middle - 24.0, radius)),
            Step::Quad(on(middle, radius / COS_24), on(middle + 24.0, radius)),
        ])
    };
    (0..4).map(arc).fold(Path::default(), Path::and)
}

/// How high a number is and how much stays free around it, compared with the mark next to it.
const HIGH: f32 = 0.76;
const FREE: f32 = 0.06;

/// A square with round corners, open where a number stands in one of the corners on the right. The
/// number is given by its middle and its width.
fn frame_around(at: Pos, reach: f32, number: Option<(Pos, f32)>) -> Path {
    /// How round its corners are.
    const ROUND: f32 = 0.3;
    let Some((number, width)) = number else {
        return Path::rounded(at.moved(-reach, -reach), 2.0 * reach, 2.0 * reach, ROUND * reach);
    };
    let down = if number.y < at.y { -reach } else { reach };
    let p = |x: f32, y: f32| at.moved(x * reach, y * down);
    let side = 1.0 - ROUND;
    let left = (number.x - at.x - width / 2.0) / reach - FREE;
    let top = (number.y - at.y) / down - HIGH / 2.0 - FREE;
    Path(vec![
        Step::Move(p(left.max(-side), 1.0)),
        Step::Line(p(-side, 1.0)),
        Step::Quad(p(-1.0, 1.0), p(-1.0, side)),
        Step::Line(p(-1.0, -side)),
        Step::Quad(p(-1.0, -1.0), p(-side, -1.0)),
        Step::Line(p(side, -1.0)),
        Step::Quad(p(1.0, -1.0), p(1.0, -side)),
        Step::Line(p(1.0, top.max(-side))),
    ])
}

/// A ring that is open where a number stands, given by its middle and its width.
fn open_ring(at: Pos, radius: f32, (number, width): (Pos, f32)) -> Path {
    /// How many arcs it is made of.
    const ARCS: u8 = 8;
    let degrees = |y: f32, x: f32| maths::to_degrees(maths::atan2(y.into(), x.into())) as f32;
    let (dx, dy) = (number.x - at.x, number.y - at.y);
    let away = at.distance(number);
    let high = HIGH * radius;
    // How far the number reaches to both sides, seen from the middle of the ring.
    let side = (width - high).max(0.0) / 2.0 * dy.abs() / away + high / 2.0 + FREE * radius;
    let gap = degrees(side, away);
    let step = (360.0 - 2.0 * gap) / f32::from(ARCS);
    let start = degrees(dy, dx) + gap;
    let on = |arcs: f32, reach: f32| at.toward(start + arcs * step, reach);
    let pulled = radius / maths::cos(maths::to_radians(f64::from(step / 2.0))) as f32;
    let arcs = (0..ARCS).map(f32::from);
    let arcs = arcs.map(|arc| Step::Quad(on(arc + 0.5, pulled), on(arc + 1.0, radius)));
    Path(std::iter::once(Step::Move(on(0.0, radius))).chain(arcs).collect())
}

/// A ring with eight points that stick out, for a piece in check.
fn spikes(at: Pos, radius: f32) -> Path {
    let point = |index: usize| {
        let reach = if index.is_multiple_of(2) { radius * 1.18 } else { radius * 0.95 };
        at.toward(index as f32 * 22.5, reach)
    };
    Path::polygon((0..16).map(point))
}

/// A short line on an edge, around the spot where it is touched.
fn dash(edge: &Path, at: Pos) -> Path {
    let (Some(Step::Move(start)), Some(Step::Line(end) | Step::Cubic(_, _, end))) =
        (edge.0.first(), edge.0.last())
    else {
        return Path::default();
    };
    let half = 3.5 / start.distance(*end).max(7.0);
    let (x, y) = ((end.x - start.x) * half, (end.y - start.y) * half);
    Path::line([at.moved(-x, -y), at.moved(x, y)])
}

/// The part of the line of an edge from 0.3 to 0.7 of its way.
fn middle_of(edge: &Path) -> Path {
    let (from, to) = (0.3, 0.7);
    match *edge.0 {
        [Step::Move(a), Step::Line(b)] => Path::line([a.towards(b, from), a.towards(b, to)]),
        [Step::Move(a), Step::Cubic(b, c, d)] => {
            // Each point is as far along as `parts` say, one for each round of halving the curve.
            let along = |parts: [f32; 3]| {
                let [r, s, t] = parts;
                let (ab, bc, cd) = (a.towards(b, r), b.towards(c, r), c.towards(d, r));
                ab.towards(bc, s).towards(bc.towards(cd, s), t)
            };
            let start = along([from; 3]);
            let pulls = (along([from, from, to]), along([from, to, to]));
            Path(vec![Step::Move(start), Step::Cubic(pulls.0, pulls.1, along([to; 3]))])
        }
        _ => edge.clone(),
    }
}

/// The pieces that the moves which fit what has been picked would take away, or land on.
pub(in crate::scene) fn taken(
    game: &Game,
    play: &Play,
    legal: &[Move],
    picked: &[Place],
) -> Vec<Place> {
    let same = |a: Place, b: Place| (a.kind, a.site) == (b.kind, b.site);
    if picked.is_empty() {
        return vec![];
    }
    let fits = |m: &&Move| {
        let places = picker::places(m);
        places.len() >= picked.len() && places.iter().zip(picked).all(|(&a, &b)| same(a, b))
    };
    let mut taken: Vec<Place> = vec![];
    for gone in legal.iter().filter(fits).flat_map(|m| gone(game, play, m)) {
        if !picked.iter().chain(&taken).any(|&other| same(other, gone)) {
            taken.push(gone);
        }
    }
    taken
}

/// Where a move takes something away, now or at the end of the turn, or lands on another's piece.
fn gone(game: &Game, play: &Play, m: &Move) -> Vec<Place> {
    let lands_on_another = |to: Place| {
        // On top of a stack nothing is taken. With hidden pieces a mark could say whose piece is
        // there.
        !game.flags.has(Flags::HIDDEN)
            && !game.flags.has(Flags::STACKING)
            && play.state.what(to.kind, to.site) != 0
            && play.state.who(to.kind, to.site) != m.mover
    };
    let from = |effect: &Effect| match effect {
        Effect::Moves(inner) => gone(game, play, inner),
        Effect::Remove(at) => vec![*at],
        Effect::RemoveLater { kind, site } => {
            vec![Place::new(kind.unwrap_or(game.default_site), *site)]
        }
        Effect::Shift(shift) if lands_on_another(shift.to) => vec![shift.to],
        _ => vec![],
    };
    m.actions.iter().flat_map(|action| from(&action.effect)).collect()
}

#[cfg(test)]
mod tests {
    use super::super::super::shape::pos;
    use super::*;

    #[test]
    fn a_dash_lies_along_its_line_and_never_reaches_past_the_ends() {
        let line = Path::line([pos(0.0, 0.0), pos(30.0, 0.0)]);
        let ends: Vec<Pos> = dash(&line, pos(10.0, 0.0)).positions().collect();
        assert_eq!(ends, [pos(6.5, 0.0), pos(13.5, 0.0)]);
        let short = Path::line([pos(0.0, 0.0), pos(3.0, 0.0)]);
        let ends: Vec<Pos> = dash(&short, pos(1.5, 0.0)).positions().collect();
        assert_eq!(ends, [pos(0.0, 0.0), pos(3.0, 0.0)]);
    }

    #[test]
    fn a_ring_is_open_where_a_number_stands() {
        let (at, corner) = (pos(50.0, 50.0), pos(56.0, 44.0));
        for width in [7.0, 12.0, 40.0] {
            let ring = open_ring(at, 9.3, (corner, width));
            let ends: Vec<Pos> = ring.0.iter().map(|step| step.along(at, 1.0)).skip(1).collect();
            assert!(ends.iter().all(|end| (end.distance(at) - 9.3).abs() < 0.001), "{ends:?}");
            let free = ends.iter().map(|end| end.distance(corner)).fold(f32::INFINITY, f32::min);
            assert!(free > 3.9, "{width}: {free}");
            // The other side is closed.
            let far = ends.iter().map(|end| end.distance(corner)).fold(0.0, f32::max);
            assert!(far > 17.0, "{width}: {far}");
        }
    }

    #[test]
    fn a_frame_is_open_where_a_number_stands() {
        let at = pos(50.0, 50.0);
        let closed = frame_around(at, 9.0, None);
        assert!(closed.contains(pos(58.5, 50.0)) && closed.contains(pos(50.0, 41.5)));
        for (corner, width) in [(pos(56.0, 56.0), 9.0), (pos(56.0, 44.0), 30.0)] {
            let frame = frame_around(at, 9.0, Some((corner, width)));
            let ends: Vec<Pos> = frame.positions().collect();
            let sides = |p: &Pos| (p.x - at.x).abs().max((p.y - at.y).abs());
            assert!(ends.iter().all(|end| (sides(end) - 9.0).abs() < 0.001), "{ends:?}");
            let free = ends.iter().map(|end| end.distance(corner)).fold(f32::INFINITY, f32::min);
            assert!(free > 3.9, "{width}: {free}");
        }
    }

    #[test]
    fn the_mark_of_a_line_follows_its_curve() {
        let straight = Path::line([pos(0.0, 0.0), pos(10.0, 0.0)]);
        assert_eq!(middle_of(&straight), Path::line([pos(3.0, 0.0), pos(7.0, 0.0)]));
        let curve = Step::Cubic(pos(0.0, 4.0), pos(10.0, 4.0), pos(10.0, 0.0));
        let part = middle_of(&Path(vec![Step::Move(pos(0.0, 0.0)), curve]));
        let ends: Vec<Pos> = part.positions().collect();
        // Where the curve itself is at 0.3 and 0.7: 12t(1 - t) high.
        for (at, x) in [(ends[0], 2.16), (ends[3], 7.84)] {
            assert!(at.distance(pos(x, 2.52)) < 0.001, "{at:?}");
        }
    }
}
