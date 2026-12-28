use super::*;
use crate::load::{Origin, load};
use crate::pack::File;
use crate::scene::look::HoleShape;
use crate::scene::shape::{Colour, Ink, Role, Shape};
use crate::scene::{Spot, Use};
use ludii_core::budget::CancelFlag;
use ludii_core::language::match_metadata;
use ludii_core::site::SiteType;
use ludii_core::text::{Library, Selection, Source};

fn session(text: &str, seats: Vec<Seat>) -> Session {
    session_in(&Library::new(), text, seats)
}

/// A session of a game that may need others from the library.
fn session_in(library: &Library, text: &str, seats: Vec<Seat>) -> Session {
    let source = Source { name: "test", text };
    let budget = Budget::unlimited();
    let file = File { name: "test".into(), text: text.into() };
    let origin = Origin::Own { file, definitions: vec![] };
    let loaded = load(origin, source, Selection::default(), library, Dice::new([1; 32]), &budget);
    Session::new(Arc::new(loaded.unwrap()), seats, Dice::new([2; 32]), &budget).unwrap()
}

const PLACING: &str = r#"(game "Placing" (players 2)
    (equipment {(board (square 3)) (piece "Disc" P1) (piece "Cross" P2)})
    (rules (play (move Add (to (sites Empty)))) (end (if (is Full) (result Mover Win)))))"#;

/// Fills a board by itself, and ends when nothing changes any more.
const RUNNING: &str = r#"(game "Running" (players 0)
    (equipment {(board (square 3)) (piece "Disc" Shared)})
    (rules (play (add (piece "Disc") (to (sites Empty)))) (end (if (is Full) (result Mover Draw)))))"#;

/// Touches the middle of a cell of the board.
fn touch(session: &mut Session, cell: usize) {
    let at = session.view().scene.panels[0].spots[cell].at;
    session.touch(0, at, &Budget::unlimited()).unwrap();
}

/// Nothing lies on the table before the first move of a card or domino game.
#[test]
fn a_picture_of_an_empty_table_shows_the_pieces_next_to_it() {
    let text = r#"(game "Test" (players 2)
        (equipment { (boardless Square 9) (hand Each size:3) (piece "Disc" Each) })
        (rules (start (place "Disc1" (handSite P1)))
            (play (move (from (handSite P1)) (to (sites Board))))
            (end (if (no Moves Next) (result Mover Draw)))))"#;
    let mut session = session(text, vec![]);
    let before = session.picture().unwrap();
    assert!(!before.shapes.is_empty() && before.width > before.height, "{before:?}");
    session.play(0, &Budget::unlimited()).unwrap();
    let after = session.picture().unwrap();
    assert!(!after.shapes.is_empty() && after.width != before.width);
}

#[test]
fn a_whole_game_can_be_played_by_touch() {
    let mut session = session(PLACING, vec![]);
    for cell in 0..9 {
        assert_eq!(session.view().status, format!("Player {} to move", cell % 2 + 1));
        touch(&mut session, cell);
    }
    let view = session.view();
    assert!(view.over);
    assert_eq!(view.status, "Player 1 wins");
    assert_eq!(view.scene.panels[0].pieces.len(), 9);
}

#[test]
fn touching_a_used_place_changes_nothing() {
    let mut session = session(PLACING, vec![]);
    touch(&mut session, 4);
    let spots = session.view().scene.panels[0].spots.clone();
    assert_eq!(spots[4].usable, Use::None);
    assert_eq!(spots[4].label, "Player 1 disc on B2");
    touch(&mut session, 4);
    assert_eq!(session.view().decisions, 1);
}

#[test]
fn undo_and_redo_go_back_and_forth() {
    let mut session = session(PLACING, vec![]);
    assert!(session.undo(&Budget::unlimited()).is_err());
    touch(&mut session, 0);
    touch(&mut session, 1);
    let two = session.save();
    session.undo(&Budget::unlimited()).unwrap();
    session.undo(&Budget::unlimited()).unwrap();
    assert_eq!(session.view().decisions, 0);
    session.redo(&Budget::unlimited()).unwrap();
    session.redo(&Budget::unlimited()).unwrap();
    assert_eq!(session.save(), two);
    session.undo(&Budget::unlimited()).unwrap();
    touch(&mut session, 5);
    assert!(session.redo(&Budget::unlimited()).is_err(), "a new decision forgets what was undone");
}

#[test]
fn undo_against_the_computer_returns_to_the_person() {
    let mut session = session(PLACING, vec![Seat::Human, Seat::Computer]);
    let budget = Budget::unlimited();
    touch(&mut session, 0);
    assert!(session.waits_for_computer());
    session.play(3, &budget).unwrap();
    session.undo(&Budget::unlimited()).unwrap();
    assert_eq!((session.view().decisions, session.mover()), (0, Some(1)));
    session.redo(&Budget::unlimited()).unwrap();
    assert_eq!((session.view().decisions, session.mover()), (2, Some(1)));
}

#[test]
fn a_move_belongs_to_the_player_whose_turn_it_is() {
    // The rules may give the moves to someone else, as Java does.
    let text = r#"(game "Sliding" (players 2)
        (equipment {(board (square 3)) (piece "Disc" P1) (piece "Cross" P2)})
        (rules (start {(place "Disc1" 0) (place "Cross2" 8)})
            (play (move (from (sites Occupied by:Mover)) (to (sites Empty)) P1))
            (end (if (is Full) (result Mover Win)))))"#;
    let mut session = session(text, vec![Seat::Human, Seat::Computer]);
    session.play(0, &Budget::unlimited()).unwrap();
    session.play(0, &Budget::unlimited()).unwrap();
    let players: Vec<i32> = session.history().iter().map(|turn| turn.player).collect();
    assert_eq!(players, [1, 2]);
    session.undo(&Budget::unlimited()).unwrap();
    assert_eq!((session.view().decisions, session.mover()), (0, Some(1)));
}

#[test]
fn whoever_plays_goes_along_when_sides_are_swapped() {
    let text = PLACING.replace("(rules (play", "(rules (meta (swap)) (play");
    let mut session = session(&text, vec![Seat::Human, Seat::Computer]);
    let budget = Budget::unlimited();
    let shown = |session: &mut Session| -> Vec<Seat> {
        session.view().players.iter().map(|player| player.seat).collect()
    };
    touch(&mut session, 0);
    assert!(session.waits_for_computer());
    let swap = session.trial().legal().iter().position(Move::is_swap).unwrap();
    session.play(swap, &budget).unwrap();
    // The person moves again, now for the second player.
    assert_eq!((session.mover(), session.waits_for_computer()), (Some(2), false));
    assert_eq!(shown(&mut session), [Seat::Computer, Seat::Human]);
    let view = session.view();
    assert_eq!((view.you, view.status.as_str()), (Some(2), "Your move"));
    touch(&mut session, 1);
    assert_eq!((session.mover(), session.waits_for_computer()), (Some(1), true));
    assert_eq!(session.view().status, "Player 1 to move");
    let save = session.save();
    let mut other = Session::restore(session.loaded().clone(), &save, &budget).unwrap();
    assert_eq!(shown(&mut other), [Seat::Computer, Seat::Human]);
    // Seats are given as they are shown.
    session.set_seats(&[Seat::Human, Seat::Human]);
    session.set_seats(&[Seat::Computer, Seat::Human]);
    assert_eq!(session.save(), save);
    // The decisions of the person are the first and the third.
    session.undo(&budget).unwrap();
    assert_eq!((session.view().decisions, session.mover()), (2, Some(2)));
    session.undo(&budget).unwrap();
    assert_eq!(
        (session.view().decisions, shown(&mut session)),
        (0, vec![Seat::Human, Seat::Computer])
    );
}

#[test]
fn a_save_restores_the_same_game() {
    let mut session = session(PLACING, vec![]);
    for cell in [4, 0, 8] {
        touch(&mut session, cell);
    }
    let save = session.save();
    let budget = Budget::unlimited();
    let mut restored = Session::<Dice>::restore(session.loaded().clone(), &save, &budget).unwrap();
    assert_eq!(restored.save(), save);
    assert_eq!(restored.view().scene.panels[0].pieces, session.view().scene.panels[0].pieces);
    let mut wrong = save.clone();
    wrong.decisions[1].notation.push('!');
    assert!(Session::<Dice>::restore(session.loaded().clone(), &wrong, &budget).is_err());
    wrong = save;
    wrong.decisions[2].choices = vec![99];
    assert!(Session::<Dice>::restore(session.loaded().clone(), &wrong, &budget).is_err());
}

/// The number of the save format is its own, apart from that of the protocol.
#[test]
fn a_save_of_another_format_is_refused() {
    let mut session = session(PLACING, vec![]);
    touch(&mut session, 4);
    let mut save = session.save();
    save.version += 1;
    let budget = Budget::unlimited();
    let refused = Session::<Dice>::restore(session.loaded().clone(), &save, &budget).unwrap_err();
    assert!(refused.message().contains("format 2"), "{refused}");
}

/// A save made on one device has to mean the same on one whose numbers have 32 bits.
#[test]
fn a_save_holds_no_number_beyond_32_bits() {
    let mut session = session(PLACING, vec![]);
    touch(&mut session, 4);
    let save = serde_json::to_value(session.save()).unwrap();
    for place in ["/ruleset", "/decisions/0/choices/0"] {
        let with = |number: u64| {
            let mut changed = save.clone();
            *changed.pointer_mut(place).unwrap() = number.into();
            serde_json::from_value::<Save>(changed).is_ok()
        };
        assert!(with(u32::MAX.into()) && !with(1 << 32), "{place}");
    }
}

/// Each player slides a piece along a row of their own, and hides something about it from the other.
fn sliding(secret: &str) -> Session {
    let text = format!(
        r#"(game "Sliding" (players 2)
        (equipment {{(board (rectangle 2 5)) (piece "Disc" P1 {step}) (piece "Cross" P2 {step})}})
        (rules
            (start {{(place "Disc1" 0) (place "Cross2" 5)
                (set Hidden {secret} at:0 to:P2) (set Hidden {secret} at:5 to:P1)}})
            (play (forEach Piece))
            (end (if (is Occupied 4) (result Mover Win)))))"#,
        step = format!(
            r#"(move Step E (to if:(is Empty (to)))
                (then (and (set Hidden {secret} at:(last From) False to:Next)
                    (set Hidden {secret} at:(last To) to:Next))))"#
        )
    );
    session(&text, vec![])
}

/// Moves the first piece one step.
fn slide(session: &mut Session) {
    let legal = session.now.trial.legal();
    let step = legal.iter().position(|step| (step.from, step.to) == (0, 1)).unwrap();
    session.play(step, &Budget::unlimited()).unwrap();
}

/// How many pieces are shown, how many places are marked as part of the last move, and how many
/// pieces come from elsewhere.
fn traces(session: &mut Session) -> (usize, usize, usize) {
    let panel = session.view().scene.panels.swap_remove(0);
    let mark = Some(Role::Recent.into());
    let recent = |shape: &&Shape| matches!(shape, Shape::Path { fill, .. } if *fill == mark);
    let moved = panel.pieces.iter().filter(|piece| piece.from.is_some()).count();
    (panel.pieces.len(), panel.under.iter().filter(recent).count(), moved)
}

#[test]
fn a_move_out_of_sight_leaves_no_trace() {
    let mut session = sliding("");
    // Nobody has the device yet, so that no piece is shown.
    assert_eq!((session.view().pass_to, traces(&mut session)), (Some(1), (0, 0, 0)));
    session.look();
    assert_eq!(traces(&mut session), (1, 0, 0));
    slide(&mut session);
    assert_eq!((session.view().pass_to, traces(&mut session)), (Some(2), (0, 0, 0)));
    session.look();
    assert_eq!((session.view().pass_to, traces(&mut session)), (None, (1, 0, 0)));
}

#[test]
fn a_move_of_an_unknown_piece_is_seen() {
    let mut session = sliding("What");
    session.look();
    slide(&mut session);
    assert_eq!((session.view().pass_to, traces(&mut session)), (Some(2), (2, 2, 1)));
    session.look();
    assert_eq!(traces(&mut session), (2, 2, 0));
}

#[test]
fn a_move_that_is_not_legal_changes_nothing() {
    let mut session = session(PLACING, vec![]);
    let before = session.save();
    assert!(session.play(9, &Budget::unlimited()).is_err());
    assert!(session.touch_spot(0, 99, &Budget::unlimited()).is_err());
    assert_eq!((session.save(), session.revision()), (before, 0));
}

#[test]
fn a_touch_on_a_game_without_a_board_reaches_the_spot_that_is_painted_there() {
    let text = r#"(game "Boardless" (players 2)
        (equipment {(boardless Square) (piece "Disc" Each)})
        (rules
            (start (place "Disc1" (centrePoint)))
            (play (move Add (to (sites Around (sites Occupied by:All)))))
            (end (if (is Line 5) (result Mover Win)))))"#;
    let mut session = session(text, vec![]);
    for turn in 0..12 {
        let spots = session.view().scene.panels[0].spots.clone();
        let open: Vec<_> = spots.iter().filter(|spot| spot.usable == Use::Open).collect();
        let spot = open[turn * 5 % open.len()];
        assert_eq!(
            session.locate(spot.place).map(|(_, at)| at.distance(spot.at) < 0.01),
            Some(true)
        );
        session.touch(0, spot.at, &Budget::unlimited()).unwrap();
        let state = &session.trial().play().state;
        assert_ne!(state.what(spot.place.kind, spot.place.site), 0, "turn {turn}: {}", spot.label);
    }
}

#[test]
fn a_game_without_players_says_that_it_runs_by_itself() {
    let mut session = session(RUNNING, vec![]);
    let view = session.view();
    assert_eq!(view.status, "The game runs by itself");
    session.play(view.choices[0].number, &Budget::unlimited()).unwrap();
    let view = session.view();
    assert_eq!((view.over, view.status.as_str()), (true, "The game has ended"));
}

#[test]
fn players_have_the_names_and_colours_that_the_author_gives() {
    let graphics = r#"(metadata (graphics {
        (player Name P1 "Cross") (player Name P1 "Ignored") (player Colour P2 (colour Red))
    }))"#;
    let view = session(&format!("{PLACING} {graphics}"), vec![]).view();
    assert_eq!(view.status, "Cross to move");
    assert_eq!(view.players[0].name, "Cross");
    assert_eq!(view.players[1].name, "Player 2");
    assert_eq!(serde_json::to_value(view.players[1].colour).unwrap(), "#ff0000");
}

/// The pieces that tell players apart, for players with these colours and pieces with these settings.
fn tokens(pieces: &str, graphics: &str) -> Vec<Option<Vec<Shape>>> {
    let text = format!(
        r#"(game "Pawns" (players 2) (equipment {{(board (square 3)) {pieces}}})
        (rules (play (move Add (to (sites Empty)))) (end (if (is Full) (result Mover Win)))))
        (metadata (graphics {{{graphics}}}))"#
    );
    let players = session(&text, vec![]).view().players;
    players.into_iter().map(|player| player.token.map(|token| token.to_vec())).collect()
}

#[test]
fn players_of_one_colour_are_told_apart_by_a_piece() {
    let white = "(player Colour P1 (colour White)) (player Colour P2 (colour White))";
    let turned = format!("{white} (piece Rotate P2 degrees:180)");
    let both = tokens(r#"(piece "Ball" Each) (piece "Pawn" Each)"#, &turned);
    let [Some(first), Some(second)] = &both[..] else { panic!("no pieces") };
    assert!(first != second);
    let half_way = |shape: &Shape| shape.placed(Pos::default(), 1.0, 180.0).bounds().unwrap();
    let near = |a: Pos, b: Pos| a.distance(b) < 0.01;
    let is_turned = |(a, b): (&Shape, &Shape)| {
        let ((low, high), (l, h)) = (half_way(a), b.bounds().unwrap());
        near(low, l) && near(high, h)
    };
    // The same kind of piece, turned the other way.
    assert!(first.len() == second.len() && first.iter().zip(second).all(is_turned));
    // Pieces that look alike have the number of their owner.
    let balls = tokens(r#"(piece "Ball" Each)"#, white);
    assert!(balls.iter().all(Option::is_some) && balls[0] != balls[1]);
    let named = tokens(r#"(piece "Pawn" P1) (piece "Rook" P2)"#, white);
    assert!(named.iter().all(Option::is_some) && named[0] != named[1]);
}

#[test]
fn players_with_colours_of_their_own_need_no_piece() {
    assert!(tokens(r#"(piece "Pawn" Each)"#, "").iter().all(Option::is_none));
}

/// A game after 200 turns, which are far more than the history keeps the positions of.
fn long_game() -> Session {
    let mut session = session(&PLACING.replace("square 3", "square 15"), vec![]);
    for _ in 0..200 {
        session.play(0, &Budget::unlimited()).unwrap();
    }
    session
}

#[test]
fn a_long_game_goes_back_to_positions_that_were_not_kept() {
    let budget = Budget::unlimited();
    let pieces = |session: &mut Session| session.view().scene.panels[0].pieces.len();
    let mut session = long_game();
    let (save, turns) = (session.save(), session.history());
    assert_eq!((save.decisions.len(), turns.len()), (200, 200));
    for decisions in [0, 1, 70, 135, 199] {
        let scene = session.recall(decisions, &budget).unwrap().unwrap();
        assert_eq!(scene.panels[0].pieces.len(), decisions);
    }
    for left in (50..200).rev() {
        session.undo(&budget).unwrap();
        assert_eq!((session.view().decisions, pieces(&mut session)), (left, left));
        assert_eq!(traces(&mut session).1, 1, "the last of {left} moves is marked");
    }
    for _ in 0..150 {
        session.redo(&budget).unwrap();
    }
    assert_eq!((session.save(), session.history()), (save, turns));
}

#[test]
fn positions_that_were_played_again_are_kept_for_the_next_steps_back() {
    let mut session = long_game();
    let (plenty, none) = (Budget::unlimited(), Budget::new(0, CancelFlag::new()));
    let undo_to = |session: &mut Session, left: usize, budget: &Budget| {
        while session.view().decisions > left {
            session.undo(budget)?;
        }
        Ok::<_, Error>(())
    };
    // The latest positions are there. Going back to the first of them needs the one before it as
    // well, to mark the last move, and that has to be played again.
    undo_to(&mut session, 137, &none).unwrap();
    assert!(undo_to(&mut session, 136, &none).is_err());
    assert_eq!(session.view().decisions, 137);
    undo_to(&mut session, 136, &plenty).unwrap();
    undo_to(&mut session, 129, &none).unwrap();
    assert!(undo_to(&mut session, 128, &none).is_err());
    // A position that could not be worked out is an error, not a missing one.
    assert!(session.recall(100, &none).is_err());
    assert!(session.recall(500, &none).unwrap().is_none());
}

#[test]
fn a_match_goes_on_after_a_round_in_which_all_moved_together() {
    let mut library = Library::new();
    library.add_game(
        "Round",
        r#"(game "Round" (players 2) (mode Simultaneous)
        (equipment {(board (square 2)) (piece "Disc" Each)})
        (rules (play (or (move Select (from (sites {0 1})) P1) (move Select (from (sites {2 3})) P2)))
            (end (if (= 1 1) (result P2 Win)))))"#,
    );
    let text = r#"(match "Rounds" (players 2) (games {(subgame "Round" next:0)})
        (end (if (= (count Trials) 2) (result P2 Win))))"#;
    let mut session = session_in(&library, text, vec![Seat::Computer, Seat::Human]);
    let budget = Budget::unlimited();
    for round in 0..2 {
        assert_eq!((session.mover(), session.waits_for_computer()), (Some(1), true));
        session.play(0, &budget).unwrap();
        assert_eq!((session.mover(), session.waits_for_computer()), (Some(2), false));
        session.play(2, &budget).unwrap();
        let view = session.view();
        assert_eq!((view.decisions, view.over), (2 * round + 1, false));
        assert!(!view.status.starts_with(' '), "{}", view.status);
        session.play(0, &budget).unwrap();
    }
    assert!(session.view().over);
}

#[test]
fn a_game_the_computer_cannot_play_is_for_people_only() {
    let text = r#"(game "Secrets" (players 2) (mode Simultaneous)
        (equipment {(board (square 2)) (piece "Disc" P1)})
        (rules (start {(place "Disc1" 0) (set Hidden What (sites {0}) to:P2)})
            (play (move Add (to (sites Empty)))) (end (if (is Full) (result Mover Win)))))"#;
    let mut session = session(text, vec![Seat::Computer, Seat::Computer]);
    let view = session.view();
    assert!(!view.computer && view.computer_refusal.is_some());
    assert_eq!(view.players[0].seat, Seat::Human);
    session.set_seats(&[Seat::Computer]);
    assert_eq!(session.seats(), [Seat::Human, Seat::Human]);
}

const STROKES: &str = r#"(game "Strokes" (players 2)
    (equipment {(board (square 3) use:Edge) (piece "Marker" Each)})
    (rules (play (move Add (to (sites Empty))))
        (end (if (is Full) (result Mover Win)))))
    (metadata (graphics {(board Style PenAndPaper)}))"#;

#[test]
fn a_pen_and_paper_piece_on_an_edge_is_a_stroke_along_it() {
    let mut session = session(STROKES, vec![]);
    for spot in [0, 1] {
        session.touch_spot(0, spot, &Budget::unlimited()).unwrap();
    }
    let pieces = &session.view().scene.panels[0].pieces;
    assert_eq!(pieces.len(), 2);
    assert!(pieces.iter().all(|piece| piece.drawing.starts_with("stroke ")));
    assert_ne!(pieces[0].drawing, pieces[1].drawing, "each player has a colour");
}

const CLAIMS: &str = r#"(game "Claims" (players 2)
    (equipment {(board (square 3)) (piece "Marker" Each)})
    (rules (play (move Add (to (sites Empty))))
        (end (if (is Full) (result Mover Win)))))
    (metadata (graphics {(board Style Board replaceComponentsWithFilledCells:True)}))"#;

#[test]
fn a_claimed_cell_is_filled_with_the_colour_of_its_owner() {
    let mut session = session(CLAIMS, vec![]);
    for cell in [0, 1, 8] {
        touch(&mut session, cell);
    }
    let scene = session.view().scene;
    let drawings: Vec<_> = scene.panels[0].pieces.iter().map(|p| p.drawing.as_str()).collect();
    assert_eq!(drawings, ["cell 1 0", "cell 2 0", "cell 1 0"], "cells of one shape share pictures");
    let cell = scene.drawings.iter().find(|drawing| drawing.name == "cell 1 0").unwrap();
    let (low, high) = cell.shapes[0].bounds().unwrap();
    assert!(low.x < -0.4 && high.x > 0.4, "{low:?} {high:?}");
}

const SUMS: &str = r#"(game "Sums" (players 2)
    (equipment {(board (square 3)) (piece "Disc" Each)
        (hints {(hint {4 5} 12) (hint {1 4} 7)})})
    (rules (play (move Add (to (sites Empty))))
        (end (if (is Full) (result Mover Win)))))
    (metadata (graphics {(board Style Kakuro)}))"#;

#[test]
fn a_kakuro_sum_is_before_its_run() {
    let scene = session(SUMS, vec![]).view().scene;
    let spots = &scene.panels[0].spots;
    let backdrop = scene.panels[0].backdrop.clone().unwrap();
    let place = |sum: &str| {
        let at = backdrop.iter().find_map(|shape| match shape {
            Shape::Text { text, at, .. } if text == sum => Some(*at),
            _ => None,
        });
        let near = spots.iter().min_by(|a, b| {
            let away = |spot: &Spot| spot.at.distance(at.unwrap());
            away(a).total_cmp(&away(b))
        });
        near.map(|spot| spot.place.site)
    };
    assert_eq!(place("12"), Some(3), "left of the run");
    assert_eq!(place("7"), Some(7), "above the run, which is listed from the bottom");
}

#[test]
fn odd_settings_of_the_board_do_no_harm() {
    let styles = [
        "Board",
        "Chess",
        "Tafl",
        "Go",
        "Shogi",
        "Xiangqi",
        "Janggi",
        "Graph",
        "PenAndPaper",
        "ConnectiveGoal",
        "Surakarta",
        "Puzzle",
        "Sudoku",
        "Kakuro",
        "Futoshiki",
        "Hashi",
        "UltimateTicTacToe",
    ];
    let boards = ["(square 1)", "(square 3) use:Vertex", "(hex 2) use:Edge", "(concentric {3 4})"];
    for style in styles {
        for board in boards {
            let text = format!(
                r#"(game "Odd" (players 2)
                (equipment {{(board {board}) (piece "Disc" Each) (regions P1 (sites Top))
                    (hints {{(hint {{0 99 -3}} 5) (hint {{1 0}} 2) (hint 77 1) (hint 0 4)}})}})
                (rules (play (move Add (to (sites Empty)))) (end (if (is Full) (result Mover Win)))))
                (metadata (graphics {{
                    (board Style {style} replaceComponentsWithFilledCells:True)
                    (board StyleThickness InnerEdges 1000) (board StyleThickness InnerVertices 99)
                    (board StyleThickness OuterEdges -2) (board Curvature 1000)
                    (board Colour InnerEdges (colour Hidden)) (board Colour Phase0 (colour 9 9 9 9))
                    (board Background image:"nothing" fillColour:(colour Red) scale:100)
                    (board Foreground image:"hex" edgeColour:(colour Red) scale:0 rotation:360)
                    (show Edges All OffDiagonal ThickDashed connection:True (colour Blue))
                    (show StraightEdges False) (board Placement scale:0.0)
                }}))"#
            );
            let mut session = session(&text, vec![]);
            session.touch_spot(0, 0, &Budget::unlimited()).unwrap();
            let scene = serde_json::to_string(&session.view().scene).unwrap();
            assert!(!scene.contains("NaN") && !scene.contains("inf"), "{style} {board}");
            assert!(!scene.contains(":null"), "{style} {board}");
        }
    }
}

/// A game with two rows of twelve points, one tall heap and a die.
const TABLES: &str = r#"(game "Tables" (players 2)
    (equipment {(board (rectangle 2 13) use:Vertex) (piece "Disc" Each)})
    (rules (start {(place "Disc1" 0 count:15)}) (play (move Add (to (sites Empty))))
        (end (if (is Full) (result Mover Win)))))
(metadata (graphics {(board Style Backgammon)}))"#;

#[test]
fn a_tall_heap_stays_inside_the_board() {
    let view = session(TABLES, vec![]).view();
    let board = &view.scene.panels[0];
    assert!(!board.pieces.is_empty());
    for piece in &board.pieces {
        let half = piece.size * 0.48;
        assert!(piece.at.x >= half && piece.at.x <= board.width - half);
        assert!(piece.at.y >= half && piece.at.y <= board.height - half);
    }
    assert!(board.pieces.iter().any(|piece| piece.drawing == "number 15"));
}

const SHOWN: &str = r#"(game "Shown" (players 2)
    (equipment {(board (square 3)) (piece "Disc" Each)})
    (rules (play (move Add (to (sites Empty)))) (end (if (is Full) (result Mover Win)))))
(metadata (graphics {(show AsHoles {4} Square) (show LocalStateHoles) (show PlayerHoles False)}))"#;

#[test]
fn settings_of_holes_are_read() {
    let session = session(SHOWN, vec![]);
    let look = &session.loaded.looks[0];
    assert_eq!(look.holes.shape(4), Some(HoleShape::Square));
    assert_eq!(look.holes.shape(3), None);
    assert!(look.holes.states && !look.holes.players);
}

#[test]
fn checkers_on_a_pile_overlap() {
    let asks = "(stackType state:1 Backgammon)}))";
    let text = TABLES.replace("}))", asks);
    assert_ne!(text, TABLES);
    let reach = |text: &str| {
        let view = session(text, vec![]).view();
        let pieces = &view.scene.panels[0].pieces;
        let number = pieces.iter().find(|piece| piece.drawing == "number 15").unwrap();
        let least = pieces.iter().filter(|piece| piece.at.x == number.at.x);
        least.map(|piece| (piece.at.y - number.at.y).abs()).fold(0.0, f32::max)
    };
    assert!(reach(&text) < reach(TABLES) * 0.8);
}

#[test]
fn the_number_of_pieces_in_a_hand_is_always_written() {
    let text = r#"(game "Hands" (players 2)
        (equipment {(board (square 3)) (piece "Disc" Each) (hand Each)})
        (rules
            (start {(place Stack "Disc1" (handSite P1) count:3) (place Stack "Disc2" (handSite P2) count:2)})
            (play (move Pass)) (end (if (all Passed) (result Mover Draw)))))"#;
    let scene = session(text, vec![]).view().scene;
    let badge = |panel: usize| scene.panels[panel].pieces.last().unwrap().drawing.clone();
    assert_eq!((badge(1), badge(2)), ("number 3".to_owned(), "number 2".to_owned()));
}

#[test]
fn a_touch_on_a_pyramid_means_the_ball_that_is_seen() {
    let text = r#"(game "Pyramid" (players 2)
        (equipment {(board (square 2 pyramidal:True) use:Vertex) (piece "Ball" P1)})
        (rules
            (start (place "Ball1" (sites Board)))
            (play (move Remove (sites Occupied by:P1)))
            (end (if (no Pieces P1) (result Mover Win)))))"#;
    let mut session = session(text, vec![]);
    // The high ball lies in the middle of four others, and sites are numbered row by row.
    let place = |site| Place { kind: SiteType::Vertex, site, level: 0 };
    let (_, low) = session.locate(place(0)).unwrap();
    let (_, high) = session.locate(place(2)).unwrap();
    let is_left =
        |session: &Session, site| session.trial().play().state.what(SiteType::Vertex, site) != 0;
    // On the rim of the high ball, closer to the middle of the low one.
    session.touch(0, high.towards(low, 0.55), &Budget::unlimited()).unwrap();
    assert!(is_left(&session, 0) && !is_left(&session, 2));
    session.touch(0, high.towards(low, 0.55), &Budget::unlimited()).unwrap();
    assert!(!is_left(&session, 0));
}

#[test]
fn a_full_rack_column_tells_how_many_pieces_it_holds() {
    let text = r#"(game "Rack" (players 2)
        (equipment {(board (rectangle 1 7) use:Vertex) (piece "Disc" P1)})
        (rules
            (start (place Stack "Disc1" 0 count:8))
            (play (move Pass)) (end (if (all Passed) (result Mover Draw)))))
        (metadata (graphics {(board Style Connect4)}))"#;
    let scene = session(text, vec![]).view().scene;
    let pieces = &scene.panels[0].pieces;
    assert_eq!(pieces.len(), 7);
    assert!(pieces[..6].windows(2).all(|pair| pair[0].at.y > pair[1].at.y));
    assert_eq!(pieces[6].at, pieces[5].at);
}

#[test]
fn a_hidden_heap_of_seeds_is_not_drawn() {
    let text = r#"(game "Heap" (players 2)
        (equipment {(board (rectangle 1 7) use:Vertex) (piece "Seed" Shared)})
        (rules
            (start {(place "Seed" 0 count:3) (set Hidden Vertex at:0 to:P1)})
            (play (move Pass)) (end (if (all Passed) (result Mover Draw)))))
        (metadata (graphics {(board Style Mancala)}))"#;
    let mut session = session(text, vec![]);
    // The device has to be passed to player 1 first, and meanwhile nobody sees it either.
    assert!(session.view().pass_to.is_some());
    assert!(session.view().scene.panels[0].pieces.is_empty());
    session.look();
    assert!(session.view().scene.panels[0].pieces.is_empty());
}

#[test]
fn every_style_draws_boards_that_it_was_not_made_for() {
    let styles = [
        "Mancala",
        "Backgammon",
        "Table",
        "Spiral",
        "SnakesAndLadders",
        "HoundsAndJackals",
        "Lasca",
        "Connect4",
        "Shibumi",
    ];
    let boards = [
        "(board (square 1) use:Vertex)",
        "(board (square 1))",
        "(board (rectangle 1 2) use:Vertex)",
        "(board (rectangle 2 7) use:Vertex)",
        "(board (hex 2))",
        "(board (concentric {1 5}) use:Vertex)",
        "(board (spiral turns:1 sites:3) use:Vertex)",
        "(board (square 3 pyramidal:True) use:Vertex)",
        "(mancalaBoard 2 1)",
        "(mancalaBoard 2 3 store:None)",
    ];
    for (style, board) in styles.iter().flat_map(|style| boards.map(|board| (style, board))) {
        let text = format!(
            r#"(game "Odd" (players 2) (equipment {{{board} (piece "Disc" Each) (hand Each)}})
            (rules (start (place "Disc1" 0 count:20)) (play (move Pass))
                (end (if (all Passed) (result Mover Draw)))))
            (metadata (graphics {{(board Style {style}) (show AsHoles {{0 99}} Oval)
                (stackType Backgammon limit:0) (piece Scale "Disc" 0.0)}}))"#
        );
        let scene = session(&text, vec![]).view().scene;
        let panel = &scene.panels[0];
        assert!(!panel.pieces.is_empty(), "{style} {board}");
        for piece in &panel.pieces {
            let inside = (0.0..=panel.width).contains(&piece.at.x)
                && (0.0..=panel.height).contains(&piece.at.y);
            assert!(inside && piece.size.is_finite(), "{style} {board}: {piece:?}");
        }
    }
}

/// Two kings that can take each other, and one thing for each of a few settings to draw.
const KINGS: &str = r##"(game "Kings" (players 2)
    (equipment {
        (board (square 3))
        (piece "King" Each (move Step (to if:(is Enemy (who at:(to))) (apply (remove (to))))))
    })
    (rules
        (start {(place "King1" 0) (place "King2" 4)})
        (play (forEach Piece))
        (end (if (is Full) (result Mover Win)))))
    (metadata (graphics {
        (show Check "King")
        (region Colour Cell (sites {2}) (colour "#102030"))
    }))"##;

#[test]
fn a_king_in_check_and_a_coloured_region_are_drawn() {
    let drawn = |text: &str| {
        let scene = session(text, vec![]).view().scene;
        serde_json::to_string(&scene).unwrap()
    };
    let checked = drawn(KINGS);
    assert!(checked.contains("#102030"));
    assert!(checked.contains(r#""ink":"danger""#));
    let apart = KINGS.replace(r#"(place "King2" 4)"#, r#"(place "King2" 8)"#);
    assert!(!drawn(&apart).contains(r#""ink":"danger""#));
}

const HANDS: &str = r#"(game "Hands" (players 2)
    (equipment {(board (square 3)) (piece "DoubleKing" Each) (hand Each size:2)})
    (rules
        (start {(place "DoubleKing1" (handSite P1)) (place "DoubleKing2" 4 count:3)})
        (play (move Add (to (sites Empty))))
        (end (if (is Full) (result Mover Win)))))"#;

#[test]
fn a_screen_reader_hears_a_short_phrase_for_every_place() {
    let scene = session(HANDS, vec![]).view().scene;
    let labels = |panel: usize| {
        scene.panels[panel].spots.iter().map(|spot| spot.label.as_str()).collect::<Vec<_>>()
    };
    assert_eq!(labels(0)[0], "A1, empty");
    assert!(labels(0)[4].starts_with("Player 2 double king on B2"), "{}", labels(0)[4]);
    assert_eq!(
        labels(1),
        [
            "Player 1 double king in the hand of Player 1, place 1",
            "Place 2 in the hand of Player 1, empty"
        ]
    );
}

#[test]
fn a_screen_reader_hears_what_a_die_shows() {
    let text = r#"(game "Throwing" (players 2)
        (equipment {(board (square 3)) (piece "Disc" Each) (dice d:6 num:2)})
        (rules (play (do (roll) next:(move Add (to (sites Empty)))))
            (end (if (is Full) (result Mover Win)))))"#;
    let scene = session(text, vec![]).view().scene;
    let labels: Vec<&str> = scene.panels[1].spots.iter().map(|spot| spot.label.as_str()).collect();
    let is_said = |(label, place): (&&str, usize)| {
        let number =
            label.strip_prefix("Die showing ").and_then(|rest| rest.split_once(" in place "));
        number.is_some_and(|(shown, at)| {
            (1..=6).contains(&shown.parse().unwrap_or(0)) && at == place.to_string()
        })
    };
    assert!(labels.len() == 2 && labels.iter().zip(1..).all(is_said), "{labels:?}");
}

#[test]
fn coordinates_are_drawn_only_when_asked_for() {
    let mut session = session(KINGS, vec![]);
    let written = |session: &mut Session| {
        serde_json::to_string(&session.view().scene).unwrap().contains(r#""text":"A""#)
    };
    assert!(!written(&mut session));
    session.prefer(Preferences { coordinates: true, ..Preferences::default() });
    assert!(written(&mut session));
}

/// The words around the board of a game when coordinates are asked for.
fn coordinates(board: &str, graphics: &str) -> Vec<String> {
    let text = format!(
        r#"(game "Board" (players 2) (equipment {{{board} (piece "Seed" Shared)}})
            (rules (play (move Add (to (sites Empty)))) (end (if (is Full) (result Mover Win)))))
        (metadata (graphics {{{graphics}}}))"#
    );
    let mut session = session(&text, vec![]);
    session.prefer(Preferences { coordinates: true, ..Preferences::default() });
    let texts = |shape: &Shape| match shape {
        Shape::Text { text, .. } => Some(text.clone()),
        Shape::Path { .. } => None,
    };
    session.painter().backdrop(0).iter().filter_map(texts).collect()
}

#[test]
fn coordinates_are_beside_the_rows_of_a_mancala_board_and_not_on_its_seeds() {
    assert_eq!(coordinates("(mancalaBoard 2 3)", ""), ["B", "C", "D", "1", "3"]);
    assert_eq!(coordinates("(mancalaBoard 2 3 store:None)", ""), ["A", "B", "C", "1", "2"]);
}

#[test]
fn a_board_that_is_not_shown_has_no_coordinates() {
    let none: [&str; 0] = [];
    assert_eq!(coordinates("(boardless Hexagonal)", ""), none);
    assert_eq!(coordinates("(board (square 2))", "(no Board)"), none);
    assert_eq!(coordinates("(board (square 2))", ""), ["A", "B", "1", "2"]);
}

#[test]
fn the_picture_of_a_board_has_its_settings_and_no_marks_of_play() {
    let picture = session(KINGS, vec![]).view().scene.picture().expect("has a board");
    let drawn = serde_json::to_string(&picture).unwrap();
    assert!(drawn.contains("#102030"));
    assert!(!drawn.contains(r#""danger""#) && !drawn.contains(r#""target""#));
}

#[test]
fn the_picture_of_a_saved_game_shows_where_it_stands() {
    let mut session = session(PLACING, vec![]);
    let before = session.picture().unwrap();
    assert!(Some(&before) == session.view().scene.picture().as_ref());
    touch(&mut session, 4);
    let after = session.picture().unwrap();
    assert!(after.shapes.len() > before.shapes.len());
    assert!(!serde_json::to_string(&after).unwrap().contains(r#""recent""#));
    // The new shapes are the piece, which a board on a table raises.
    assert_eq!(before.raised, None);
    assert_eq!((after.width, after.height), (before.width, before.height));
    let raised = after.raised.expect("has a piece");
    assert_eq!(raised.count, after.shapes.len() - before.shapes.len());
    assert_eq!(after.shapes[..raised.first], before.shapes[..raised.first]);
    assert!(raised.height >= 1.0);
}

/// Player 1 hides a piece from player 2, whose picture shows free sites and what is known of them.
const SECRETS: &str = r##"(game "Secrets" (players 2)
    (equipment {(board (square 3)) (piece "Disc" Each)})
    (rules
        (start (set Hidden (sites Top) to:P2))
        (play (move Add (to (sites Board))))
        (end (if (is Full) (result Mover Win)))))
    (metadata (graphics {
        (region Colour (sites Occupied by:P1) (colour "#102030"))
        (show Symbol "waves" (difference (sites Empty) (sites Hidden to:All)))
    }))"##;

/// The scene after player 1 has put a piece on a site, as JSON.
fn hidden_at(site: usize, look: impl FnOnce(&mut Session)) -> String {
    let mut session = session(SECRETS, vec![]);
    session.look();
    touch(&mut session, site);
    look(&mut session);
    let mut scene = session.view().scene;
    // What the player can touch is no secret, since every site is legal here.
    scene.complete = true;
    serde_json::to_string(&scene).unwrap()
}

#[test]
fn a_picture_tells_nothing_about_a_hidden_piece() {
    // Sites 6 to 8 are hidden from player 2, and from everyone while the device is passed on.
    for look in [|_: &mut Session| {}, |session: &mut Session| session.look()] {
        let (one, other) = (hidden_at(6, look), hidden_at(8, look));
        assert_eq!(one, other);
        assert!(!one.contains("#102030"));
        assert!(!one.contains(r#""recent""#) && !one.contains(r#""selected""#), "{one}");
    }
    let seen = hidden_at(4, |session| session.look());
    assert!(seen.contains("#102030"), "a piece that can be seen has its colour");
    assert!(seen.contains(r#""selected""#), "and the move that brought it has a frame");
}

#[test]
fn the_picture_of_a_saved_game_keeps_the_secrets_of_people() {
    let shown = |seats: Vec<Seat>, site: usize| {
        let mut session = session(SECRETS, seats);
        for touched in [None, Some(site)] {
            touched.into_iter().for_each(|site| touch(&mut session, site));
            if session.view().pass_to.is_some() {
                session.look();
            }
        }
        session.picture().unwrap()
    };
    // Whoever has the device sees their own secrets, but the list of games is there for everybody.
    assert!(shown(vec![], 6) == shown(vec![], 8));
    assert!(shown(vec![], 6) != shown(vec![], 4));
    let alone = || vec![Seat::Human, Seat::Computer];
    assert!(shown(alone(), 6) != shown(alone(), 8));
}

#[test]
fn a_note_is_only_read_by_the_player_it_is_for() {
    let text = SECRETS.replace(
        "(to (sites Board))",
        r#"(to (sites Board))
            (then (and {(note "a disc" to:Next) (note "well done" to:Mover) (note "next")}))"#,
    );
    let mut session = session(&text, vec![]);
    session.look();
    touch(&mut session, 7);
    // Player 1 still holds the device.
    let view = session.view();
    assert_eq!((view.pass_to, view.notes), (Some(2), vec!["next".to_owned()]));
    session.look();
    assert_eq!(session.view().notes, ["a disc", "next"]);
}

#[test]
fn a_player_keeps_seeing_their_own_secrets() {
    let mut session = session(SECRETS, vec![Seat::Human, Seat::Computer]);
    touch(&mut session, 7);
    session.play(0, &Budget::unlimited()).unwrap();
    let view = session.view();
    assert_eq!(view.scene.panels[0].pieces.len(), 2);
    assert!(serde_json::to_string(&view.scene).unwrap().contains("#102030"));
}

/// The names of colours and roles in the order that a board is painted.
fn painted(shapes: &[Shape]) -> Vec<String> {
    let ink = |shape: &Shape| match shape {
        Shape::Path { fill, stroke, .. } => fill.or(stroke.map(|stroke| stroke.ink)),
        Shape::Text { ink, .. } => Some(*ink),
    };
    let named = |ink: Ink| serde_json::to_value(ink).unwrap().as_str().unwrap().to_owned();
    shapes.iter().filter_map(ink).map(named).collect()
}

#[test]
fn settings_that_change_are_painted_under_those_that_do_not() {
    let settings = r##"(metadata (graphics {
        (region Colour (sites Occupied by:P1) (colour "#102030"))
        (show Symbol "square" (sites Centre) edgeColour:(colour "#405060"))
        (show Line {{0 15}} (colour "#708090"))
    }))"##;
    let mut session = session(&format!("{PLACING} {settings}"), vec![]);
    touch(&mut session, 4);
    let scene = session.view().scene;
    let board = &scene.panels[0];
    let still = painted(board.backdrop.as_ref().unwrap());
    assert!(!still.contains(&"#405060".to_owned()), "it would be hidden under the colour");
    assert_eq!(painted(&board.under)[..3], ["#102030", "#708090", "#405060"]);
}

#[test]
fn a_region_colours_sites_of_its_own_kind_or_the_edges_around_cells() {
    let shapes = |settings: &str| {
        let text = format!("{PLACING} (metadata (graphics {{ {settings} }}))");
        let mut session = session(&text, vec![]);
        let backdrop = session.view().scene.panels[0].backdrop.clone().unwrap();
        painted(&backdrop).iter().filter(|colour| *colour == "#102030").count()
    };
    let colour = r##"(colour "#102030")"##;
    assert_eq!(shapes(&format!("(region Colour (sites Bottom) {colour})")), 3);
    let edges = format!("(region Colour Edge (sites Bottom) regionSiteType:Cell {colour})");
    assert_eq!(shapes(&edges), 1, "one outline");
    let points = format!("(region Colour Vertex (sites Bottom) regionSiteType:Cell {colour})");
    assert_eq!(shapes(&points), 0);
}

#[test]
fn a_piece_that_is_taken_at_the_end_of_the_turn_is_marked() {
    for when in ["", "at:EndOfTurn"] {
        let text = format!(
            r#"(game "Hopping" (players 2)
            (equipment {{(board (square 3)) (piece "Disc" Each
                (move Hop (between if:(is Enemy (who at:(between))) (apply (remove (between) {when})))
                    (to if:(is Empty (to)))))}})
            (rules (start {{(place "Disc1" 0) (place "Disc2" 1)}})
                (play (forEach Piece)) (end (if (no Pieces Next) (result Mover Win)))))"#
        );
        let mut session = session(&text, vec![]);
        let taken = |session: &mut Session| {
            let over = session.view().scene.panels[0].over.clone();
            painted(&over).iter().filter(|ink| *ink == "taken").count()
        };
        assert_eq!(taken(&mut session), 0, "nothing is picked yet");
        touch(&mut session, 0);
        assert_eq!(taken(&mut session), 1, "{when}");
    }
}

#[test]
fn nothing_is_left_of_the_marks_that_help_without_their_colours() {
    let board = r#"(board (square 3))"#;
    let boards = [board, r#"(board (hex 3))"#, r#"(board (square 3) use:Vertex)"#];
    for own in boards {
        let text = KINGS.replace(board, own).replace(r#"(show Check "King")"#, "");
        let moves = "(play (or (forEach Piece) (move Add (to (sites Empty)))))";
        let mut session = session(&text.replace("(play (forEach Piece))", moves), vec![]);
        let others = |session: &mut Session| -> Vec<Ink> {
            let panel = session.view().scene.panels.remove(0);
            let inks = panel.under.iter().chain(&panel.over).flat_map(|shape| match shape {
                Shape::Path { fill, stroke, .. } => [*fill, stroke.map(|stroke| stroke.ink)],
                Shape::Text { ink, rim, .. } => [Some(*ink), *rim],
            });
            let help = [Role::Target, Role::Taken, Role::Edge].map(Ink::Role);
            inks.flatten().filter(|ink| !help.contains(ink)).collect()
        };
        assert_eq!(others(&mut session), [], "{own}");
        touch(&mut session, 0);
        let picked = [Ink::Role(Role::Selected), Colour::hex(0x1B1C1F).faded(215).into()];
        let left = others(&mut session);
        assert!(left.iter().all(|ink| picked.contains(ink)), "{own}: {left:?}");
    }
}

#[test]
fn a_file_with_very_many_settings_can_still_be_painted() {
    let settings = r#"(show Symbol "disc" (sites Board))"#.repeat(60);
    let text = PLACING.replace("(square 3)", "(square 30)");
    let mut session = session(&format!("{text} (metadata (graphics {{ {settings} }}))"), vec![]);
    let backdrop = session.view().scene.panels[0].backdrop.clone().unwrap();
    assert!((20_000..22_000).contains(&backdrop.len()), "{}", backdrop.len());
}

#[test]
fn settings_with_senseless_values_leave_a_picture_that_can_be_painted() {
    let settings = [
        r#"(show Symbol "square" -5)"#,
        r#"(show Symbol "square" {-1 9 99999})"#,
        r#"(show Symbol "square" 0 scale:100000000000000000000.0)"#,
        r#"(show Symbol "square" 0 scale:-3.0 rotation:-99999)"#,
        r#"(show Symbol "square" 0 scaleX:0.0 scaleY:0.0 offsetX:9999999999.0)"#,
        r#"(show Symbol "" 0)"#,
        r#"(show Symbol text:"" 0)"#,
        r#"(show Symbol "no such picture" 0)"#,
        r#"(show Symbol "square" "No such region")"#,
        "(show Line {{0 99999}})",
        "(show Line {{-1 3}})",
        "(show Line {{0}})",
        "(show Line {{0 1 2}})",
        "(show Line {{2 2}} curve:{1.0 0.0 1.0 0.0})",
        "(show Line {{0 5}} curve:{1.0 2.0})",
        "(show Line {{0 5}} scale:-4.0 curve:{99999999.0 0.0 0.0 0.0} Bezier)",
        "(show AsHoles {-1 9 99999} Oval)",
        "(region Colour {-4 9 99999} (colour Red))",
        "(region Colour Edge {0 99999} (colour Red) scale:-1.0)",
        "(region Colour (sites Row 99) (colour Red))",
        r#"(show Check "Nobody")"#,
        "(show Check P9)",
        "(show Score Always P9 (div 1 0))",
    ];
    for setting in settings {
        let settings = format!("(metadata (graphics {{ {setting} }}))");
        let read = match_metadata(&settings, &Budget::unlimited());
        assert!(matches!(read, Ok(Some(_))), "{setting}: {read:?}");
        let mut session = session(&format!("{PLACING} {settings}"), vec![]);
        session.prefer(Preferences { coordinates: true, ..Preferences::default() });
        touch(&mut session, 4);
        let scene = session.view().scene;
        let board = &scene.panels[0];
        let shapes = board.backdrop.iter().flat_map(|backdrop| backdrop.iter());
        for shape in shapes.chain(&board.under).chain(&board.over) {
            let Some((low, high)) = shape.bounds() else { continue };
            let parts = [low.x, low.y, high.x, high.y];
            assert!(parts.iter().all(|part| part.is_finite()), "{setting}: {parts:?}");
        }
    }
}

/// Whether the scene that is kept is the one that would be painted now.
fn keeps_what_it_paints(session: &mut Session, after: &str) {
    let kept = format!("{:?}", session.scene());
    assert_eq!(kept, format!("{:?}", session.paint()), "after {after}");
}

#[test]
fn a_kept_scene_is_never_out_of_date() {
    let budget = Budget::unlimited();
    let mut session = session(PLACING, vec![]);
    keeps_what_it_paints(&mut session, "the start");
    touch(&mut session, 4);
    keeps_what_it_paints(&mut session, "a move");
    session.undo(&budget).unwrap();
    keeps_what_it_paints(&mut session, "taking it back");
    session.redo(&budget).unwrap();
    keeps_what_it_paints(&mut session, "making it again");
    session.set_seats(&[Seat::Human, Seat::Computer]);
    keeps_what_it_paints(&mut session, "new seats");
    session.prefer(Preferences { coordinates: true, ..Preferences::default() });
    keeps_what_it_paints(&mut session, "new preferences");
    session.restart(Dice::new([3; 32]), &budget).unwrap();
    keeps_what_it_paints(&mut session, "a new start");
    session.look();
    keeps_what_it_paints(&mut session, "looking");
}

#[test]
fn kept_pictures_are_those_that_would_be_drawn_anew() {
    for text in [PLACING, CLAIMS] {
        let mut used = session(text, vec![]);
        for cell in [4, 0, 8, 2] {
            touch(&mut used, cell);
            let kept = format!("{:?}", used.paint());
            used.painters.clear();
            assert_eq!(kept, format!("{:?}", used.paint()), "after cell {cell}");
        }
    }
}

#[test]
fn a_part_of_an_endless_board_is_touched_where_it_is_painted() {
    for tiling in ["Square", "Hexagonal"] {
        let text = format!(
            r#"(game "Endless" (players 2)
                (equipment {{(boardless {tiling}) (piece "Disc" Each) (hand Each)}})
                (rules
                    (start {{(place "Disc1" (handSite P1)) (place "Disc2" (handSite P2))}})
                    (play
                        (move (from (handSite Mover)) (to (union (sites Centre) (sites Around (sites Centre))))))
                    (end (if (no Moves Next) (result Mover Win)))))"#
        );
        let mut session = session(&text, vec![]);
        let hand = session.view().scene.panels[1].spots[0].at;
        session.touch(1, hand, &Budget::unlimited()).unwrap();
        let view = session.view();
        let open: Vec<_> =
            view.scene.panels[0].spots.iter().filter(|spot| spot.usable == Use::Open).collect();
        assert!(open.len() > 4, "{tiling}: {} places", open.len());
        for spot in &open {
            let (panel, at) = session.locate(spot.place).unwrap();
            assert!(panel == 0 && at.distance(spot.at) < 0.01, "{tiling}: {at:?} {spot:?}");
        }
        let (place, at) = (open[1].place, open[1].at);
        session.touch(0, at, &Budget::unlimited()).unwrap();
        assert_eq!(session.view().decisions, 1, "{tiling}");
        assert_ne!(session.trial().play().state.what(place.kind, place.site), 0, "{tiling}");
    }
}

/// The names of the choices after a place has been touched.
fn choices_at(session: &mut Session, panel: usize, spot: usize) -> Vec<String> {
    session.touch_spot(panel, spot, &Budget::unlimited()).unwrap();
    session.view().choices.into_iter().map(|choice| choice.label).collect()
}

#[test]
fn answers_to_a_puzzle_come_before_notes() {
    let mut session = session(
        r#"(game "Small" (players 1)
            (equipment {(board (square 2) (values Cell (range 1 4)))})
            (rules (play (satisfy (all Different (sites {0 1 2 3}))))
                (end (if (is Solved) (result P1 Win)))))"#,
        vec![],
    );
    let names = choices_at(&mut session, 0, 0);
    let answers = names.iter().take_while(|name| name.starts_with("Set ")).count();
    assert_eq!((answers, names.len()), (4, 8), "{names:?}");
    assert!(names[answers..].iter().all(|name| name.starts_with("Note ")), "{names:?}");
}

#[test]
fn choices_that_look_alike_say_what_they_do() {
    let mut session = session(
        r#"(game "Ways" (players 2)
            (equipment {
                (mancalaBoard 2 3 store:None
                    {(track "CCW" "0,E,N,W" loop:True) (track "CW" "0,N,E,S,W" loop:True)})
                (piece "Seed" Shared)
                (regions P1 (sites Bottom)) (regions P2 (sites Top))})
            (rules
                (start (set Count 2 to:(sites Track)))
                (play (or
                    (move Select (from (sites Mover)) (then (sow "CCW")))
                    (move Select (from (sites Mover)) (then (sow "CW")))))
                (end (if (no Moves Mover) (result Mover Loss)))))"#,
        vec![],
    );
    assert_eq!(
        choices_at(&mut session, 0, 1),
        ["Choose B1 (Move B1 to C1)", "Choose B1 (Move B1 to A1)"]
    );
}

#[test]
fn choices_from_a_stack_say_which_piece() {
    let mut session = session(
        r#"(game "Pile" (players 2)
            (equipment {(board (square 3)) (piece "Disc" Each)})
            (rules
                (start {(place Stack "Disc1" 0 count:3)})
                (play (forEach Level 0 (move (from 0 level:(level)) (to 4))))
                (end (if (no Pieces P1) (result Mover Win)))))"#,
        vec![],
    );
    session.touch_spot(0, 0, &Budget::unlimited()).unwrap();
    assert_eq!(
        choices_at(&mut session, 0, 4),
        [
            "Move A1 to B2 (The top piece)",
            "Move A1 to B2 (Piece 2 from the bottom)",
            "Move A1 to B2 (The lowest piece)"
        ]
    );
}

#[test]
fn choices_for_a_large_piece_say_what_it_covers() {
    let mut session = session(
        r#"(game "Bars" (players 2)
            (equipment {(board (square 3)) (tile "Bar" Each {F} numSides:4)})
            (rules
                (play (or
                    (move Add (piece (mover) state:0) (to (sites Empty)))
                    (move Add (piece (mover) state:1) (to (sites Empty)))))
                (end (if (is Full) (result Mover Win)))))"#,
        vec![],
    );
    assert_eq!(
        choices_at(&mut session, 0, 4),
        ["Place bar on B2 (Covers B2 and B3)", "Place bar on B2 (Covers B2 and C2)"]
    );
}

#[test]
fn choices_never_tell_what_chance_will_do() {
    let mut session = session(
        r#"(game "Gamble" (players 2)
            (equipment {(board (square 3)) (piece "Disc" P1) (piece "Cross" P2)})
            (rules
                (start (place "Disc1" (sites Board)))
                (play (or
                    (move Select (from (sites Occupied by:P1)) (then (remove (last From))))
                    (move Select (from (sites Occupied by:P1))
                        (then (if (= 1 (value Random (range 1 2))) (remove 8))))))
                (end (if (no Pieces P1) (result Mover Win)))))"#,
        vec![],
    );
    assert_eq!(choices_at(&mut session, 0, 4), ["Choose B2 (Take B2)", "Choose B2"]);
}

/// Dice each turn, and two pieces put on sites that chance picks.
const THROWING: &str = r#"(game "Throwing" (players 2)
    (equipment {(board (square 5)) (piece "Disc" Each) (dice d:6 num:2)})
    (rules (start (place Random {"Disc1" "Disc2"} count:2))
        (play (do (roll) next:(move Add (to (sites Empty)) (then (addScore Mover (count Pips))))))
        (end (if (is Full) (byScore)))))"#;

/// The pieces, the dice, the scores and what can be done next.
fn position(session: &mut Session) -> String {
    let view = session.view();
    let spots = &view.scene.panels[0].spots;
    let labels: Vec<_> = spots.iter().map(|spot| &spot.label).collect();
    let dice = &session.trial().play().state.dice;
    let legal = session.trial().legal();
    let scores: Vec<_> = view.players.iter().map(|player| player.score).collect();
    format!("{labels:?} {dice:?} {scores:?} {legal:?}")
}

/// Makes a number of decisions and returns the position after each, the start first.
fn throws(session: &mut Session, decisions: usize) -> Vec<String> {
    let mut seen = vec![position(session)];
    for turn in 0..decisions {
        let choice = turn * 3 % session.trial().legal().len();
        session.play(choice, &Budget::unlimited()).unwrap();
        seen.push(position(session));
    }
    seen
}

#[test]
fn redo_throws_the_same_dice_again() {
    let mut session = session(THROWING, vec![]);
    let seen = throws(&mut session, 10);
    let thrown: std::collections::BTreeSet<_> =
        seen.iter().map(|position| position.split("] ").nth(1).map(str::to_owned)).collect();
    assert!(thrown.len() > 3, "the dice have to change: {thrown:?}");
    let budget = Budget::unlimited();
    for expected in seen.iter().rev().skip(1) {
        session.undo(&budget).unwrap();
        assert_eq!(&position(&mut session), expected);
    }
    for expected in &seen[1..] {
        session.redo(&budget).unwrap();
        assert_eq!(&position(&mut session), expected);
    }
}

#[test]
fn a_save_restores_the_dice_and_the_setup() {
    let mut session = session(THROWING, vec![]);
    throws(&mut session, 10);
    let save = session.save();
    let budget = Budget::unlimited();
    let mut restored = Session::<Dice>::restore(session.loaded().clone(), &save, &budget).unwrap();
    assert_eq!(position(&mut restored), position(&mut session));
    assert_eq!(throws(&mut restored, 8), throws(&mut session, 8), "the next throws differ");
    // A game that starts with other dice has its pieces elsewhere, and other throws.
    let other = Session::new(session.loaded().clone(), vec![], Dice::new([3; 32]), &budget);
    let mut first = Session::restore(session.loaded().clone(), &save, &budget).unwrap();
    (0..10).for_each(|_| first.undo(&budget).unwrap());
    assert_ne!(position(&mut other.unwrap()), position(&mut first));
}

#[test]
fn earlier_turns_of_a_game_with_secrets_are_held_back_until_the_end() {
    let mut session = session(SECRETS, vec![]);
    let budget = Budget::unlimited();
    for cell in 0..8 {
        session.look();
        touch(&mut session, cell);
        session.look();
        assert!(session.history().is_empty(), "after {cell}");
        assert!(session.recall(0, &budget).unwrap().is_none(), "after {cell}");
    }
    touch(&mut session, 8);
    assert!(session.view().over);
    assert_eq!(session.history().len(), 9);
    assert!(session.recall(0, &budget).unwrap().is_some());
}

const LATIN: &str = r#"(game "Latin" (players 1)
    (equipment {(board (square 3) (values Cell (range 1 3))) (regions {Columns Rows})})
    (rules (play (satisfy (all Different))) (end (if (is Solved) (result P1 Win)))))"#;

/// Settles the value of a cell of a puzzle, as a player does: the cell and then the value.
fn enter(session: &mut Session, cell: usize, value: usize) {
    let budget = Budget::unlimited();
    session.touch_spot(0, cell, &budget).unwrap();
    let choices = session.view().choices;
    let (set, to) = ("Set ", format!(" to {value}"));
    let choice = choices.iter().find(|c| c.label.starts_with(set) && c.label.ends_with(&to));
    let choice = choice.unwrap_or_else(|| panic!("no {value} among {choices:?}"));
    session.play(choice.number, &budget).unwrap();
}

#[test]
fn a_puzzle_takes_an_entry_back_and_is_solved_after_it_is_restored() {
    let mut session = session(LATIN, vec![]);
    let budget = Budget::unlimited();
    enter(&mut session, 0, 1);
    let one = position(&mut session);
    // The player thinks better of a 3 and takes it back.
    enter(&mut session, 1, 3);
    session.undo(&budget).unwrap();
    assert_eq!(position(&mut session), one);
    enter(&mut session, 1, 2);
    let save = session.save();
    let mut session = Session::restore(session.loaded().clone(), &save, &budget).unwrap();
    for (cell, value) in [(2, 3), (3, 2), (4, 3), (5, 1), (6, 3), (7, 1)] {
        enter(&mut session, cell, value);
        assert!(!session.view().over, "after cell {cell}");
    }
    enter(&mut session, 8, 2);
    let view = session.view();
    assert!(view.over);
    assert_eq!(view.status, "Solved");
}
