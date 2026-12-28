//! Every place of a scene can be told from the others, touched with a finger and read out.

use std::collections::BTreeSet;
use std::sync::Arc;

use ludii_core::budget::Budget;
use ludii_core::text::{Library, Selection, Source};

use super::frame::SPAN;
use super::shape::{Ink, Path, Role, Step};
use super::*;
use crate::chance::Dice;
use crate::load::{Origin, load};
use crate::session::Session;

/// How wide a space is in Java's font, compared with the height of the letters.
const SPACE: f32 = 0.278;
const PLAY: &str = "(play (move Add (to (sites Empty)))) (end (if (is Full) (result Mover Win)))";

/// A session of a game with this board, these rules for the start and this look.
fn session(board: &str, start: &str, graphics: &str) -> Session {
    let text = format!(
        r#"(game "Test" (players 2) (equipment {{ (board {board}) (piece "Disc" Each) }})
            (rules {start} {PLAY})) (metadata (graphics {{ {graphics} }}))"#
    );
    open(&text)
}

fn open(text: &str) -> Session {
    let source = Source { name: "Test.lud", text };
    let origin = Origin::Pack("Test".into());
    let budget = Budget::unlimited();
    let loaded =
        load(origin, source, Selection::default(), &Library::new(), Dice::new([0; 32]), &budget);
    let loaded = loaded.unwrap_or_else(|e| panic!("{e}"));
    Session::new(Arc::new(loaded), vec![], Dice::new([1; 32]), &budget).expect("a session")
}

fn board(session: &mut Session) -> Panel {
    session.view().scene.panels.swap_remove(0)
}

/// Plays the moves with these numbers.
fn play(session: &mut Session, moves: &[usize]) {
    for &number in moves {
        session.play(number, &Budget::unlimited()).expect("a move");
    }
}

fn texts(shapes: &[Shape]) -> Vec<(&str, Pos, f32)> {
    let texts = shapes.iter().filter_map(|shape| match shape {
        Shape::Text { text, at, size, .. } => Some((text.as_str(), *at, *size)),
        Shape::Path { .. } => None,
    });
    texts.collect()
}

/// Every number is written as wide as its square at most, however long it is.
#[test]
fn huge_numbers_stay_on_their_site() {
    let rules = "(play (move Add (to (sites Empty)))) (end (if (is Full) (result Mover Win)))";
    let die = "(dice d:6 facesByDie:{{1000000 2000000 3000000 4000000 5000000 6000000}} num:1)";
    let games = [
        format!(
            "(game \"Dice\" (players 2) (equipment {{(board (square 3)) (piece \"Disc\" Each) {die}}})
                (rules (play (roll)) (end (if (is Full) (result Mover Win)))))"
        ),
        format!(
            "(game \"Values\" (players 2)
                (equipment {{(board (square 3)) (piece \"Disc\" Each maxValue:1234567)}})
                (rules (start (place \"Disc1\" 4 value:1234567)) {rules}))
             (metadata (graphics {{(show Piece Value) (show Piece Value Middle)}}))"
        ),
    ];
    for (game, digits) in games.iter().zip(["000000", "1234567"]) {
        let scene = open(game).view().scene;
        let shapes: Vec<Shape> = scene.drawings.iter().flat_map(|d| d.shapes.clone()).collect();
        let numbers: Vec<_> =
            texts(&shapes).into_iter().filter(|(text, ..)| text.contains(digits)).collect();
        assert!(!numbers.is_empty(), "{game}");
        for (text, _, size) in numbers {
            assert!(size * 0.55 * text.len() as f32 <= 1.0, "{text} is {size} high");
        }
    }
}

/// How far the two closest places of a panel are apart, compared with the size of a place.
fn closest(panel: &Panel) -> f32 {
    let spots = panel.spots.iter().enumerate();
    let apart = spots.flat_map(|(number, one)| {
        panel.spots[number + 1..].iter().map(|other| one.at.distance(other.at) / one.reach)
    });
    apart.fold(f32::INFINITY, f32::min)
}

#[test]
fn a_large_cell_and_the_small_one_in_its_middle_are_two_places() {
    let nested = "(union (square 3) (scale 3 (square 1))) use:Cell";
    let mut session = session(nested, "", "");
    let panel = board(&mut session);
    let labels: BTreeSet<&str> = panel.spots.iter().map(|spot| spot.label.as_str()).collect();
    assert_eq!((panel.spots.len(), labels.len()), (10, 10), "{labels:?}");
    assert!(closest(&panel) > 0.9, "{}", closest(&panel));
    // The small cells stay where they are, and the large one is touched between them.
    let middle = |cell: usize| panel.spots[cell].at;
    assert_eq!(middle(4), middle(0).towards(middle(8), 0.5));
    for cell in [4, 9] {
        let mut session = self::session(nested, "", "");
        session.touch(0, middle(cell), &Budget::unlimited()).expect("a touch");
        let after = board(&mut session);
        let occupied: Vec<usize> =
            (0..after.spots.len()).filter(|&spot| after.spots[spot].occupied).collect();
        assert_eq!(occupied, [cell]);
    }
}

#[test]
fn each_of_many_nested_cells_is_touched_where_only_it_is() {
    let sides = [1, 3, 5, 7].map(|side| {
        let corner = (7 - side) / 2;
        format!("(shift {corner} {corner} (scale {side} (square 1)))")
    });
    let mut session = session(&format!("(union {{{}}}) use:Cell", sides.join(" ")), "", "");
    let spots = board(&mut session).spots;
    let middle = spots[0].at;
    for (spot, side) in spots.iter().zip([1.0, 3.0, 5.0, 7.0]) {
        let away = (spot.at.x - middle.x).abs().max((spot.at.y - middle.y).abs());
        let half = side / 2.0 * SPAN / 7.0;
        let inner = if side > 1.0 { half - SPAN / 7.0 } else { 0.0 };
        assert!((inner..half).contains(&away), "{side}: {away}");
    }
}

#[test]
fn large_cells_full_of_small_ones_are_all_touched_in_the_same_corner() {
    let mut session = session("(union (square 9) (scale 3 (square 3))) use:Cell", "", "");
    let panel = board(&mut session);
    let aside = |large: usize| {
        let small = (large / 3 * 3 + 1) * 9 + large % 3 * 3 + 1;
        let (at, middle) = (panel.spots[81 + large].at, panel.spots[small].at);
        pos(at.x - middle.x, at.y - middle.y)
    };
    let first = aside(0);
    assert!(first.distance(pos(0.0, 0.0)) > 5.0, "{first:?}");
    for large in 1..9 {
        assert!(aside(large).distance(first) < 0.01, "{large}: {:?}, not {first:?}", aside(large));
    }
}

#[test]
fn a_large_cell_among_small_ones_has_a_larger_dot() {
    let dots = |board: &str| -> Vec<f32> {
        let panel = self::board(&mut session(board, "", ""));
        let is_dot = |shape: &&Shape| {
            matches!(shape, Shape::Path { fill: Some(Ink::Role(Role::Target)), .. })
        };
        let bounds = panel.over.iter().filter(is_dot).filter_map(Shape::bounds);
        bounds.map(|(low, high)| high.x - low.x).collect()
    };
    let nested = dots("(union (square 3) (scale 3 (square 1))) use:Cell");
    assert_eq!(nested.len(), 10);
    assert!(nested[..9].iter().all(|&dot| (dot - nested[0]).abs() < 0.01), "{nested:?}");
    assert!((1.5..2.0).contains(&(nested[9] / nested[0])), "{nested:?}");
    assert_eq!(dots("(square 3)")[0], nested[0]);
}

#[test]
fn a_piece_on_a_large_cell_never_hides_the_one_on_the_small_cell_in_its_middle() {
    let nested = "(union (square 3) (scale 3 (square 1))) use:Cell";
    let full = r#"(start {(place "Disc1" 4) (place "Disc2" 9)})"#;
    let pieces = |graphics: &str| {
        let panel = board(&mut session(nested, full, graphics));
        [4, 9].map(|cell| {
            let piece = panel.pieces.iter().find(|piece| piece.place.site == cell);
            (piece.expect("a piece").at, panel.spots[cell as usize].at)
        })
    };
    let [(small, middle), (large, spot)] = pieces("");
    assert_eq!((small, large), (middle, spot));
    assert_ne!(middle, spot);
    // One that is as large as its cell stays in the middle.
    let [(_, middle), (large, _)] = pieces(r#"(piece Scale "Disc2" 3.0)"#);
    assert_eq!(large, middle);
}

#[test]
fn a_cell_makes_way_only_for_places_that_the_game_uses() {
    let holed = "(add (square 1) vertices:{{0.5 0.5}}) use:Cell";
    let spot = |start: &str| board(&mut session(holed, start, "")).spots[0].clone();
    let middle = spot("").at;
    let aside = spot(r#"(start (place "Disc1" Vertex (centrePoint Vertex)))"#).at;
    assert!(aside.distance(middle) > 1.0, "{aside:?} and {middle:?}");
}

#[test]
fn lines_that_all_cross_have_places_of_their_own() {
    // Every corner of a shape with ten corners is joined to every other.
    let corners = "{7 0.5} {12 2} {14.5 6} {14.5 10} {12 14} {7 15.5} {3 14} {0 10} {0 6} {3 2}";
    let pairs = (0..10).flat_map(|a| (a + 1..10).map(move |b| format!("{{{a} {b}}}")));
    let edges = pairs.collect::<Vec<_>>().join(" ");
    let graph = format!("(graph vertices:{{{corners}}} edges:{{{edges}}}) use:Edge");
    let panel = board(&mut session(&graph, "", ""));
    assert_eq!(panel.spots.len(), 45);
    assert!(closest(&panel) > 0.4, "{}", closest(&panel));
}

#[test]
fn small_places_can_be_enlarged_until_a_finger_fits() {
    let close = |far: usize| {
        format!(
            "(graph vertices:{{{{0 0}} {{1 0}} {{{far} 0}}}} edges:{{{{0 1}} {{1 2}}}}) use:Vertex"
        )
    };
    let squares = |side: usize| format!("(square {side})");
    let boards = [
        (squares(3), 4.0),
        (squares(8), 4.0),
        (squares(30), 4.0),
        (close(60), 8.0),
        (close(300), 37.0),
        (close(3000), 64.0),
        // The layers of a high pyramid are close together.
        ("(square 4 pyramidal:True) use:Vertex".into(), 4.0),
        ("(square 12 pyramidal:True) use:Vertex".into(), 9.0),
    ];
    for (board, zoom) in boards {
        let scene = session(&board, "", "").view().scene;
        assert!((scene.zoom - zoom).abs() < 0.01, "{board}: {}", scene.zoom);
    }
}

#[test]
fn a_panel_with_odd_sizes_can_be_enlarged_a_little() {
    let mut panel = board(&mut session("(square 3)", "", ""));
    let mut zoom = |width: f32, room: f32| {
        panel.width = width;
        panel.zoom(room)
    };
    let odd = [(0.0, 1.0), (f32::NAN, 1.0), (100.0, 0.0), (100.0, f32::NAN), (0.0, 0.0)];
    for (width, room) in odd {
        assert!(ZOOM.contains(&zoom(width, room)), "{width} {room}");
    }
}

#[test]
fn a_tile_that_waits_fits_on_its_place_with_its_lines() {
    let text = r#"(game "Test" (players 2) (equipment { (board (square 3)) (hand Shared size:2)
            (tile "Way" Shared numSides:4 { (path from:0 to:2 colour:1) (path from:1 to:3 colour:2) }) })
        (rules (start {(place "Way" (handSite Shared 0)) (place "Way" (handSite Shared 1))})
            (play (move (from (sites Hand Shared)) (to (sites Empty))))
            (end (if (is Full) (result Mover Win)))))"#;
    let scene = open(text).view().scene;
    let tray = &scene.panels[1];
    assert_eq!(tray.pieces.len(), 2);
    for (piece, spot) in tray.pieces.iter().zip(&tray.spots) {
        assert_eq!(piece.at, spot.at);
        let drawing = scene.drawings.iter().find(|drawing| drawing.name == piece.drawing);
        let shapes = &drawing.expect("a drawing").shapes;
        for (low, high) in shapes.iter().filter_map(Shape::bounds) {
            let reach = [-low.x, -low.y, high.x, high.y].into_iter().fold(0.0, f32::max);
            assert!(reach * piece.size < spot.reach, "{reach}");
        }
    }
}

#[test]
fn a_long_number_fits_on_its_sign() {
    for count in [7, 144, 12_345, 2_000_000_000] {
        let start = format!(r#"(start (place "Disc1" 4 count:{count}))"#);
        let scene = session("(square 3)", &start, "").view().scene;
        let name = format!("number {count}");
        let sign = scene.drawings.iter().find(|drawing| drawing.name == name).expect(&name);
        let [(text, at, size)] = texts(&sign.shapes)[..] else { panic!("{sign:?}") };
        assert_eq!((text, at), (count.to_string().as_str(), pos(0.0, 0.0)));
        assert!(text.len() as f32 * size * 0.55 < 1.0, "{count}: {size}");
        let (low, high) = sign.shapes[0].bounds().expect("a sign");
        assert!(low.x >= -0.51 && high.x <= 0.51, "{count}: {low:?} {high:?}");
        let piece = scene.panels[0].pieces.iter().find(|piece| piece.drawing == name);
        assert!(piece.expect("a sign").size <= 2.0 * scene.panels[0].spots[0].reach + 0.01);
    }
}

#[test]
fn spaces_around_words_move_them_as_in_java() {
    let words = |text: &str| {
        let graphics = format!(r#"(show Symbol text:"{text}" 4)"#);
        let panel = board(&mut session("(square 3)", "", &graphics));
        let shapes = [panel.backdrop.expect("a board").as_slice(), &panel.over].concat();
        let found = texts(&shapes);
        assert_eq!(found[0].0, "a b");
        (found[0].1, found[0].2)
    };
    let (middle, size) = words("a b");
    let (right, _) = words("          a b");
    let (left, _) = words("a b    ");
    assert!((right.x - middle.x - 5.0 * SPACE * size).abs() < 0.01);
    assert!((middle.x - left.x - 2.0 * SPACE * size).abs() < 0.01);
    assert_eq!((right.y, words("  a b  ").0), (middle.y, middle));
}

/// The colour that is on top at a position.
fn on_top(shapes: &[Shape], at: Pos) -> Option<Ink> {
    shapes.iter().rev().find_map(|shape| {
        let Shape::Path { path, fill, stroke } = shape else { return None };
        let line = stroke.filter(|stroke| {
            let mut lines = path.lines().into_iter();
            lines.any(|(from, to)| at.distance_to_line(from, to) <= stroke.width / 2.0)
        });
        line.map(|stroke| stroke.ink).or(fill.filter(|_| path.contains(at)))
    })
}

#[test]
fn borders_of_two_players_meet_without_covering_each_other() {
    let sides = "(regions P1 {(sites Side NE) (sites Side SW)})
        (regions P2 {(sites Side NW) (sites Side SE)}";
    let board = format!("(hex Diamond 5)) {sides}");
    let mut session = session(&board, "", "(board Style ConnectiveGoal)");
    let painter = session.painter();
    let Base { frame, corner, backdrop, .. } = &painter.panels[0];
    let colours = |(from, to): (Pos, Pos)| {
        let at = |part: u8| from.towards(to, f32::from(part) / 20.0).moved(-corner.x, -corner.y);
        [1, 5, 9, 11, 15, 19].map(|part| on_top(backdrop, at(part)))
    };
    // The sides of cells that no other cell has.
    let cells = frame.sites(SiteType::Cell);
    let sides = cells.flat_map(|(cell, _)| frame.outline(cell).expect("a cell").lines());
    let sides: Vec<(Pos, Pos)> = sides.filter(|(from, to)| from != to).collect();
    let middle = |(from, to): (Pos, Pos)| from.towards(to, 0.5);
    let is_outer = |side: &&(Pos, Pos)| {
        let there = |other: &&(Pos, Pos)| middle(**side).distance(middle(**other)) < 0.01;
        sides.iter().filter(there).count() == 1
    };
    let outer: Vec<_> = sides.iter().filter(is_outer).map(|&side| colours(side)).collect();
    assert_eq!((sides.len(), outer.len()), (25 * 6, 38));
    let is_whole = |colours: &&[Option<Ink>; 6]| colours.iter().all(|&ink| ink == colours[0]);
    let (whole, split): (Vec<&[_; 6]>, Vec<&[_; 6]>) = outer.iter().partition(is_whole);
    // At the two blunt corners both players have half of the side that lies between theirs.
    assert_eq!(split.len(), 2, "{outer:?}");
    for [a, b, c, d, e, f] in split {
        assert!(a == b && b == c && d == e && e == f && c != d, "{outer:?}");
    }
    let inks: BTreeSet<String> = whole.iter().map(|colours| format!("{:?}", colours[0])).collect();
    assert_eq!(inks.len(), 2, "{inks:?}");
}

/// A game in which player 1 has some pieces in a hand with 21 places.
fn hand(equipment: &str, start: &str) -> Panel {
    let text = format!(
        r#"(game "Test" (players 2) (equipment {{ (board (square 3)) (hand Each size:21) {equipment} }})
            (rules (start {{ {start} }}) {PLAY}))"#
    );
    open(&text).view().scene.panels.swap_remove(1)
}

#[test]
fn a_tray_ends_below_the_last_row_in_use() {
    let disc = r#"(piece "Disc" Each)"#;
    let tray = |site: usize| hand(disc, &format!(r#"(place "Disc1" (handSite P1 {site}))"#));
    let in_row = tray(0).spots.iter().filter(|spot| spot.at.y == tray(0).spots[0].at.y).count();
    assert!((5..=10).contains(&in_row), "{in_row}");
    for (site, rows) in [(0, 1), (in_row - 1, 1), (in_row, 2), (2 * in_row, 3)] {
        let panel = tray(site);
        assert_eq!(panel.spots.len(), (rows * in_row).min(21));
        let is_place = |at: Pos| on_top(&panel.under, at) == Some(palette::CELLS[5].into());
        let shown: Vec<bool> = panel.spots.iter().map(|spot| is_place(spot.at)).collect();
        assert!(shown.iter().all(|&shown| shown), "{site}");
        assert!((panel.height / tray(0).height - rows as f32).abs() < 0.1, "{site}");
    }
}

#[test]
fn a_domino_is_one_piece_whatever_its_number_is() {
    let text = r#"(game "Test" (players 2)
        (equipment { (boardless Square 9) (hand Each size:3) (dominoes upTo:2) })
        (rules (start { (place "Domino12" (handSite P1)) (place "Domino22" (handSite P2)) })
            (play (move (from (forEach (sites Hand Mover) if:(is Occupied (site))))
                (to (sites LineOfPlay))))
            (end (if (no Moves Next) (result Mover Draw)))))"#;
    let mut session = open(text);
    session.play(0, &Budget::unlimited()).expect("a move");
    let board = board(&mut session);
    assert_eq!(board.pieces.len(), 1, "{:?}", board.pieces);
    let site = board.pieces[0].place;
    let spot = board.spots.iter().find(|spot| spot.place == site).expect("a spot");
    assert!(!spot.label.contains(" of them"), "{}", spot.label);
}

/// The box around a piece as it is painted, without its thinnest lines.
fn painted(scene: &Scene, piece: &Sprite) -> (Pos, Pos) {
    let drawing = scene.drawings.iter().find(|drawing| drawing.name == piece.drawing);
    let shapes = drawing.expect("a drawing").shapes.iter();
    let filled = shapes.filter(|shape| matches!(shape, Shape::Path { fill: Some(_), .. }));
    let placed = filled.filter_map(|shape| shape.placed(piece.at, piece.size, piece.turn).bounds());
    placed.reduce(shape::join).expect("a shape")
}

#[test]
fn marks_in_a_tray_lie_around_a_tile_and_not_behind_its_corners() {
    let text = r#"(game "Test" (players 2) (equipment { (board (square 3)) (hand Shared size:2)
            (tile "Way" Shared numSides:4 { (path from:0 to:2 colour:1) (path from:1 to:3 colour:2) }) })
        (rules (start {(place "Way" (handSite Shared 0)) (place "Way" (handSite Shared 1))})
            (play (move (from (sites Hand Shared)) (to (sites Empty)) copy:True))
            (end (if (is Full) (result Mover Win)))))"#;
    let mut session = open(text);
    let budget = Budget::unlimited();
    let first = session.view().scene;
    session.touch(1, first.panels[1].spots[0].at, &budget).expect("a touch");
    session.touch(0, first.panels[0].spots[4].at, &budget).expect("a touch");
    let scene = session.view().scene;
    assert!(scene.panels[0].spots[4].occupied);
    let tray = &scene.panels[1];
    for (piece, roles) in
        tray.pieces.iter().zip([vec![Role::Target, Role::Selected], vec![Role::Target]])
    {
        let (low, high) = painted(&scene, piece);
        for role in roles {
            let lines = tray.under.iter().chain(&tray.over).filter_map(|shape| match shape {
                Shape::Path { path, stroke: Some(stroke), .. } => {
                    (stroke.ink == Ink::Role(role)).then_some(path)
                }
                _ => None,
            });
            let around = lines.filter(|path| path.contains(piece.at)).collect::<Vec<_>>();
            assert_eq!(around.len(), 1, "{role:?} at {:?}", piece.at);
            for corner in [low, pos(low.x, high.y), high, pos(high.x, low.y)] {
                let corner = corner.towards(piece.at, 0.1);
                assert!(around[0].contains(corner), "{role:?} does not go around {corner:?}");
            }
        }
    }
}

#[test]
fn long_numbers_in_a_tray_stand_below_the_pieces() {
    let text = |count: i32| {
        format!(
            r#"(game "Test" (players 2) (equipment {{ (board (square 3)) (hand Each size:2) (piece "Disc" Each) }})
            (rules (start {{ (place "Disc1" (handSite P1 0) count:{count}) (place "Disc1" (handSite P1 1) count:20) }})
                {PLAY}))"#
        )
    };
    let overlaps = |count: i32| {
        let scene = open(&text(count)).view().scene;
        let tray = &scene.panels[1];
        assert_eq!(tray.pieces.len(), 4);
        let overlap = |two: &[Sprite]| {
            let [piece, number] = [0, 1].map(|at| painted(&scene, &two[at]));
            piece.1.y - number.0.y
        };
        tray.pieces.chunks(2).map(overlap).collect::<Vec<f32>>()
    };
    // All pieces of a tray are drawn alike.
    assert!(overlaps(120).iter().all(|&overlap| overlap < 0.1), "{:?}", overlaps(120));
    assert!(overlaps(20).iter().all(|&overlap| overlap > 1.0), "{:?}", overlaps(20));
}

#[test]
fn a_piece_stands_halfway_between_the_curved_sides_of_its_cell() {
    let mut session = session("(concentric {8 8 8}) use:Cell", "", "");
    let painter = session.painter();
    let frame = &painter.panels[0].frame;
    let (low, high) = frame.bounds;
    let middle = low.towards(high, 0.5);
    let mut rings = 0;
    for (cell, at) in frame.sites(SiteType::Cell) {
        let corners = frame.outline(cell).expect("a cell").0.iter().filter_map(|step| match step {
            shape::Step::Move(p) | shape::Step::Line(p) | shape::Step::Cubic(_, _, p) => Some(*p),
            _ => None,
        });
        let away: Vec<f32> = corners.map(|corner| corner.distance(middle)).collect();
        let near = away.iter().copied().fold(f32::INFINITY, f32::min);
        let far = away.iter().copied().fold(0.0, f32::max);
        if near < 1.0 {
            continue;
        }
        rings += 1;
        let off = at.distance(middle) - f32::midpoint(near, far);
        assert!(off.abs() < 0.05 * (far - near), "{cell}: {off} between {near} and {far}");
    }
    assert!(rings >= 16, "{rings}");
}

#[test]
fn curved_edges_are_touched_on_their_lines_and_leave_the_cells_their_middles() {
    let text = r#"(game "Test" (players 2) (equipment { (board (celtic 4)) (piece "Disc" Each) })
        (rules (play (or (move Add (to (sites Empty))) (move Add (to (sites Empty Edge)))))
            (end (if (is Full) (result Mover Win)))))"#;
    let mut session = open(text);
    let painter = session.painter();
    let frame = &painter.panels[0].frame;
    let mut curved = 0;
    for (edge, at) in frame.sites(SiteType::Edge) {
        let line = frame.edge(edge as usize).expect("a line");
        let near = line.lines().into_iter().map(|(from, to)| at.distance_to_line(from, to));
        assert!(near.fold(f32::INFINITY, f32::min) < 0.2, "{edge} is not on its line");
        curved += usize::from(line.is_curved());
    }
    assert!(curved > 0);
    for (cell, middle) in frame.sites(SiteType::Cell) {
        assert_eq!(frame.spot(SiteType::Cell, cell), Some(middle), "{cell}");
    }
}

#[test]
fn a_region_without_sites_paints_nothing() {
    for sites in ["(sites Occupied by:P1)", "(difference (sites Top) (sites Board))"] {
        for kind in ["Vertex", "Edge"] {
            let look = format!("(region Colour {kind} {sites} regionSiteType:{kind} (colour Red))");
            let board = board(&mut session("(square 3)", "", &look));
            let backdrop = board.backdrop.expect("a backdrop");
            let mut shapes = backdrop.iter().chain(&board.under).chain(&board.over);
            assert!(shapes.all(|shape| shape.bounds().is_some()), "{look}");
        }
    }
}

/// Whether a line or area of the shapes comes within a small distance of a position.
fn is_painted(shapes: &[Shape], at: Pos) -> bool {
    shapes.iter().any(|shape| match shape {
        Shape::Path { path, fill, stroke } => {
            let on_line = stroke.is_some_and(|stroke| {
                let mut lines = path.lines().into_iter();
                lines.any(|(from, to)| at.distance_to_line(from, to) <= stroke.width / 2.0)
            });
            fill.is_some() && path.contains(at) || on_line
        }
        Shape::Text { .. } => false,
    })
}

#[test]
fn a_mark_on_a_free_site_leaves_what_is_written_there_free() {
    let symbol = r#"(show Symbol "3" (sites Centre) scale:.4)"#;
    let mut session = session("(square 3)", "", symbol);
    let panel = board(&mut session);
    let written = texts(panel.backdrop.as_ref().expect("a board"));
    let [("3", at, _)] = written[..] else { panic!("{written:?}") };
    assert!(!is_painted(&panel.over, at));
    assert!(is_painted(&panel.over, panel.spots[0].at), "a dot where nothing is written");
}

#[test]
fn a_ring_lies_below_a_number_that_the_author_puts_on_top_of_a_piece() {
    let text = r#"(game "Test" (players 2)
        (equipment { (board (hex 3)) (piece "Pawn" Each maxValue:99) })
        (rules (start (place "Pawn1" 9 value:30)) (play (move Select (from (sites Occupied by:Mover))))
            (end (if (no Moves Mover) (result Mover Loss)))))
        (metadata (graphics { (show Piece Value Top offsetImage:True) (piece Scale 0.8) }))"#;
    let numbered = board(&mut open(text));
    assert!(numbered.over.is_empty(), "{:?}", numbered.over);
    assert!(!numbered.under.is_empty());
}

#[test]
fn the_mark_of_an_edge_lies_below_a_number_on_its_piece() {
    let text = r#"(game "Test" (players 2)
        (equipment { (board (square 3) use:Edge) (piece "Pawn" Each maxValue:99) })
        (rules (start (place "Pawn1" 4 value:30)) (play (move Select (from (sites Occupied by:Mover))))
            (end (if (no Moves Mover) (result Mover Loss)))))
        (metadata (graphics { (show Piece Value) }))"#;
    let numbered = board(&mut open(text));
    assert!(numbered.over.is_empty(), "{:?}", numbered.over);
    assert!(!numbered.under.is_empty());
}

/// The fill of a role that is painted at some place.
fn role_at(shapes: &[Shape], at: Pos) -> Option<Role> {
    shapes.iter().rev().find_map(|shape| match shape {
        Shape::Path { path, fill: Some(Ink::Role(role)), .. } if path.contains(at) => Some(*role),
        _ => None,
    })
}

#[test]
fn the_last_move_leaves_a_colour_of_the_author_as_it_is() {
    let mut session = session("(square 3)", "", "(region Colour (sites {4}) (colour Red))");
    let budget = Budget::unlimited();
    for (number, site, tint) in [(4, 4, None), (0, 0, Some(Role::Recent))] {
        session.play(number, &budget).expect("a move");
        let panel = board(&mut session);
        let at = panel.spots[site].at;
        assert_eq!(role_at(&panel.under, at), tint, "{site}");
        assert!(is_painted(&panel.under, at.moved(0.0, panel.spots[0].reach * 0.95)), "{site}");
    }
}

#[test]
fn a_thin_slanting_line_is_no_colour_of_a_place() {
    let red = Colour::hex(0xFF_00_00);
    let line = [(0.0, 0.0), (0.2, 0.0), (50.0, 49.8), (50.0, 50.0), (49.8, 50.0), (0.0, 0.2)];
    let line = Path::polygon(line.map(|(x, y)| pos(x, y)));
    let disc = Path::circle(pos(25.0, 25.0), 6.0);
    for (path, colour) in [(line, palette::PAPER), (disc, red)] {
        let colours = piece::colours_at(&[Shape::filled(path, red)], &[pos(25.0, 25.0)], 10.0);
        assert_eq!(colours.into_keys().collect::<Vec<_>>(), [colour.rgb]);
    }
}

#[test]
fn a_small_disc_of_the_author_keeps_its_colour() {
    let disc = r#"(show Symbol "disc" (sites Centre) fillColour:(colour Red) scale:0.6)"#;
    let mut session = session("(square 3)", "", disc);
    play(&mut session, &[4]);
    let panel = board(&mut session);
    assert_eq!(role_at(&panel.under, panel.spots[4].at), None);
}

#[test]
fn the_last_move_has_a_wide_tint_even_if_other_sites_are_near() {
    let tint = |start: &str| {
        let text = format!(
            r#"(game "Test" (players 2)
            (equipment {{ (board (square 3) use:Vertex) (piece "Disc" Each) }})
            (rules {start} (play (move Add (to (sites Empty)))) (end (if (is Full) (result Mover Win)))))
            (metadata (graphics {{ (piece Scale 0.2) }}))"#
        );
        let mut session = open(&text);
        play(&mut session, &[4]);
        let panel = board(&mut session);
        let is_tint = |shape: &&Shape| matches!(shape, Shape::Path { fill: Some(ink), .. } if *ink == Ink::Role(Role::Recent));
        let (low, high) = panel.under.iter().find(is_tint).and_then(Shape::bounds).expect("a tint");
        high.x - low.x
    };
    assert_eq!(tint(r#"(start (place "Disc1" Edge 0))"#), tint(""));
}

#[test]
fn a_symbol_with_a_colour_of_its_own_has_the_dark_lines_of_a_piece() {
    let text = r#"(show Symbol "Barn" (sites Centre) fillColour:(colour Red))"#;
    let mut session = session("(square 3)", "", text);
    let panel = board(&mut session);
    let shapes = panel.backdrop.iter().flat_map(|shapes| shapes.iter()).chain(&panel.under);
    let is_dark = |ink: Ink| ink == palette::EDGE.into();
    let red = Colour::hex(0xFF_00_00);
    let inks: Vec<Ink> = shapes
        .filter(|shape| {
            shape.bounds().is_some_and(|(low, high)| {
                low.distance(panel.spots[4].at).max(high.distance(panel.spots[4].at))
                    < panel.spots[4].reach * 1.5
            })
        })
        .filter_map(|shape| match shape {
            Shape::Path { fill, stroke, .. } => stroke.map(|stroke| stroke.ink).or(*fill),
            Shape::Text { .. } => None,
        })
        .collect();
    assert!(inks.contains(&red.into()), "{inks:?}");
    assert!(inks.into_iter().any(is_dark));
}

#[test]
fn a_mark_leaves_a_gap_where_the_piece_on_another_site_has_a_number() {
    let text = r#"(game "Test" (players 2)
        (equipment { (board (square 3)) (piece "Square" Each) (piece "Disc" Each) })
        (rules
            (start { (place "Square1" 4) (place "Disc1" 7) })
            (play (move Select (from (sites {4}))))
            (end (if (no Moves Mover) (result Mover Loss)))))
        (metadata (graphics {
            (piece Scale "Square" 1.2) (piece Foreground "Disc" text:"7" scale:0.4 offsetY:2)
        }))"#;
    let count = |text: &str| {
        let panel = board(&mut open(text));
        let is_start = |step: &&Step| matches!(step, Step::Move(_));
        let starts = |shape: &Shape| match shape {
            Shape::Path { path, .. } => path.0.iter().filter(is_start).count(),
            Shape::Text { .. } => 0,
        };
        panel.over.iter().map(starts).collect::<Vec<_>>()
    };
    assert_eq!(count(&text.replace(r#"text:"7""#, r#"image:"Dot""#)), [1, 1]);
    assert!(count(text).iter().all(|&starts| starts > 1), "{:?}", count(text));
}

#[test]
fn marks_around_small_pieces_leave_other_sites_free() {
    let text = r#"(game "Test" (players 2)
        (equipment { (board (square 2)) (piece "Disc" Each) })
        (rules
            (start { (place "Disc1" Cell 0) (place "Disc1" Edge 0) (place "Disc1" Vertex 0) })
            (play (or {
                (move Select (from Cell (sites {0}))) (move Select (from Edge (sites {0})))
                (move Select (from Vertex (sites {0})))
            }))
            (end (if (no Moves Mover) (result Mover Loss)))))
        (metadata (graphics { (piece Scale 0.4) }))"#;
    let panel = board(&mut open(text));
    let boxes: Vec<_> = panel.over.iter().filter_map(Shape::bounds).collect();
    // Each mark is a line with a wider one under it.
    assert_eq!(boxes.len(), 6, "{:?}", panel.over);
    for (at, one) in boxes.iter().step_by(2).enumerate() {
        for other in boxes.iter().step_by(2).skip(at + 1) {
            // Rings around neighbours may touch.
            let touch = (one.1.x - one.0.x) * 0.05;
            let beside = |low: f32, high: f32| high < low + touch;
            let apart = beside(other.0.x, one.1.x) || beside(one.0.x, other.1.x);
            let apart = apart || beside(other.0.y, one.1.y) || beside(one.0.y, other.1.y);
            assert!(apart, "{one:?} {other:?}");
        }
    }
}

#[test]
fn a_ring_is_as_small_as_its_piece_allows_if_other_sites_are_near() {
    let ring = |others: &str| {
        let text = format!(
            r#"(game "Test" (players 2) (equipment {{ (board (square 2)) (piece "Disc" Each) }})
            (rules
                (start {{ (place "Disc1" Cell 0) {others} }})
                (play (move Select (from Cell (sites {{0}}))))
                (end (if (no Moves Mover) (result Mover Loss)))))
            (metadata (graphics {{ (piece Scale 0.8) }}))"#
        );
        let panel = board(&mut open(&text));
        let (low, high) = panel.over[0].bounds().expect("a ring");
        high.x - low.x
    };
    // The edge is so near that a ring of half the size would lie on the piece.
    let (alone, crowded) = (ring(""), ring(r#"(place "Disc1" Edge 0)"#));
    assert!((alone * 0.7..alone * 0.95).contains(&crowded), "{crowded} {alone}");
}

#[test]
fn the_last_move_can_be_seen_on_a_piece_that_fills_its_site() {
    for (scale, is_over) in [(0.5, false), (2.0, true)] {
        let mut session = session("(square 3)", "", &format!("(piece Scale {scale})"));
        session.play(4, &Budget::unlimited()).expect("a move");
        let panel = board(&mut session);
        let frame = panel.spots[4].at.moved(0.0, panel.spots[4].reach * 0.95);
        assert_eq!(is_painted(&panel.over, frame), is_over, "{scale}");
    }
}

#[test]
fn the_last_move_has_a_ring_on_a_round_piece_that_fills_its_site() {
    let recent = |piece: &str| {
        let text = format!(
            r#"(game "Test" (players 2) (equipment {{ (board (square 3)) (piece "{piece}" Each) }})
            (rules (play (move Add (to (sites Empty)))) (end (if (no Moves Mover) (result Mover Loss)))))
            (metadata (graphics {{ (piece Scale 1.2) }}))"#
        );
        let mut session = open(&text);
        play(&mut session, &[4]);
        let panel = board(&mut session);
        let is_mark = |shape: &&Shape| {
            matches!(shape, Shape::Path { fill: None, stroke: Some(stroke), .. }
                if stroke.ink == Ink::Role(Role::Selected))
        };
        let mark = panel.over.iter().find(is_mark).cloned();
        let Some(Shape::Path { path, .. }) = mark else { panic!("{piece}: {:?}", panel.over) };
        path.is_curved()
    };
    assert!(recent("Disc"), "a frame would make it look square");
    assert!(!recent("Square"));
}

#[test]
fn the_last_move_leaves_the_number_of_a_large_piece_free() {
    let text = r#"(game "Test" (players 2)
        (equipment { (board (square 3)) (piece "Marble" Each) (hand Each) })
        (rules (start { (place "Marble1" "Hand1" count:4) (place "Marble2" "Hand2" count:4) })
            (play (move (from (sites Occupied by:Mover container:(mover))) (to (sites Empty))))
            (end (if (no Moves Mover) (result Mover Loss)))))
        (metadata (graphics { (piece Scale "Marble" 1.1) }))"#;
    let mut session = open(text);
    play(&mut session, &[0]);
    let scene = session.view().scene;
    let hand = scene.panels.iter().find(|panel| panel.label.ends_with("Player 1")).expect("a hand");
    let number = hand.pieces.iter().find(|piece| piece.drawing == "number 3").expect("a number");
    assert!(hand.over.iter().any(|shape| shape.bounds().is_some()), "the last move is marked");
    let half = number.size * 0.2;
    for (x, y) in [(0.0, 0.0), (half, 0.0), (-half, 0.0), (0.0, half), (0.0, -half)] {
        assert!(!is_painted(&hand.over, number.at.moved(x, y)), "{x} {y}");
    }
}

#[test]
fn a_rack_marks_the_pieces_of_the_line_that_ended_the_game() {
    let text = r#"(game "Test" (players 2) (equipment { (board (rectangle 1 3)) (piece "Disc" Each) })
        (rules (play (move Add (to (sites Board)) stack:True))
            (end (if (is Line 3 byLevel:True) (result Mover Win)))))
        (metadata (graphics { (board Style Connect4) (stackType None) }))"#;
    let mut session = open(text);
    // The first player has the lowest pieces on 0 and 1, and the second one those on them.
    play(&mut session, &[0, 0, 1, 1, 0, 2, 0, 1, 1, 2]);
    let panel = board(&mut session);
    let is_ring = |shape: &&Shape| {
        matches!(shape, Shape::Path { fill: None, stroke: Some(stroke), .. }
            if stroke.ink == Ink::Role(Role::Selected))
    };
    let middle = |shape: &Shape| shape.bounds().map(|(low, high)| low.towards(high, 0.5));
    let marks = panel.under.iter().chain(&panel.over);
    let rings: Vec<Pos> = marks.filter(is_ring).filter_map(middle).collect();
    let is_marked = |piece: &&Sprite| rings.iter().any(|at| at.distance(piece.at) < 0.1);
    let marked = panel.pieces.iter().filter(is_marked).map(|piece| piece.level);
    assert_eq!(marked.collect::<Vec<_>>(), [1, 1, 1]);
}

#[test]
fn a_piece_that_fills_its_site_has_a_dot_if_it_ended_the_game() {
    let text = r#"(game "Test" (players 2) (equipment { (board (square 3)) (piece "Disc" Each) })
        (rules (play (move Add (to (sites Empty)))) (end (if (is Line 2) (result Mover Win)))))
        (metadata (graphics { (piece Scale 2.0) }))"#;
    let mut session = open(text);
    // Player 1 takes 0 and 1, and player 2 takes 8.
    for number in [0, 7, 0] {
        session.play(number, &Budget::unlimited()).expect("a move");
    }
    let panel = board(&mut session);
    let dots = panel.spots.iter().map(|spot| role_at(&panel.over, spot.at));
    let dotted: Vec<_> = dots.enumerate().filter(|(_, role)| role.is_some()).collect();
    assert_eq!(dotted, [(0, Some(Role::Selected)), (1, Some(Role::Selected))]);
}

#[test]
fn the_line_that_ended_a_game_stands_out() {
    let text = r#"(game "Test" (players 2) (equipment { (board (square 3)) (piece "Disc" Each) })
        (rules (play (move Add (to (sites Empty)))) (end (if (is Line 3) (result Mover Win)))))"#;
    let mut session = open(text);
    // Player 1 takes 8, 0, 1 and 2, and player 2 takes 3, 4 and 6.
    for number in [8, 3, 0, 2, 0, 2] {
        session.play(number, &Budget::unlimited()).expect("a move");
    }
    let decided = |panel: &Panel| -> Vec<usize> {
        let marked = panel.spots.iter().enumerate().filter(|(_, spot)| {
            let is_marked = role_at(&panel.under, spot.at) == Some(Role::Selected);
            assert_eq!(is_marked, spot.label.ends_with(", decided the game"), "{}", spot.label);
            is_marked
        });
        marked.map(|(site, _)| site).collect()
    };
    assert!(decided(&board(&mut session)).is_empty());
    session.play(0, &Budget::unlimited()).expect("the last move");
    assert_eq!(decided(&board(&mut session)), [0, 1, 2]);
}

#[test]
fn a_number_on_a_piece_is_left_out_if_another_piece_covers_a_part_of_it() {
    let numbers = |stack: &str| {
        let text = format!(
            r#"(game "Test" (players 2) (equipment {{ (board (square 3)) (piece "Disc" Each) }})
                (rules (start {{ (place Stack "Disc1" 4 state:2) (place Stack "Disc1" 4 state:3) }})
                    (play (move Add (to (sites Empty)) stack:True))
                    (end (if (= 2 (state at:0)) (result Mover Win)))))
                (metadata (graphics {{ (stackType {stack}) }}))"#
        );
        let scene = open(&text).view().scene;
        let drawing = |piece: &Sprite| {
            let mut drawings = scene.drawings.iter();
            drawings.find(|drawing| drawing.name == piece.drawing).expect("a drawing")
        };
        let written =
            |piece: &Sprite| texts(&drawing(piece).shapes).first().map(|text| text.0 == "2");
        scene.panels[0].pieces.iter().map(written).collect::<Vec<_>>()
    };
    assert_eq!(numbers("Default"), [None, Some(false)], "the lower one lies under the upper one");
    assert_eq!(numbers("Backgammon"), [Some(true), Some(false)], "they lie side by side");
}

#[test]
fn the_last_number_of_a_futoshiki_leaves_the_signs_free() {
    let radius = 10.0;
    let frame = |style| {
        let graphics = format!("(board Style {style})");
        let mut session = session("(square 3) use:Vertex", "", &graphics);
        session.play(4, &Budget::unlimited()).expect("a move");
        let panel = board(&mut session);
        let (at, next) = (panel.spots[4].at, panel.spots[5].at);
        let bounds = panel.under.iter().filter_map(Shape::bounds).reduce(shape::join);
        (bounds.expect("a frame").1.x - at.x) / (next.x - at.x) * radius
    };
    // A sign takes up the middle fifth between two boxes.
    assert!(frame("Futoshiki") < 4.0, "{}", frame("Futoshiki"));
    assert!(frame("Graph") > 4.0, "{}", frame("Graph"));
}

#[test]
fn the_ring_of_the_pieces_that_ended_a_game_leaves_them_whole() {
    let text = r#"(game "Test" (players 2) (equipment { (board (square 3)) (piece "Square" Each) })
        (rules (play (move Add (to (sites Empty)))) (end (if (is Line 2) (result Mover Win)))))
        (metadata (graphics { (piece Scale 0.75) }))"#;
    let mut session = open(text);
    // Player 1 takes 0 and 1, and player 2 takes 8.
    play(&mut session, &[0, 7, 0]);
    let panel = board(&mut session);
    let is_ring = |shape: &&Shape| {
        matches!(shape, Shape::Path { fill: None, stroke: Some(stroke), .. }
            if stroke.ink == Ink::Role(Role::Selected))
    };
    let rings = |shapes: &[Shape]| shapes.iter().filter(is_ring).count();
    assert_eq!(rings(&panel.over), 0, "it lies on the corners of the pieces");
    // One of them also has the frame of the last move.
    assert_eq!(rings(&panel.under), 3);
}

#[test]
fn a_letter_on_the_board_is_as_high_as_in_java_and_can_be_read_where_lines_meet() {
    let written = |sites: &str, scale: f32| {
        let symbol = format!(r#"(show Symbol "3" (sites Centre) scale:{scale})"#);
        let panel = board(&mut session(&format!("(square 3) {sites}"), "", &symbol));
        let shapes = panel.backdrop.as_ref().expect("a board");
        let letter = shapes.iter().find_map(|shape| match shape {
            Shape::Text { size, rim, .. } => Some((size / panel.spots[0].reach, rim.is_some())),
            Shape::Path { .. } => None,
        });
        letter.expect("a letter")
    };
    // Java makes the letter itself as high as this part of the site, not its line of text.
    let (small, large) = (0.4 * 2.0 / 0.74, 0.85 * 2.0);
    for (sites, scale, size, has_rim) in [
        ("", 0.4, small, false),
        ("use:Vertex", 0.4, small, true),
        // Marks go around the letter if it does not reach out of the site.
        ("", 1.0, large, false),
        ("", 2.0, large * 2.0, false),
    ] {
        let (found, is_rimmed) = written(sites, scale);
        assert!((found - size).abs() < 0.01, "{sites} {scale}: {found} instead of {size}");
        assert_eq!(is_rimmed, has_rim, "{sites} {scale}");
    }
}

#[test]
fn marks_go_around_every_cell_of_a_large_piece() {
    let text = r#"(game "Test" (players 2)
        (equipment { (board (square 4)) (tile "L" Each { { L F R F F } { R F L F F } }) })
        (rules (start { (place "L1" 2 state:0) (place "L2" 13 state:2) })
            (play (move Select (from (sites Occupied by:Mover))))
            (end (if (no Moves Mover) (result Mover Loss)))))"#;
    let mut session = open(text);
    let around = |session: &mut Session, role: Role| {
        let scene = session.view().scene;
        let panel = &scene.panels[0];
        let mark = panel.over.iter().find_map(|shape| match shape {
            Shape::Path { stroke: Some(stroke), .. } if stroke.ink == Ink::Role(role) => {
                shape.bounds()
            }
            _ => None,
        });
        let piece = |owner: &str| {
            let is_of = |piece: &&Sprite| {
                let spot = panel.spots.iter().find(|spot| spot.place == piece.place);
                spot.is_some_and(|spot| spot.label.contains(owner))
            };
            painted(&scene, panel.pieces.iter().find(is_of).expect("a piece"))
        };
        (mark.expect("a mark"), piece("Player 1"))
    };
    for role in [Role::Target, Role::Selected] {
        let ((low, high), piece) = around(&mut session, role);
        assert!(piece.1.y - piece.0.y > 60.0, "it covers three rows: {piece:?}");
        let is_close = low.distance(piece.0) < 2.0 && high.distance(piece.1) < 2.0;
        assert!(is_close, "{role:?}: {low:?} {high:?} around {piece:?}");
        play(&mut session, &[0]);
    }
}

#[test]
fn the_last_move_can_be_seen_on_a_square_piece_with_a_number_in_its_corner() {
    let text = r#"(game "Test" (players 2)
        (equipment { (board (square 3) use:Vertex) (piece "Disc" Each maxValue:9) })
        (rules (play (move Add (to (sites Empty) (apply (set Value at:(last To) 5)))))
            (end (if (no Moves Mover) (result Mover Loss)))))
        (metadata (graphics { (board Style Go) (piece Background image:"square.svg")
            (piece Scale .26) (show Piece Value CornerLeft valueOutline:True scale:1.5) }))"#;
    let mut session = open(text);
    play(&mut session, &[4]);
    let panel = board(&mut session);
    let spot = panel.spots.iter().find(|spot| spot.occupied).expect("a piece");
    let &Spot { at, reach, .. } = spot;
    // A square frame goes through this place, and a ring would not.
    let side = at.moved(reach * 0.93, reach * 0.55);
    assert!(is_painted(&panel.over, side), "{:?}", panel.over);
}

#[test]
fn a_ring_around_a_group_of_small_pieces_lies_below_them() {
    let text = r#"(game "Test" (players 2) (equipment { (board (square 3)) (piece "Disc" Each) })
        (rules (start (place Stack "Disc1" 4 count:4))
            (play (move Select (from (sites Occupied by:Mover))))
            (end (if (no Moves Mover) (result Mover Loss)))))
        (metadata (graphics { (stackType Ring) (piece Scale 0.5) }))"#;
    let panel = board(&mut open(text));
    let is_ring = |shape: &Shape| {
        matches!(shape, Shape::Path { stroke: Some(stroke), .. }
            if stroke.ink == Ink::Role(Role::Target))
    };
    assert!(!panel.over.iter().any(is_ring), "it cuts through the pieces");
    assert!(panel.under.iter().any(is_ring));
}
