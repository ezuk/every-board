//! Groups, connections, shapes and territory.
//!
//! Each game adds what it asks about to the scores, one weight per question. The choices and the
//! final scores come from games played in Java.

use super::{First, Session, scores};
use crate::budget::{Budget, CancelFlag, Stop};
use crate::site::OFF;

/// Territory, the biggest group and whether all groups pass a test.
#[test]
fn territory_the_biggest_group_and_all_groups() {
    let game = r#"(game "Test" (players 2) (equipment { (board (square 4)) (piece "Disc" Each) })
 (rules (play (move Add (to (sites Empty)) (then (and {
   (addScore Mover (size Territory Mover))
   (addScore Mover (* 100 (count SizeBiggestGroup if:(= (who at:(to)) (mover)))))
   (if (all Groups Orthogonal if:(< 1 (count Sites in:(sites)))) (addScore Mover 10000))
 }))))
 (end (if (is Full) (byScore)))))"#;
    let choices = [1, 6, 5, 7, 9, 7, 8, 8, 1, 5, 2, 2, 2, 0, 0, 0];
    assert_eq!(scores(game, &choices), [32915, 43600]);
}

/// Every way of measuring and counting groups.
#[test]
fn group_sizes_counts_and_liberties() {
    let game = r#"(game "Test" (players 2) (equipment { (board (hex 3)) (piece "Disc" Each) })
 (rules (play (move Add (to (sites Empty)) (then (and {
   (addScore Mover (count Liberties Orthogonal))
   (addScore Mover (* 100 (count Groups if:(= (who at:(to)) (mover)))))
   (addScore Mover (* 10000 (max (sizes Group Orthogonal Next))))
   (addScore Next (* 1 (size Array (sizes Group Orthogonal if:(is Occupied (to)) min:2))))
   (addScore Next (* 10 (size Array (sizes Group Orthogonal))))
   (addScore Next (* 100 (size Group at:(last To) Orthogonal)))
   (addScore Next (* 1000 (count Sites in:(sites Group at:(last To)))))
   (addScore Next (* 100000 (count Groups Orthogonal min:2)))
   (forEach Group Orthogonal (addScore P1 (* 1000000 (count Sites in:(sites)))))
 }))))
 (end (if (is Full) (byScore)))))"#;
    let choices = [8, 17, 16, 10, 4, 8, 0, 7, 2, 3, 8, 5, 0, 5, 2, 0, 1, 1, 0];
    assert_eq!(scores(game, &choices), [101845130, 1975020]);
}

/// Connections of each kind, rings and lost connections on a hexagon.
#[test]
fn connections_loops_and_blocks() {
    let game = r#"(game "Test" (players 2) (equipment { (board (hex 4)) (piece "Disc" Each)
   (regions P1 { (sites Side NE) (sites Side SW) }) (regions P2 { (sites Side NW) (sites Side SE) }) })
 (rules (play (move Add (to (sites Empty)) (then (and {
   (if (is Connected Mover) (addScore Mover 1))
   (if (is Connected 2 Sides) (addScore Mover 10))
   (if (is Connected 2 SidesNoCorners) (addScore Mover 100))
   (if (is Connected 2 Corners) (addScore Mover 1000))
   (if (is Connected 3 Sides) (addScore Mover 10000))
   (if (is Loop) (addScore Mover 100000))
   (if (is Loop surround:Next) (addScore Mover 1000000))
   (if (is Blocked Mover) (addScore Next 1))
   (if (is Blocked Next) (addScore Next 10))
 }))))
 (end (if (is Full) (byScore)))))"#;
    let choices = [
        24, 13, 13, 9, 9, 31, 28, 10, 28, 13, 16, 12, 14, 7, 1, 10, 14, 5, 18, 6, 5, 3, 10, 7, 6,
        4, 0, 7, 3, 0, 2, 2, 1, 0, 1, 1, 0,
    ];
    assert_eq!(scores(game, &choices), [1173932, 121171]);
}

/// Freedom and the corners of pyramids.
#[test]
fn freedom_and_pyramid_corners() {
    let game = r#"(game "Test" (players 2) (equipment { (board (square 4 pyramidal:True) use:Vertex) (piece "Ball" Each) })
 (rules (play (move Add (to (sites Empty)) (then (and {
   (if (is Freedom (sites Group at:(last To) isVisible:True) (last To)) (addScore Mover 1))
   (if (is Freedom (sites Group at:(last To) isVisible:True) 1) (addScore Mover 100))
   (if (is PyramidCorners from:(last To)) (addScore Mover 10000))
   (if (is PyramidCorners froms:(sites Occupied by:Mover)) (addScore Next 1))
   (addScore Next (* 100 (size Group at:(last To))))
 }))))
 (end (if (is Full) (byScore)))))"#;
    let choices = [
        5, 28, 10, 23, 0, 19, 12, 16, 18, 8, 10, 7, 9, 13, 0, 7, 13, 6, 4, 0, 4, 6, 3, 0, 2, 0, 1,
        0, 1, 0,
    ];
    assert_eq!(scores(game, &choices), [7811, 21908]);
}

/// Trees, their centres, regular graphs, paths and territory on edges.
#[test]
fn shapes_of_the_graph() {
    let game = r#"(game "Test" (players 2) (equipment { (board (square 3) use:Vertex) (piece "Stick" Each) })
 (rules (play (move Add (to Edge (sites Empty Edge)) (then (and {
   (moveAgain) (if (is Tree Mover) (addScore Mover 1))
   (if (is SpanningTree Mover) (addScore Mover 10))
   (if (is CaterpillarTree Mover) (addScore Mover 100))
   (if (< (last To) 9) (if (is TreeCentre Mover) (addScore Mover 1000)))
   (if (is RegularGraph Mover) (addScore Mover 10000))
   (if (is RegularGraph Mover k:2) (addScore Mover 100000))
   (if (is RegularGraph Mover odd:True) (addScore Mover 1000000))
   (if (is Path Edge P1 length:(range 2 4)) (addScore Next 2))
   (if (is Path Edge P1 length:(range 3 4) closed:True) (addScore Next 20))
   (if (is Path Edge P1 length:(exact 4) closed:True) (addScore Next 200))
   (if (is Path Edge P1 length:(exact 3)) (addScore Next 2000))
   (addScore Next (* 10000 (size Territory Edge Mover)))
 }))))
 (end (if (no Moves Next) (byScore)))))"#;
    let choices = [4, 3, 1, 7, 7, 5, 1, 3, 3, 0, 1, 0];
    assert_eq!(scores(game, &choices), [2118, 662452]);
}

/// Groups in a pyramid, where some pieces are hidden.
#[test]
fn groups_of_pieces_that_can_be_seen() {
    let game = r#"(game "Test" (players 2) (equipment { (board (square 4 pyramidal:True) use:Vertex) (piece "Ball" Each) })
 (rules (play (move Add (to (sites Empty)) (then (and {
   (addScore P1 (count Sites in:(sites Group at:(last To) isVisible:True)))
   (addScore P1 (* 100 (count Sites in:(sites Group from:(sites Occupied by:Mover) Orthogonal isVisible:True))))
   (addScore P1 (* 10000 (count Sites in:(sites Group from:(sites Occupied by:Mover) if:(is Occupied (to))))))
   (addScore P2 (size Array (sizes Group isVisible:True)))
   (addScore P2 (* 100 (max (sizes Group Next isVisible:True))))
   (addScore P2 (* 10000 (size Array (sizes Group Orthogonal of:(next)))))
 }))))
 (end (if (is Full) (byScore)))))"#;
    let choices = [
        13, 7, 9, 5, 15, 16, 23, 0, 2, 15, 5, 14, 15, 10, 12, 11, 8, 4, 8, 5, 4, 5, 7, 3, 0, 3, 2,
        2, 1, 0,
    ];
    assert_eq!(scores(game, &choices), [4584128, 892663]);
}

/// `(apply ...)` makes its moves when its condition holds, and none otherwise.
#[test]
fn apply_on_its_own() {
    let mut game = Session::new(
        3,
        "(play (move Add (to (sites Empty)) (then
           (forEach Site (sites Occupied by:All) (apply if:(= (site) 0) (remove (site)))))))
         (end (if (is Full) (result Mover Win)))",
    );
    game.play(1);
    assert_eq!(game.board(), [0, 1, 0]);
    game.play(0);
    assert_eq!(game.board(), [0, 1, 0]);
}

/// Every site has to pass the test, and no two may hold the same piece.
#[test]
fn all_sites_different() {
    let mut game = Session::new(
        3,
        "(start {(place \"Disc1\" 0) (place \"Disc2\" 1)}) (play (move Add (to (sites Empty))))
         (end {(if (all Different (sites Occupied by:All) if:(is Occupied (site))) (result Mover Loss))
               (if (is Full) (result Mover Win))})",
    );
    game.play(0);
    assert_eq!(game.trial.play().standing.outcome.map(|outcome| outcome.winner), Some(2));
}

/// A container called "Hand", asked for by a role, is that role's hand.
#[test]
fn sites_in_the_hand_of_a_role() {
    let game = Session::new(
        2,
        "(start {(place \"Ball\" \"Hand\") (place \"Disc1\" 0)})
         (play (move (from (sites Occupied by:Mover container:\"Hand\")) (to (sites Empty))))
         (end (if (no Moves Next) (result Mover Win)))",
    );
    let from: Vec<_> = game.trial.legal().iter().map(|m| m.from).collect();
    assert_eq!(from, [2]);
}

/// Three pieces in a row on vertices are a path of three.
#[test]
fn a_path_of_vertices() {
    let game = r#"(game "Test" (players 2) (equipment { (board (square 3) use:Vertex) (piece "Disc" Each) })
 (rules (play (move Add (to (sites Empty)) (then
   (if (is Path Vertex Mover length:(exact 3)) (addScore Mover 1)))))
 (end (if (is Full) (byScore)))))"#;
    let mut session = Session::of(game);
    // Player 1 takes vertices 0, 1 and 2, and player 2 takes 8, 6 and 4.
    for choice in [0, 7, 0, 4, 0] {
        session.play(choice);
    }
    assert_eq!(session.trial.play().standing.scores[1..], [1, 0]);
}

/// Rings with a tail, lengths no path can have and paths from one vertex, on edges.
#[test]
fn paths_of_edges_next_to_other_edges() {
    let game = r#"(game "Test" (players 2) (equipment { (board (tri 3) use:Vertex) (piece "Stick" Each) })
 (rules (play (move Add (to Edge (sites Empty Edge)) (then (and {
   (moveAgain)
   (if (is Path Edge P1 length:(range 3 9)) (addScore P1 1))
   (if (is Path Edge P1 length:(exact 5)) (addScore P1 100))
   (if (is Path Edge P1 length:(range 5 3)) (addScore P1 10000))
   (if (is Path Edge from:3 P1 length:(range 2 4)) (addScore P2 1))
   (if (is Path Edge P1 length:(range 2 5) closed:True) (addScore P2 100))
   (if (is CaterpillarTree Mover) (addScore P2 10000))
 }))))
 (end (if (no Moves Next) (byScore)))))"#;
    assert_eq!(scores(game, &[3, 5, 0, 5, 1, 3, 2, 0, 0]), [4, 404]);
    assert_eq!(scores(game, &[5, 6, 5, 0, 0, 0, 0, 1, 0]), [105, 10402]);
}

/// Paths of vertices that start on another player's piece or on none.
#[test]
fn paths_of_vertices_from_any_start() {
    let game = r#"(game "Test" (players 2) (equipment { (board (tri 4) use:Vertex) (piece "Disc" Each) })
 (rules (play (move Add (to (sites Empty)) (then (and {
   (if (is Path Vertex Mover length:(exact 4)) (addScore Mover 1))
   (if (is Path Vertex Next length:(range 2 4)) (addScore Mover 100))
   (if (is Path Vertex Next length:(exact 3)) (addScore Next 1))
   (if (is Path Vertex from:0 P1 length:(exact 3)) (addScore P1 10000))
   (if (is Path Vertex from:9 P2 length:(range 3 2)) (addScore P2 10000))
 }))))
 (end (if (is Full) (byScore)))))"#;
    assert_eq!(scores(game, &[3, 8, 5, 6, 1, 1, 3, 1, 0, 0]), [502, 500]);
    assert_eq!(scores(game, &[4, 5, 1, 4, 4, 2, 3, 1, 0, 0]), [402, 501]);
}

/// The groups of `Each` are those of nobody, unlike the groups of `All` and `Shared`.
#[test]
fn group_sizes_of_each_all_and_neutral() {
    let game = r#"(game "Test" (players 3) (equipment { (board (hex 3)) (piece "Disc" Each) (piece "Rock" Neutral) })
 (rules (play (move Add (piece {(id "Disc" Mover) (id "Rock0")}) (to (sites Empty)) (then (and {
   (addScore P1 (max (union (sizes Group Orthogonal Each) (sizes Group Orthogonal All))))
   (addScore P2 (size Array (sizes Group Orthogonal Each)))
   (addScore P2 (* 1000 (size Array (sizes Group Orthogonal Shared))))
   (addScore P3 (size Array (sizes Group Orthogonal Neutral)))
   (addScore P3 (* 1000 (size Array (sizes Group Orthogonal Mover min:2))))
 }))))
 (end (if (is Full) (byScore)))))"#;
    let choices = [17, 21, 17, 23, 15, 10, 16, 5, 19, 15, 14, 10, 2, 3, 0, 3, 0, 1, 1];
    assert_eq!(scores(game, &choices), [159, 19000, 2018]);
}

/// Pieces in hands do not count when all pieces should be different.
#[test]
fn all_different_looks_at_the_board_only() {
    let game = r#"(game "Test" (players 2) (equipment { (board (square 3)) (piece "Disc" Each) (piece "Ball" Each) (hand Each size:2) })
 (rules (start { (place "Disc1" (handSite P1)) (place "Disc2" (handSite P2)) (place "Ball1" (handSite P1 1) count:4) (place "Ball2" (handSite P2 1) count:4) })
 (play (move (from (sites Occupied by:Mover container:"Hand")) (to (sites Empty)) (then (and {
   (if (all Different (sites Hand Mover) if:(is Occupied (site))) (addScore Mover 1))
   (if (all Different (union (sites Hand Next) (sites Corners)) if:(!= 4 (site))) (addScore Mover 10))
   (if (all Different (sites Occupied by:Mover) if:(is Mover (who at:(site)))) (addScore Mover 100))
   (if (all Different (difference (sites Hand Next) (handSite Next)) if:(is Occupied (site))) (addScore Next 1000))
 }))))
 (end (if (is Full) (byScore)))))"#;
    assert_eq!(scores(game, &[1, 1, 2, 2, 4, 2, 2, 1, 0]), [4200, 5200]);
    assert_eq!(scores(game, &[12, 13, 7, 5, 6, 3, 5, 0, 0]), [3000, 5100]);
}

/// Plays four tiles that form a ring and a fifth that leads into it, then gives the winner when
/// the ring is asked for after that many moves.
fn ring_of_tiles(asked: usize) -> i32 {
    let game = r#"(game "Test" (players 2) (equipment { (board (square 3))
   (tile "Bend" Shared numSides:4 { (path from:0 to:1 colour:1) (path from:2 to:3 colour:2) }) })
 (rules (play (move Add (piece "Bend") (to (if (< (count Moves) 4) (intersection (sites Empty) (sites {0 1 3 4})) (sites {2}))) (then (set Rotation (to (last To)) (if (= 0 (last To)) 0 (if (= 3 (last To)) 2 (if (= 4 (last To)) 4 6))) previous:False next:False))))
 (end { (if (and (= ASKED (count Moves)) (is Loop 1 path:True)) (result P1 Win)) (if (= 5 (count Moves)) (result Mover Draw)) })))"#;
    let mut session = Session::of(&game.replace("ASKED", &asked.to_string()));
    for choice in [1, 0, 1, 0, 0] {
        if !session.trial.is_over() {
            session.play(choice);
        }
    }
    session.trial.play().standing.outcome.map_or(OFF, |outcome| outcome.winner)
}

/// The last tile closes the ring after four moves. After five it is outside, where Java searches
/// for ever.
#[test]
fn rings_of_tiles() {
    assert_eq!(ring_of_tiles(4), 1);
    assert_eq!(ring_of_tiles(5), 0);
}

/// Looking for forced moves closes the centre of an empty boardless game. A first piece opens the
/// cells around it.
#[test]
fn forced_moves_close_an_empty_board() {
    let mut session = Session::of(
        r#"(game "Test" (players 2) (equipment { (boardless Square) (piece "Disc" Each) (piece "Ball" Each) })
 (rules (meta (automove))
   (play (move Add (piece {(id "Disc" Mover) (id "Ball" Mover)}) (to (if (= 0 (count Moves)) (sites {(centrePoint)}) (sites Around (sites Occupied by:All) Orthogonal if:(is Empty (to)))))))
   (end (if (= 4 (count Moves)) (result Mover Win)))))"#,
    );
    let open = |session: &Session| {
        let cells = 0..session.game.equipment.board.topology.cells.len() as i32;
        let board = session.trial.play().state.container(0).unwrap();
        cells.filter(|&cell| board.is_playable(cell)).collect::<Vec<_>>()
    };
    assert_eq!(open(&session), []);
    session.play(1);
    assert_eq!(open(&session), [798, 799, 800, 839, 841, 880, 881, 882]);
}

/// Plays one move that leads to the rule, on a board full of pieces but for one row, with ever more
/// work allowed. The move has to be refused until there is enough.
fn stops_with_the_budget(board: &str, kind: &str, rule: &str) {
    let mut session = Session::of(&format!(
        "(game \"Test\" (players 2) (equipment {{ {board} (piece \"Disc\" Each) }})
         (rules (start (place \"Disc1\" {kind} (difference (sites Board {kind}) (sites Row 5))))
          (play (move Add (to {kind} (sites Empty {kind})) (then {rule})))
          (end (if (is Full) (byScore)))))"
    ));
    let mut tries = (0..).map(|power| Budget::new(1 << power, CancelFlag::new()));
    let mut refused = 0;
    while let Some(budget) = tries.next()
        && session.game.apply(&mut session.trial, 0, &mut First, &budget).is_err()
    {
        assert_eq!(budget.stopped(), Some(Stop::OutOfBudget), "{rule}");
        refused += 1;
    }
    assert!(refused > 4, "{rule} takes next to no work");
}

#[test]
fn groups_stop_with_the_budget() {
    let board = "(board (square 15)) (regions P1 { (sites Side N) (sites Side S) })";
    for rule in [
        "(if (is Connected Mover) (addScore Mover 1))",
        "(if (is Blocked Mover) (addScore Mover 1))",
        "(if (is Loop) (addScore Mover 1))",
        "(addScore Mover (max (sizes Group)))",
        "(addScore Mover (count Groups))",
        "(addScore Mover (count SizeBiggestGroup))",
        "(addScore Mover (count Liberties))",
        "(addScore Mover (size Territory Mover))",
        "(addScore Mover (size Group at:(last To)))",
        "(addScore Mover (count Sites in:(sites Group from:(sites Occupied by:Mover))))",
        "(if (all Groups if:(< 1 (count Sites in:(sites)))) (addScore Mover 1))",
        "(forEach Group (addScore P1 (count Sites in:(sites))))",
    ] {
        stops_with_the_budget(board, "Cell", rule);
    }
}

#[test]
fn shapes_stop_with_the_budget() {
    for (kind, rule) in [
        ("Edge", "(if (is Tree Mover) (addScore Mover 1))"),
        ("Edge", "(if (is SpanningTree Mover) (addScore Mover 1))"),
        ("Edge", "(if (is CaterpillarTree Mover) (addScore Mover 1))"),
        ("Edge", "(if (is RegularGraph Mover) (addScore Mover 1))"),
        ("Edge", "(if (is Path Edge Mover length:(range 3 400)) (addScore Mover 1))"),
        ("Vertex", "(if (is Path Vertex Mover length:(exact 30)) (addScore Mover 1))"),
        ("Edge", "(addScore Mover (size Territory Edge Mover))"),
    ] {
        stops_with_the_budget("(board (square 10) use:Vertex)", kind, rule);
    }
}
