//! The check of the check: scenes of small games, with faults that it has to notice.

use std::sync::Arc;

use ludii_app::Session;
use ludii_app::chance::Dice;
use ludii_app::load::{Origin, load};
use ludii_app::picker::Offer;
use ludii_app::scene::shape::{Colour, Path, Pos, Role, Shape};
use ludii_app::scene::{Scene, Spot, Sprite, Use};
use ludii_core::budget::Budget;
use ludii_core::text::{Library, Selection, Source};

use super::position::Viewer;
use super::{Cause, Inspector, Task};

const PLACING: &str = r#"(game "Placing" (players 2)
    (equipment {(board (square 3)) (piece "Disc" P1) (piece "Cross" P2)})
    (rules (play (move Add (to (sites Empty)))) (end (if (is Full) (result Mover Win)))))"#;

/// Player 1 may not know what stands on two sites, and nothing at all of two others.
const SECRETS: &str = r#"(game "Secrets" (players 2)
    (equipment {(board (square 4)) (piece "Pawn" Each) (piece "Rook" Each)})
    (rules
        (start {(place "Pawn1" {0 1}) (place "Rook1" {2 3})
            (place "Pawn2" {12 13}) (place "Rook2" {8 14 15})
            (set Hidden What (sites {12 13}) to:P1) (set Hidden (sites {14 15}) to:P1)})
        (play (move Add (to (sites Empty))))
        (end (if (is Full) (result Mover Win)))))"#;

/// Discs of two sizes on a large cell and the small one in its middle, which are not touched in the
/// same place.
const NESTED: &str = r#"(game "Nested" (players 2)
    (equipment {(board (union (square 3) (scale 3 (square 1))) use:Cell)
        (piece "Disc" Each) (piece "DiscLarge" Each)})
    (rules (start {(place "Disc1" 4) (place "DiscLarge2" 9)})
        (play (move Add (piece (id "Disc" Mover)) (to (sites Empty)))) (end (if (is Full) (result Mover Win)))))
(metadata (graphics {(piece Scale "DiscLarge" 2.4)}))"#;

const COUNTING: &str = r#"(game "Counting" (players 2)
    (equipment {(board (square 3)) (hand Each) (piece "Disc" Each)})
    (rules (start {(place "Disc" "Hand" count:7)})
        (play (move (from (handSite Mover)) (to (sites Empty))))
        (end (if (is Full) (result Mover Win)))))"#;

const DOMINOES: &str = r#"(game "Dominoes" (players 2)
    (equipment {(boardless Square 9) (hand Each size:3) (dominoes upTo:2)})
    (rules (start {(place "Domino12" (handSite P1)) (place "Domino22" (handSite P2))})
        (play (move (from (forEach (sites Hand Mover) if:(is Occupied (site))))
            (to (sites LineOfPlay))))
        (end (if (no Moves Next) (result Mover Draw)))))"#;

const THROWING: &str = r#"(game "Throwing" (players 2)
    (equipment {(board (square 6)) (piece "Disc" Each) (dice d:6 num:2)})
    (rules (play (do (roll) next:(move Add (to (sites Empty)))))
        (end (if (is Full) (result Mover Win)))))"#;

/// A deduction puzzle with one number given.
const ANSWERS: &str = r#"(game "Answers" (players 1)
    (equipment {(board (square 3) (values Cell (range 1 3))) (regions {Columns Rows})})
    (rules (start (set {{0 2}})) (play (move Pass)) (end (if (all Passed) (result P1 Win)))))"#;

const STROKES: &str = r#"(game "Strokes" (players 2)
    (equipment {(board (square 4) use:Edge) (piece "Marker" Each)})
    (rules (play (move Add (to (sites Empty)))) (end (if (is Full) (result Mover Win)))))
(metadata (graphics {(board Style PenAndPaper)}))"#;

const BOARDLESS: &str = r#"(game "Boardless" (players 2)
    (equipment {(boardless Square) (piece "Disc" Each)})
    (rules (start (place "Disc1" (centrePoint)))
        (play (move Add (to (sites Around (sites Occupied by:All)))))
        (end (if (is Line 5) (result Mover Win)))))"#;

/// A session of a game before its first move.
fn session(text: &str) -> Session {
    let budget = Budget::unlimited();
    let source = Source { name: "trial", text };
    let origin = Origin::Pack("trial".into());
    let map = Dice::new([0; 32]);
    let loaded = load(origin, source, Selection::default(), &Library::new(), map, &budget);
    Session::new(Arc::new(loaded.unwrap()), vec![], Dice::new([1; 32]), &budget).unwrap()
}

/// A session of a game in which the first legal move was made a few times.
fn played(text: &str, moves: usize) -> Session {
    let mut session = session(text);
    for _ in 0..moves {
        session.play(0, &Budget::unlimited()).unwrap();
    }
    session
}

/// The scene of one viewer.
fn scene(session: &mut Session, viewer: Viewer) -> Scene {
    match viewer {
        Viewer::Player(player) => session.scene_of(player),
        Viewer::All | Viewer::Nobody => session.view().scene,
    }
}

/// What is found once the scene of a viewer has been damaged, after the right scenes have been
/// seen as they are at an earlier turn of a game.
fn found(session: &mut Session, viewer: Viewer, damage: impl FnOnce(&mut Scene)) -> Vec<Cause> {
    found_after(session, 0, viewer, damage)
}

/// The same for the scene after some moves, each the first one that is legal.
fn found_after(
    session: &mut Session,
    moves: usize,
    viewer: Viewer,
    damage: impl FnOnce(&mut Scene),
) -> Vec<Cause> {
    let mut inspector = Inspector::default();
    let players = session.view().players;
    let mut inspect = |session: &mut Session, scene: &Scene, viewer| {
        let offer = if viewer == Viewer::All { session.offer() } else { Offer::default() };
        let task = Task { viewer, players: &players, offer, thorough: true };
        inspector.scene(session, scene, task);
    };
    let viewers = match viewer {
        Viewer::Player(_) => vec![Viewer::Player(1), Viewer::Player(2)],
        other => vec![other],
    };
    for turn in 0..=moves {
        if turn > 0 {
            session.play(0, &Budget::unlimited()).unwrap();
        }
        for &viewer in &viewers {
            let right = scene(session, viewer);
            inspect(session, &right, viewer);
        }
    }
    let mut wrong = scene(session, viewer);
    damage(&mut wrong);
    inspect(session, &wrong, viewer);
    inspector.finish().findings.0.into_keys().collect()
}

/// What is found in a damaged scene with a disc and a cross on the board.
fn in_placing(damage: impl FnOnce(&mut Scene)) -> Vec<Cause> {
    found(&mut played(PLACING, 2), Viewer::All, damage)
}

/// What is found in a damaged scene of player 1, who may not see everything.
fn in_secret(damage: impl FnOnce(&mut Scene)) -> Vec<Cause> {
    found(&mut session(SECRETS), Viewer::Player(1), damage)
}

#[test]
fn right_scenes_have_nothing_wrong() {
    assert_eq!(in_placing(|_| {}), []);
    assert_eq!(in_secret(|_| {}), []);
    assert_eq!(found(&mut played(COUNTING, 2), Viewer::All, |_| {}), []);
}

#[test]
fn a_lost_or_added_picture_is_noticed() {
    let lost = in_placing(|scene| scene.drawings.clear());
    assert!(lost.contains(&Cause::NoDrawing), "{lost:?}");
    assert_eq!(in_placing(|scene| drop(scene.panels[0].pieces.pop())), [Cause::PieceMissing]);
    let twice = in_placing(|scene| {
        let piece = scene.panels[0].pieces[0].clone();
        scene.panels[0].pieces.push(piece);
    });
    assert_eq!(twice, [Cause::PieceExtra]);
    let nowhere = in_placing(|scene| {
        let place = scene.panels[0].spots[5].place;
        let at = scene.panels[0].spots[5].at;
        let piece = Sprite { place, at, ..scene.panels[0].pieces[0].clone() };
        scene.panels[0].pieces.push(piece);
    });
    assert_eq!(nowhere, [Cause::PieceExtra]);
    let empty = in_placing(|scene| scene.drawings[0].shapes.clear());
    assert!(empty.contains(&Cause::Invisible), "{empty:?}");
    let tiny = in_placing(|scene| scene.panels[0].pieces[0].size = 0.1);
    assert_eq!(tiny, [Cause::Invisible]);
}

#[test]
fn a_piece_in_the_wrong_place_is_noticed() {
    let moved = in_placing(|scene| scene.panels[0].pieces[0].at.x += 40.0);
    assert_eq!(moved, [Cause::PieceMissing]);
    let places_swapped = in_placing(|scene| {
        let pieces = &mut scene.panels[0].pieces;
        (pieces[0].at, pieces[1].at) = (pieces[1].at, pieces[0].at);
    });
    assert_eq!(places_swapped, [Cause::PieceMissing]);
    let pictures_swapped = in_placing(|scene| {
        let pieces = &mut scene.panels[0].pieces;
        let drawings = (pieces[0].drawing.clone(), pieces[1].drawing.clone());
        (pieces[1].drawing, pieces[0].drawing) = drawings;
    });
    assert_eq!(pictures_swapped, [Cause::SameLook]);
    let alike = in_placing(|scene| {
        let drawing = scene.panels[0].pieces[0].drawing.clone();
        scene.panels[0].pieces[1].drawing = drawing;
    });
    assert_eq!(alike, [Cause::SameLook]);
}

#[test]
fn a_picture_wider_than_its_site_can_lie_beside_its_spot() {
    let nested = |damage: fn(&mut Sprite)| {
        found(&mut session(NESTED), Viewer::All, |scene| {
            let large = scene.panels[0].pieces.iter_mut().find(|piece| piece.place.site == 9);
            damage(large.unwrap());
        })
    };
    assert_eq!(nested(|_| {}), []);
    let moved = nested(|piece| piece.at.x += 80.0);
    assert_eq!(moved, [Cause::PieceMissing, Cause::Outside]);
    assert_eq!(nested(|piece| piece.size *= 0.3), [Cause::PieceMissing]);
}

#[test]
fn faults_of_spots_are_noticed() {
    let stacked = in_placing(|scene| scene.panels[0].spots[1].at = scene.panels[0].spots[0].at);
    assert!(stacked.contains(&Cause::SpotsCoincide), "{stacked:?}");
    assert!(stacked.contains(&Cause::TouchMisses), "{stacked:?}");
    let moved = in_placing(|scene| scene.panels[0].spots[7].at.x += 25.0);
    assert!(moved.contains(&Cause::TouchMisses), "{moved:?}");
    let distant = in_placing(|scene| scene.zoom = 0.3);
    assert_eq!(distant, [Cause::SitesTooSmall]);
    let close = in_placing(|scene| {
        scene.zoom = 1.0;
        let [one, other, ..] = &mut scene.panels[0].spots[..] else { return };
        other.at = one.at.moved(one.reach * 0.35, 0.0);
    });
    assert!(close.contains(&Cause::SitesTooSmall), "{close:?}");
    assert!(!close.contains(&Cause::SpotsCoincide), "{close:?}");
    let lost = in_placing(|scene| drop(scene.panels[0].spots.pop()));
    assert_eq!(lost, [Cause::SpotMissing, Cause::WrongMark]);
    let unmarked = in_placing(|scene| scene.panels[0].spots[5].usable = Use::None);
    assert_eq!(unmarked, [Cause::WrongMark]);
    let wrongly_marked = in_placing(|scene| scene.panels[0].spots[0].usable = Use::Open);
    assert_eq!(wrongly_marked, [Cause::WrongMark]);
}

#[test]
fn the_answers_of_a_puzzle_have_to_be_written() {
    assert_eq!(found(&mut session(ANSWERS), Viewer::All, |_| {}), []);
    let lost = found(&mut session(ANSWERS), Viewer::All, |scene| {
        scene.panels[0].pieces.clear();
    });
    assert_eq!(lost, [Cause::PieceMissing]);
    let unsaid = found(&mut session(ANSWERS), Viewer::All, |scene| {
        let label = &mut scene.panels[0].spots[0].label;
        *label = label.replace('2', "3");
    });
    assert_eq!(unsaid, [Cause::WrongLabel]);
    let wrong = found(&mut session(ANSWERS), Viewer::All, |scene| {
        for shape in scene.drawings.iter_mut().flat_map(|drawing| &mut drawing.shapes) {
            if let Shape::Text { text, .. } = shape {
                *text = text.replace('2', "3");
            }
        }
    });
    assert_eq!(wrong, [Cause::PieceExtra]);
}

#[test]
fn an_answer_can_be_a_picture_instead_of_a_number() {
    let named = |names: &str| format!("{ANSWERS} (metadata (graphics {{{names}}}))");
    let mines = named(r#"(piece Rename piece:"2" "Bomb") (piece Rename piece:"1" "disc4")"#);
    let two = mines.replace("{{0 2}}", "{{0 2} {4 1}}");
    assert_eq!(found(&mut session(&two), Viewer::All, |_| {}), []);
    let same = named(r#"(piece Rename piece:"2" "Bomb") (piece Rename piece:"1" "Bomb")"#);
    let two = same.replace("{{0 2}}", "{{0 2} {4 1}}");
    assert_eq!(found(&mut session(&two), Viewer::All, |_| {}), [Cause::SameLook]);
}

#[test]
fn a_stroke_has_to_be_on_its_line() {
    let mut session = session(STROKES);
    let board = session.view().scene.panels[0].clone();
    let middle = Pos { x: board.width / 2.0, y: board.height / 2.0 };
    let away = |spot: &&Spot| spot.at.distance(middle);
    let near = board.spots.iter().min_by(|a, b| away(a).total_cmp(&away(b)));
    session.touch(0, near.unwrap().at, &Budget::unlimited()).unwrap();
    assert_eq!(found(&mut session, Viewer::All, |_| {}), []);
    let moved = found(&mut session, Viewer::All, |scene| scene.panels[0].pieces[0].at.y += 20.0);
    assert_eq!(moved, [Cause::PieceMissing]);
}

#[test]
fn a_boardless_board_is_checked_as_it_is_shown() {
    assert_eq!(found(&mut played(BOARDLESS, 3), Viewer::All, |_| {}), []);
    let bare = format!("{PLACING} (metadata (graphics {{(no Board)}}))");
    let hidden = found(&mut session(&bare), Viewer::All, |scene| {
        scene.panels[0].backdrop = Some(Arc::new(vec![]));
    });
    assert_eq!(hidden, []);
}

#[test]
fn faults_of_labels_are_noticed() {
    let unnamed = in_placing(|scene| scene.panels[0].spots[4].label.clear());
    assert_eq!(unnamed, [Cause::NoLabel]);
    let same = in_placing(|scene| {
        scene.panels[0].spots[4].label = scene.panels[0].spots[5].label.clone();
    });
    assert_eq!(same, [Cause::SameLabel]);
    let label = |from: &'static str, to: &'static str| {
        in_placing(move |scene| {
            let label = &mut scene.panels[0].spots[0].label;
            assert!(label.contains(from), "{label}");
            *label = label.replace(from, to);
        })
    };
    assert_eq!(label("disc", "cross"), [Cause::WrongLabel]);
    assert_eq!(label("Player 1", "Player 2"), [Cause::WrongLabel]);
}

#[test]
fn faults_of_panels_are_noticed() {
    let bare = in_placing(|scene| scene.panels[0].backdrop = None);
    assert_eq!(bare, [Cause::NoBackdrop]);
    let empty = Shape::filled(Path(vec![]), Role::Label);
    let hollow = in_placing(|scene| scene.panels[0].over.push(empty.clone()));
    assert_eq!(hollow, [Cause::NoOutline]);
    let gone = found(&mut session(COUNTING), Viewer::All, |scene| drop(scene.panels.pop()));
    assert_eq!(gone, [Cause::PanelMissing]);
    let flat = in_placing(|scene| scene.panels[0].height = 0.0);
    assert!(flat.contains(&Cause::NoSize), "{flat:?}");
    let narrow = in_placing(|scene| scene.panels[0].width = 40.0);
    assert!(narrow.contains(&Cause::Outside), "{narrow:?}");
    let huge = in_placing(|scene| scene.panels[0].width = 10_000.0);
    assert_eq!(huge, [Cause::SitesTooSmall]);
    let lost_number = in_placing(|scene| scene.panels[0].spots[0].at.x = f32::NAN);
    assert!(lost_number.contains(&Cause::NotFinite), "{lost_number:?}");
    let wide = in_placing(|scene| {
        let at = scene.panels[0].spots[4].at;
        scene.panels[0].over.push(Shape::text("far too much", at, 20.0, Role::Label));
    });
    assert_eq!(wide, [Cause::TextTooWide]);
    let large = in_placing(|scene| {
        let shape = scene.drawings[0].shapes[0].clone();
        scene.drawings.push(ludii_app::scene::Drawing {
            name: "unused".into(),
            shapes: vec![shape; 5000],
            body: None,
        });
    });
    assert_eq!(large, [Cause::SceneTooLarge]);
}

/// Changes the picture that a number is written in.
fn write(scene: &mut Scene, number: &str) {
    let written = |shape: &Shape| matches!(shape, Shape::Text { text, .. } if text == "7");
    let drawing = scene.drawings.iter_mut().find(|drawing| drawing.shapes.iter().any(written));
    let shape = drawing.and_then(|drawing| drawing.shapes.iter_mut().find(|shape| written(shape)));
    let Some(Shape::Text { text, .. }) = shape else { panic!("no number is written") };
    *text = number.into();
}

#[test]
fn a_wrong_count_is_noticed() {
    let wrong = found(&mut session(COUNTING), Viewer::All, |scene| write(scene, "6"));
    assert_eq!(wrong, [Cause::PieceExtra, Cause::CountMissing]);
    let lost =
        found(&mut session(COUNTING), Viewer::All, |scene| drop(scene.panels[1].pieces.pop()));
    assert_eq!(lost, [Cause::CountMissing]);
    // The same number on the site next to it is no excuse.
    let moved = found(&mut session(COUNTING), Viewer::All, |scene| {
        let number = scene.panels[1].pieces.pop().unwrap();
        let place = scene.panels[2].spots[0].place;
        scene.panels[2].pieces.push(Sprite { place, ..number });
    });
    assert!(moved.contains(&Cause::CountMissing), "{moved:?}");
}

/// The position has another number where other pieces have theirs.
#[test]
fn a_domino_is_one_piece() {
    assert_eq!(found(&mut played(DOMINOES, 1), Viewer::All, |_| {}), []);
    let numbered = found(&mut played(DOMINOES, 1), Viewer::All, |scene| {
        let domino = scene.panels[0].pieces[0].clone();
        let shapes = vec![Shape::text("5", Pos { x: 0.0, y: 0.0 }, 0.5, Role::Label)];
        scene.drawings.push(ludii_app::scene::Drawing { name: "five".into(), shapes, body: None });
        scene.panels[0].pieces.push(Sprite { drawing: "five".into(), ..domino });
    });
    assert_eq!(numbered, [Cause::PieceExtra]);
}

#[test]
fn dice_have_to_show_what_was_thrown_for_this_turn() {
    assert_eq!(found(&mut played(THROWING, 3), Viewer::All, |_| {}), []);
    let mut session = played(THROWING, 3);
    let faces: Vec<String> =
        session.view().scene.panels[1].pieces.iter().map(|die| die.drawing.clone()).collect();
    assert_ne!(faces[0], faces[1], "the test needs a throw of two numbers");
    let swapped = found(&mut session, Viewer::All, |scene| {
        let dice = &mut scene.panels[1].pieces;
        (dice[0].drawing, dice[1].drawing) = (faces[1].clone(), faces[0].clone());
    });
    assert!(swapped.contains(&Cause::SameLook), "{swapped:?}");
    let misread = found(&mut session, Viewer::All, |scene| {
        let dice = &mut scene.panels[1].spots;
        let (face, _) = dice[1].label.split_once(" in ").unwrap();
        let (_, place) = dice[0].label.split_once(" in ").unwrap();
        dice[0].label = format!("{face} in {place}");
    });
    assert_eq!(misread, [Cause::WrongLabel]);
}

/// Changes the words of the labels of some sites.
fn say(scene: &mut Scene, sites: &[usize], from: &str, to: &str) {
    for &site in sites {
        let label = &mut scene.panels[0].spots[site].label;
        assert!(label.contains(from), "{label}");
        *label = label.replace(from, to);
    }
}

#[test]
fn a_hidden_piece_in_a_label_is_noticed() {
    // Player 1 knows that something of player 2 is there, but not what.
    assert_eq!(in_secret(|scene| say(scene, &[12], "hidden piece", "Pawn")), [Cause::Leak]);
    assert_eq!(in_secret(|scene| say(scene, &[12, 13], "hidden piece", "Pawn")), [Cause::Leak]);
    // Of these player 1 knows nothing.
    assert_eq!(in_secret(|scene| say(scene, &[14], "empty", "Rook of Player 2")), [Cause::Leak]);
    assert_eq!(in_secret(|scene| say(scene, &[14, 15], "empty", "taken")), [Cause::Leak]);
}

#[test]
fn a_hidden_piece_in_a_picture_is_noticed() {
    let mut open = session(SECRETS).scene_of(2);
    let picture = |scene: &Scene, site: i32| {
        let pieces = &scene.panels[0].pieces;
        pieces.iter().find(|piece| piece.place.site == site).unwrap().clone()
    };
    let (pawn, rook) = (picture(&open, 12), picture(&open, 14));
    let drawings = std::mem::take(&mut open.drawings);
    let shown = |sites: &[i32]| {
        in_secret(|scene| {
            for piece in &mut scene.panels[0].pieces {
                if sites.contains(&piece.place.site) {
                    piece.drawing = pawn.drawing.clone();
                }
            }
            scene.drawings = drawings.clone();
            let hidden = session(SECRETS).scene_of(1).drawings;
            scene.drawings.extend(hidden.into_iter().filter(|h| !drawings.contains(h)));
        })
    };
    assert_eq!(shown(&[]), []);
    assert_eq!(shown(&[12]), [Cause::Leak]);
    assert_eq!(shown(&[12, 13]), [Cause::Leak]);
    let there = in_secret(|scene| {
        scene.panels[0].pieces.push(Sprite { drawing: pawn.drawing.clone(), ..rook.clone() });
        scene.drawings = drawings.clone();
        let hidden = session(SECRETS).scene_of(1).drawings;
        scene.drawings.extend(hidden.into_iter().filter(|h| !drawings.contains(h)));
    });
    assert_eq!(there, [Cause::PieceExtra]);
}

#[test]
fn a_mark_on_a_piece_that_may_not_be_known_is_noticed() {
    let marked = in_secret(|scene| {
        let Pos { x, y } = scene.panels[0].spots[14].at;
        let path = ludii_app::scene::shape::Path::circle(Pos { x, y }, 5.0);
        scene.panels[0].under.push(Shape::filled(path, Role::Recent));
    });
    assert_eq!(marked, [Cause::Leak]);
}

/// What is found where a tall stack is drawn without its lowest level, with this piece there.
fn tall_stack(bottom: &str) -> Vec<Cause> {
    let discs = r#"(place Stack "Disc1" 4)"#.repeat(6);
    let text = format!(
        r#"(game "Stacks" (players 2)
    (equipment {{(board (square 3)) (piece "Disc" Each)}})
    (rules (start {{(place Stack "{bottom}" 4) {discs}}})
        (play (move Add (to (sites Empty)))) (end (if (is Full) (result Mover Win)))))"#
    );
    found(&mut session(&text), Viewer::All, |scene| {
        let pieces = &mut scene.panels[0].pieces;
        assert_eq!(pieces[0].level, 0);
        pieces.remove(0);
    })
}

#[test]
fn a_tall_stack_may_leave_out_only_what_its_height_tells() {
    assert_eq!(tall_stack("Disc1"), []);
    assert_eq!(tall_stack("Disc2"), [Cause::Buried]);
}

#[test]
fn a_pile_of_hidden_pieces_needs_only_one_picture() {
    let pile = |hidden: &str| {
        let text = format!(
            r#"(game "Bag" (players 2)
    (equipment {{(board (square 3)) (hand Each) (piece "Pawn" Each) (piece "Rook" Each)}})
    (rules (start {{(place Stack items:{{"Pawn1" "Rook1" "Pawn1"}} (handSite P1)) {hidden}}})
        (play (move Add (to (sites Empty)))) (end (if (is Full) (result Mover Win)))))"#
        );
        found(&mut session(&text), Viewer::Player(1), |scene| {
            let pieces = &mut scene.panels[1].pieces;
            pieces.retain(|piece| piece.level == 2);
        })
    };
    let all = |level| format!("(set Hidden What at:9 level:{level} to:P1)");
    assert_eq!(pile(&[0, 1, 2].map(all).join(" ")), []);
    assert_eq!(pile(""), [Cause::Buried]);
}

#[test]
fn a_symbol_of_the_author_can_stand_for_a_tiny_piece() {
    let found = |symbol: &str| {
        let looks = "(player Colour P1 (colour White)) (piece Scale \"Disc\" 0.06)";
        let graphics = format!("(metadata (graphics {{{looks} {symbol}}}))");
        found(&mut played(&format!("{PLACING} {graphics}"), 1), Viewer::All, |_| {})
    };
    let symbol =
        r#"(show Symbol "Square" (sites Occupied by:P1) fillColour:(colour White) scale:0.7)"#;
    assert_eq!(found(""), [Cause::Invisible]);
    assert_eq!(found(symbol), []);
    assert_eq!(found(&symbol.replace("White", "Red")), [Cause::Invisible]);
}

#[test]
fn a_piece_can_be_anywhere_in_a_large_space() {
    let text = r#"(game "Yard" (players 2)
    (equipment {(board (merge (rectangle 1 6) (shift 0 1 (scale 6 (square 1))))) (piece "Disc" Each)})
    (rules (start (place "Disc1" (sites Top)))
        (play (move Pass)) (end (if (all Passed) (result Mover Win)))))"#;
    let moved = |x: f32| {
        found(&mut session(text), Viewer::All, |scene| {
            let board = &mut scene.panels[0];
            assert!(board.width > 90.0 && board.pieces[0].size < 20.0);
            board.pieces[0].at.x += x;
        })
    };
    assert_eq!(moved(35.0), []);
    assert_eq!(moved(60.0), [Cause::PieceMissing, Cause::Outside]);
}

/// A game that starts with some stacks of seeds and balls.
fn stacks(start: &str, graphics: &str) -> Session {
    session(&format!(
        r#"(game "Stacks" (players 2)
    (equipment {{(board (rectangle 2 7) use:Vertex) (piece "Seed" P1) (piece "Ball" P1)}})
    (rules (start {{{start}}}) (play (move Pass)) (end (if (all Passed) (result Mover Win)))))
(metadata (graphics {{{graphics}}}))"#
    ))
}

#[test]
fn a_larger_piece_can_cover_a_smaller_one_if_the_height_is_written() {
    let sizes = r#"(stackType None) (piece Scale "Seed" 0.4) (piece Scale "Ball" 0.8)"#;
    let found = |start, damage: &dyn Fn(&mut Vec<Sprite>)| {
        let damage = |scene: &mut Scene| damage(&mut scene.panels[0].pieces);
        found(&mut stacks(start, sizes), Viewer::All, damage)
    };
    let nested = r#"(place Stack items:{"Ball1" "Seed1"} 1)"#;
    assert_eq!(found(nested, &|_| {}), []);
    let covered = r#"(place Stack items:{"Seed1" "Ball1"} 1)"#;
    assert_eq!(found(covered, &|_| {}), []);
    assert_eq!(found(covered, &|pieces| drop(pieces.pop())), [Cause::Buried]);
    let removed = found(covered, &|pieces| drop(pieces.remove(0)));
    assert_eq!(removed, [Cause::Buried, Cause::WrongLabel]);
    let lost = found(covered, &|pieces| pieces[0].at.y += 500.0);
    assert!(lost.contains(&Cause::Buried), "{lost:?}");
    // Of equal ones only the highest has a picture.
    let equal = r#"(place Stack items:{"Seed1" "Seed1" "Ball1"} 1)"#;
    assert_eq!(found(equal, &|_| {}), []);
    let same = r#"(place Stack "Seed1" 1 count:2)"#;
    assert_eq!(found(same, &|_| {}), []);
    assert_eq!(found(same, &|pieces| drop(pieces.pop())), [Cause::Buried]);
}

#[test]
fn a_piece_is_hidden_by_a_larger_one_only_where_the_author_wants_it() {
    let sizes = r#"(piece Scale "Seed" 0.4) (piece Scale "Ball" 0.8)"#;
    let start = r#"(place Stack items:{"Seed1" "Ball1" "Ball1" "Ball1" "Ball1" "Ball1"} 1)"#;
    let found = |graphics: &str| {
        found(&mut stacks(start, &format!("{sizes} {graphics}")), Viewer::All, |scene| {
            let board = &mut scene.panels[0];
            let (seed, ball) = (board.pieces[0].level, board.pieces[1].at);
            assert_eq!(seed, 0);
            assert!(board.pieces.iter().any(|piece| piece.drawing == "number 6"));
            board.pieces[0].at = ball;
        })
    };
    assert_eq!(found("(stackType None)"), []);
    assert_eq!(found(""), [Cause::Buried]);
}

#[test]
fn a_label_has_to_say_what_lies_below() {
    let said = |from: &str, to: &str| {
        found(&mut partly_secret(""), Viewer::All, |scene| say(scene, &[6], from, to))
    };
    let below = ". Below it: Player 2 pawn, Player 1 pawn, Player 2 rook";
    assert_eq!(said(below, below), []);
    assert_eq!(said(below, ""), [Cause::WrongLabel]);
    assert_eq!(said("Player 2 rook", "Player 1 pawn"), [Cause::WrongLabel]);
    // Nothing has to be said of a piece that lies unseen under a larger one.
    let sizes = r#"(stackType None) (piece Scale "Seed" 0.4) (piece Scale "Ball" 0.8)"#;
    let covered = r#"(place Stack items:{"Seed1" "Ball1"} 1)"#;
    let mut session = stacks(covered, sizes);
    assert!(!session.view().scene.panels[0].spots[1].label.contains("seed"));
    assert_eq!(found(&mut session, Viewer::All, |_| {}), []);
}

/// A stack of a rook and three pawns, of which player 1 may not know some levels.
fn partly_secret(hidden: &str) -> Session {
    session(&format!(
        r#"(game "Partly" (players 2)
    (equipment {{(board (square 3)) (piece "Pawn" Each) (piece "Rook" Each)}})
    (rules (start {{(place Stack items:{{"Rook2" "Pawn1" "Pawn2" "Pawn1"}} 6)
            (place Stack items:{{"Pawn2" "Pawn1" "Pawn2" "Pawn1"}} 7) {hidden}}})
        (play (move Pass)) (end (if (all Passed) (result Mover Win)))))"#
    ))
}

#[test]
fn a_hidden_level_of_a_stack_is_noticed_wherever_it_shows() {
    let wrong = |hidden: &str, damage: fn(&mut Scene)| {
        found(&mut partly_secret(hidden), Viewer::Player(1), damage)
    };
    let what = "(set Hidden What (sites {6 7}) level:0 to:P1)";
    assert_eq!(wrong(what, |_| {}), []);
    let named = wrong(what, |scene| say(scene, &[6], "hidden piece", "rook"));
    assert_eq!(named, [Cause::Leak]);
    let all = "(set Hidden (sites {6 7}) level:0 to:P1)";
    assert_eq!(wrong(all, |_| {}), []);
    let counted = wrong(all, |scene| say(scene, &[6], "stack of 3", "stack of 4"));
    assert!(counted.contains(&Cause::Leak), "{counted:?}");
}

#[test]
fn a_piece_shows_through_the_hole_of_a_ring() {
    let found = |above: &str| {
        let text = format!(
            r#"(game "Rings" (players 2)
    (equipment {{(board (square 3)) (piece "Disc" P1) (piece "{above}" P1)}})
    (rules (start (place Stack items:{{"Disc1" "{above}1"}} 4))
        (play (move Pass)) (end (if (all Passed) (result Mover Win)))))
(metadata (graphics {{(stackType None) (piece Scale "Disc" 0.9)}}))"#
        );
        found(&mut session(&text), Viewer::All, |scene| {
            let board = &mut scene.panels[0];
            let at = board.spots[4].at;
            board.pieces.iter_mut().for_each(|piece| piece.at = at);
        })
    };
    assert_eq!(found("Ring"), []);
    assert_eq!(found("Square"), [Cause::Buried]);
}

#[test]
fn a_heap_has_to_show_all_of_its_pieces() {
    let heaps = "(board Style Mancala) (stackType Count)";
    let start = r#"(place Stack items:{"Ball1" "Seed1"} 1) (place Stack "Seed1" 2 count:2)
        (place "Ball1" 3)"#;
    assert_eq!(found(&mut stacks(start, heaps), Viewer::All, |_| {}), []);
    let large = format!(r#"{heaps} (piece Scale "Ball" 2.0)"#);
    assert_eq!(found(&mut stacks(start, &large), Viewer::All, |_| {}), []);
    let with_picture_of = |site: i32| {
        found(&mut stacks(start, heaps), Viewer::All, |scene| {
            let pieces = &mut scene.panels[0].pieces;
            let at = |site| pieces.iter().position(|piece| piece.place.site == site).unwrap();
            let (mixed, other) = (at(1), at(site));
            pieces[mixed].drawing = pieces[other].drawing.clone();
        })
    };
    // The next heap holds two seeds.
    assert_eq!(with_picture_of(2), [Cause::SameLook]);
    // A picture of the ball alone says nothing about the seed.
    assert!(with_picture_of(3).contains(&Cause::Buried));
}

#[test]
fn a_pile_of_equal_pieces_is_known_by_its_height() {
    let start = r#"(place Stack "Ball1" 1 count:2) (place "Ball1" 2)"#;
    let found = |start, highest: bool| {
        found(&mut stacks(start, "(stackType Count)"), Viewer::All, |scene| {
            let is_shown = |level| !highest || level > 0;
            scene.panels[0].pieces.retain(|piece| piece.place.site == 2 || is_shown(piece.level));
        })
    };
    assert_eq!(found(start, false), []);
    let mixed = r#"(place Stack items:{"Seed1" "Ball1"} 1) (place "Ball1" 2)"#;
    assert_eq!(found(mixed, false), []);
    assert_eq!(found(mixed, true), [Cause::Buried]);
}

#[test]
fn the_ring_of_a_hole_shows_its_state() {
    let text = r#"(game "Holes" (players 2)
    (equipment {(board (rectangle 2 7) use:Vertex) (piece "Seed" Shared)})
    (rules (start {(place "Seed" 0 count:2) (place "Seed" 1 count:2 state:1)
            (place "Seed" 2 count:2 state:2)})
        (play (if (= 1 (state at:0)) (moveAgain) (move Pass)))
        (end (if (all Passed) (result Mover Win)))))
(metadata (graphics {(board Style Mancala) (show LocalStateHoles)}))"#;
    let is_ring = |shape: &Shape| matches!(shape, Shape::Path { fill: None, .. });
    let damaged = |damage: &dyn Fn(&mut Vec<Shape>)| {
        let damage = |scene: &mut Scene| damage(&mut scene.panels[0].under);
        found(&mut session(text), Viewer::All, damage)
    };
    assert_eq!(damaged(&|_| {}), []);
    assert_eq!(damaged(&|under| under.retain(|shape| !is_ring(shape))), [Cause::SameLook]);
    // The rings of both holes have a wide line below the coloured one.
    let swapped = damaged(&|under| {
        let at = |number| under.iter().enumerate().filter(|(_, s)| is_ring(s)).nth(number);
        let (one, other) = (at(1).unwrap().0, at(3).unwrap().0);
        let [one, other] = under.get_disjoint_mut([one, other]).unwrap();
        let (Shape::Path { stroke: one, .. }, Shape::Path { stroke: other, .. }) = (one, other)
        else {
            return;
        };
        std::mem::swap(one, other);
    });
    assert_eq!(swapped, [Cause::SameLook]);
}

/// A game in which something happens to a ball whenever it moves, with a rule that asks for states
/// and one that asks for values. Player 1 also has a disc, unless it starts with balls only.
fn numbered(start: &str, then: &str) -> Session {
    session(&format!(
        r#"(game "Numbers" (players 2)
    (equipment {{(board (rectangle 1 8)) (piece "Ball" Each) (piece "Disc" Each)}})
    (rules (start {{{start}}})
        (play (move (from (sites Occupied by:P1)) (to (sites Around (from) E))
            (then (and {{(if (= 9 (state at:(last To))) (moveAgain))
                (if (= 9 (value Piece at:(last To))) (moveAgain)) {then}}}))))
        (end (if (no Moves Next) (result Mover Win)))))"#
    ))
}

/// What is found when the first piece looks like the second one after some moves.
fn with_the_picture_of_the_second(session: &mut Session, moves: usize) -> Vec<Cause> {
    found_after(session, moves, Viewer::All, |scene| {
        let pieces = &mut scene.panels[0].pieces;
        pieces[0].drawing = pieces[1].drawing.clone();
    })
}

#[test]
fn an_unusual_state_or_value_has_to_show() {
    // The first of two balls moves and gets another one.
    let two = r#"(place "Ball1" {0 4} state:1 value:5)"#;
    for then in ["(set State at:(last To) 2)", "(set Value at:(last To) 6)"] {
        assert_eq!(with_the_picture_of_the_second(&mut numbered(two, then), 0), []);
        assert_eq!(with_the_picture_of_the_second(&mut numbered(two, then), 1), [Cause::SameLook]);
    }
}

#[test]
fn a_lost_right_has_to_show_only_where_nothing_else_tells() {
    let lose = "(set State at:(last To) 0)";
    let two = r#"(place "Ball1" {0 4} state:1)"#;
    assert_eq!(with_the_picture_of_the_second(&mut numbered(two, lose), 1), [Cause::SameLook]);
    let several = format!(r#"{two} (place "Disc1" 7)"#);
    assert_eq!(with_the_picture_of_the_second(&mut numbered(&several, lose), 1), []);
}

#[test]
fn a_label_has_to_give_the_state_and_the_value() {
    let start = r#"(place "Ball1" {0 4} state:1 value:5)"#;
    let label = |moves: usize, from: &'static str, to: &'static str| {
        let mut session = numbered(start, "(set State at:(last To) 2) (set Value at:(last To) 6)");
        found_after(&mut session, moves, Viewer::All, |scene| {
            let spots = &mut scene.panels[0].spots;
            let label = spots.iter_mut().map(|spot| &mut spot.label).find(|l| l.contains(from));
            let label = label.unwrap_or_else(|| panic!("no label says {from}"));
            *label = label.replace(from, to);
        })
    };
    assert_eq!(label(0, ", in its first state", ""), [Cause::WrongLabel]);
    assert_eq!(label(0, "value 5", "value 6"), [Cause::WrongLabel]);
    assert_eq!(label(1, "state 2", "state 3"), [Cause::WrongLabel]);
    assert_eq!(label(1, "state 2", "in its first state"), [Cause::WrongLabel]);
    assert_eq!(label(1, ", value 6", ""), [Cause::WrongLabel]);
}

#[test]
fn a_label_has_to_say_which_number_it_gives() {
    // The state and the value are the same, and the ball is held by its owner.
    let same = r#"(place "Ball1" {0 4} value:5) (place "Ball1" 5 state:3 value:3)"#;
    let mut session = numbered(same, "(set State at:(last To) 2)");
    let wrong = found(&mut session, Viewer::All, |scene| say(scene, &[5], ", state 3", ""));
    assert_eq!(wrong, [Cause::WrongLabel]);
    let mut held = numbered(r#"(place "Ball1" {0 4})"#, "(set State at:(last To) (mover))");
    let wrong = found_after(&mut held, 1, Viewer::All, |scene| {
        say(scene, &[1], ", held by Player 1", "");
    });
    assert_eq!(wrong, [Cause::WrongLabel]);
}

#[test]
fn the_label_of_a_stack_has_to_give_the_numbers_of_lower_pieces() {
    let start = r#"(place Stack "Ball1" 0 state:4) (place Stack "Ball1" 0 state:3)"#;
    let said = |to: &'static str| {
        let mut session = numbered(start, "(set State at:(last To) 2)");
        found(&mut session, Viewer::All, |scene| say(scene, &[0], "ball, state 4", to))
    };
    assert_eq!(said("ball, state 4"), []);
    assert_eq!(said("ball, state 3"), [Cause::WrongLabel]);
}

#[test]
fn a_secret_state_may_not_be_said() {
    let hidden = r#"(place "Ball1" {0 4} state:1) (place "Ball2" 6 state:1)
        (place "Ball2" 7 state:2) (set Hidden State (sites {6 7}) to:P1)"#;
    let say = |more: &'static str| {
        let mut session = numbered(hidden, "(set State at:(last To) 2)");
        let damage = |scene: &mut Scene| scene.panels[0].spots[6].label.push_str(more);
        found(&mut session, Viewer::Player(1), damage)
    };
    assert_eq!(say(""), []);
    assert_eq!(say(", state 1"), [Cause::Leak]);
}

#[test]
fn a_mark_over_something_written_is_noticed() {
    let text =
        PLACING.to_owned() + r#"(metadata (graphics (show Symbol "3" (sites Centre) scale:.4)))"#;
    assert_eq!(found(&mut session(&text), Viewer::All, |_| {}), []);
    let dot = |scene: &mut Scene| {
        let at = scene.panels[0].spots[4].at;
        scene.panels[0].over.push(Shape::filled(Path::circle(at, 4.0), Role::Target));
    };
    assert_eq!(found(&mut session(&text), Viewer::All, dot), [Cause::Unreadable]);
    // Nobody misses what lies under a piece.
    let covered = found(&mut played(&text, 5), Viewer::All, dot);
    assert!(!covered.contains(&Cause::Unreadable), "{covered:?}");
}

#[test]
fn a_piece_that_covers_its_own_number_is_noticed() {
    let covered = found(&mut session(COUNTING), Viewer::All, |scene| {
        let is_number = |shape: &Shape| matches!(shape, Shape::Text { .. });
        let drawing =
            scene.drawings.iter_mut().find(|drawing| drawing.shapes.iter().any(is_number));
        let shapes = &mut drawing.expect("a number").shapes;
        shapes.push(Shape::filled(Path::circle(Pos { x: 0.0, y: 0.0 }, 0.5), Role::Label));
    });
    assert_eq!(covered, [Cause::Unreadable]);
}

#[test]
fn a_number_in_the_colour_of_its_piece_is_noticed() {
    let faint = found(&mut session(COUNTING), Viewer::All, |scene| {
        let is_number = |shape: &Shape| matches!(shape, Shape::Text { .. });
        let drawing =
            scene.drawings.iter_mut().find(|drawing| drawing.shapes.iter().any(is_number));
        for shape in &mut drawing.expect("a number").shapes {
            match shape {
                Shape::Path { fill, .. } => *fill = Some(Colour::hex(0x20_20_20).into()),
                Shape::Text { ink, rim, .. } => {
                    (*ink, *rim) = (Colour::hex(0x30_20_10).into(), None);
                }
            }
        }
    });
    assert_eq!(faint, [Cause::Unreadable]);
}

#[test]
fn a_mark_that_the_pieces_hide_is_noticed() {
    let ring = |size: f32| {
        move |scene: &mut Scene| {
            let piece = scene.panels[0].pieces[0].clone();
            let line = Path::circle(piece.at, piece.size * size);
            scene.panels[0].under.push(Shape::lined(line, Role::Selected, 0.5));
        }
    };
    assert_eq!(in_placing(ring(0.2)), [Cause::HiddenMark]);
    assert_eq!(in_placing(ring(0.6)), []);
}
