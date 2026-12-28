//! Sites and numbers about what is near or in line. The expected values are what Java gives.

use super::Session;

/// A game on a square of 5 by 5, with Ball1 on 0 and 12 and Disc2 on 7, 13 and 18, where pieces go
/// to a set of sites.
fn game(set: &str, more: &str) -> Session {
    Session::of(&format!(
        "(game \"Test\" (players 2)
           (equipment {{(board (square 5)) (piece \"Ball\" P1) (piece \"Disc\" P2) {more}}})
           (rules (start {{(place \"Ball1\" {{0 12}}) (place \"Disc2\" {{7 13 18}})}})
                  (play (move Add (piece \"Ball1\") (to {set})))
                  (end (if (is Even 1) (result Mover Win)))))"
    ))
}

/// The sites that a set gives at the start of that game.
fn sites(set: &str) -> Vec<i32> {
    game(set, "").targets()
}

/// The sites that a set gives in the first turn and in the second.
fn sites_by_turn(set: &str) -> [Vec<i32>; 2] {
    let mut game = game(set, "");
    let first = game.targets();
    [first, game.play(0).targets()]
}

#[test]
fn around() {
    assert_eq!(sites("(sites Around 12)"), [6, 7, 8, 11, 13, 16, 17, 18]);
    assert_eq!(sites("(sites Around 6 distance:2 Orthogonal)"), [8, 16]);
    let enemies = "(sites Around (sites {12 0}) Enemy includeSelf:True)";
    assert_eq!(sites(enemies), [0, 7, 12, 13, 18]);
    let empty = "(sites Around 12 Empty Diagonal if:(< (to) (from)))";
    assert_eq!(sites(empty), [6, 8]);
}

#[test]
fn straight_lines() {
    let stopped = "(sites Direction from:12 Orthogonal stop:(= (what at:(to)) (id \"Disc2\"))
                   stopIncluded:True)";
    assert_eq!(sites(stopped), [7, 10, 11, 13, 17, 22]);
    let two = "(sites Direction from:(sites {0 24}) included:True distance:2)";
    assert_eq!(sites(two), [0, 1, 2, 5, 6, 10, 12, 14, 18, 19, 22, 23, 24]);
    assert_eq!(sites("(sites LineOfSight at:12)"), [0, 7, 13, 18]);
    assert_eq!(sites("(sites LineOfSight Empty at:12 Orthogonal)"), [10, 11, 17, 22]);
    assert_eq!(sites("(sites LineOfSight Farthest at:12 Orthogonal)"), [10, 22]);
    assert_eq!(sites("(sites Between from:0 to:24 toIncluded:True)"), [6, 12, 18, 24]);
    let between = "(sites Between from:4 fromIncluded:True to:0 cond:(!= (between) 2))";
    assert_eq!(sites(between), [1, 3, 4]);
}

#[test]
fn touching() {
    assert_eq!(sites("(sites Incident Vertex of:Cell at:7)"), [8, 9, 14, 15]);
    assert_eq!(sites("(sites Incident Cell of:Vertex at:7)"), [0, 1, 5, 6]);
    assert_eq!(sites("(sites Incident Vertex of:Vertex at:14)"), [6, 7, 11, 12]);
    assert_eq!(sites("(sites Start (piece \"Disc2\"))"), [7, 13, 18]);
    assert_eq!(sites("(sites Playable)"), [12]);
}

#[test]
fn distances() {
    // The first rule that counts steps decides how the whole game counts them.
    assert_eq!(sites("(sites Distance from:0 (exact 2))"), [2, 7, 10, 11, 12]);
    let orthogonal = "(sites Distance Orthogonal from:0 (range 2 3))";
    assert_eq!(sites(orthogonal), [2, 3, 6, 7, 10, 11, 15]);
    let step = "(sites Distance (step Orthogonal (to if:(is Empty (to)))) from:12 (min 2))";
    let far = [1, 2, 3, 4, 5, 6, 8, 9, 10, 14, 15, 16, 19, 20, 21, 22, 23, 24];
    assert_eq!(sites(step), far);
}

/// From the third step on, Java finds sites of the step before again.
#[test]
fn distances_of_a_rule_for_steps() {
    let any = |far| sites(&format!("(sites Distance (step (to if:True)) from:0 (exact {far}))"));
    assert_eq!(any(3), [2, 3, 7, 8, 10, 11, 12, 13, 15, 16, 17, 18]);
    assert_eq!(any(5), [4, 9, 14, 19, 20, 21, 22, 23, 24]);
    let turned = "(sites Distance (step (directions {Forward Rightward}) (to if:True))
                   newRotation:(% (+ (value) 1) 4) from:12 (range 2 3))";
    assert_eq!(sites(turned), [4, 8, 14, 19, 23]);
}

#[test]
fn expanded() {
    let twice = "(expand (sites {0 13}) steps:2 Orthogonal)";
    let found = [0, 1, 2, 3, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 17, 18, 19, 23];
    assert_eq!(sites(twice), found);
    assert_eq!(sites("(expand origin:6)"), [0, 1, 2, 5, 6, 7, 10, 11, 12]);
}

#[test]
fn numbers() {
    let ahead = "(sites {(ahead 0 steps:3 N) (ahead 6 E) (ahead 24 steps:2 N)})";
    assert_eq!(sites(ahead), [7, 15, 24]);
    let steps = "(sites {(count Steps 0 14) (+ 10 (count Steps Orthogonal 0 14))
                  (+ 20 (count Steps 0 (sites {24 1})))})";
    assert_eq!(sites(steps), [4, 14, 21]);
    let walked = "(sites {(count Steps (step Orthogonal (to if:(is Empty (to)))) 0 14)})";
    assert_eq!(sites(walked), [6]);
    let across = "(sites {(count Orthogonal at:0) (count Orthogonal at:1) (count Orthogonal at:6)
                   (+ 10 (count Orthogonal Edge at:0))})";
    assert_eq!(sites(across), [2, 3, 4, 15]);
    assert_eq!(sites("(sites {(edge 0 1) (edge 7 8)})"), [0, 12]);
}

#[test]
fn moves_of_a_rule() {
    let to = "(sites To (step (from 12) Orthogonal (to if:(is Empty (to)))))";
    assert_eq!(sites(to), [11, 17]);
}

#[test]
fn walks() {
    assert_eq!(sites("(sites 12 {{F F R F} {F}})"), [1, 7, 9, 11, 13, 15, 17, 23]);
    assert_eq!(sites("(sites 6 {{F L F}} rotations:False)"), [10]);
    assert_eq!(sites("(sites 0 {{F F} {L F}})"), [1, 2, 5, 10]);
    assert_eq!(sites("(sites Pattern {F R F R F} from:5)"), [5, 6, 10, 11]);
    let two = "(sites Pattern {F} from:12 whats:{(id \"Ball1\") (id \"Disc2\")})";
    assert_eq!(sites(two), [7, 12, 13]);
    assert_eq!(sites("(union (sites {}) (sites {1 2}))"), [1, 2]);
}

#[test]
fn moves_along_each_direction() {
    let targets = |between: &str, to: &str| {
        let text = format!(
            "(game \"Test\" (players 2)
               (equipment {{(board (square 5)) (piece \"Ball\" P1) (piece \"Disc\" P2)}})
               (rules (start {{(place \"Ball1\" {{0 12}}) (place \"Disc2\" {{7 13 18}})}})
                      (play (forEach Piece \"Ball\" (forEach Direction (from (from)) Orthogonal
                          (between {between}) (to {to} (apply (add (piece \"Ball1\") (to (to))))))))
                      (end (if (is Even 1) (result Mover Win)))))"
        );
        Session::of(&text).targets()
    };
    let empty = targets("(range 1 3)", "if:(is Empty (to))");
    assert_eq!(empty, [5, 10, 15, 1, 2, 3, 17, 22, 11, 10]);
    let far = targets("(range 2 4) if:(!= (between) 17)", "");
    assert_eq!(far, [10, 15, 20, 2, 3, 4, 14, 2, 10]);
}

/// Java works out what it takes to never change on the empty board, with player 1 to move.
#[test]
fn answers_from_before_the_setup() {
    assert_eq!(sites("(union (sites Around 12 Enemy) (sites {24 1 2 3}))"), [1, 2, 3, 24]);
    assert_eq!(sites("(sites Around 12 Enemy)"), [7, 13, 18]);
    let next_to =
        |owner| format!("(union (sites Incident Cell of:Cell at:12 {owner}) (sites {{1}}))");
    assert_eq!(sites(&next_to("P2")), [1]);
    assert_eq!(sites(&next_to("Neutral")), [1, 7, 11, 13, 17]);
    assert_eq!(sites(&next_to("Next")), [1, 7, 13]);
    let choice = |test| format!("(if {test} (sites {{1 2 3}}) (sites {{21 22 23}}))");
    let (yes, no) = (vec![1, 2, 3], vec![21, 22, 23]);
    assert_eq!(sites_by_turn(&choice("(is Enemy P1)")), [no.clone(), yes]);
    assert_eq!(sites_by_turn(&choice("(and (is Enemy P1) (is Friend P2))")), [no.clone(), no]);
}

/// Many rules of Java make a list of the sites they are given, and keep a list that they take to
/// never change. On the empty board all eight sites around 12 are empty, now it is five.
#[test]
fn lists_of_sites_from_before_the_setup() {
    let around = "(sites Around 12 Empty)";
    assert_eq!(sites(&format!("(sites {{(count Steps (+ 18 (mover)) {around})}})")), [1]);
    assert_eq!(sites(&format!("(sites {{(count in:{around})}})")), [3]);
    let choice = |test: &str| sites(&format!("(if {test} (sites {{1}}) (sites {{2}}))"));
    assert_eq!(choice(&format!("(is Related Adjacent (+ 18 (mover)) {around})")), [1]);
    assert_eq!(choice(&format!("(is Within (id \"Disc2\") in:{around})")), [1]);
    let all: Vec<i32> = (0..25).collect();
    assert_eq!(sites(&format!("(expand {around} steps:(mover))")), all);
    let ahead = format!("(sites Direction from:{around} N distance:(mover))");
    assert_eq!(sites(&ahead), [11, 12, 13, 16, 18, 21, 22, 23]);
}

/// The same for a move that takes its sites from such a list, and for the setup.
#[test]
fn moves_with_lists_from_before_the_setup() {
    let game = |start: &str, play: &str| {
        Session::of(&format!(
            "(game \"Test\" (players 2)
               (equipment {{(board (square 5)) (piece \"Ball\" P1) (piece \"Disc\" P2)}})
               (rules (start {{(place \"Ball1\" {{0 12}}) (place \"Disc2\" {{7 13 18}}) {start}}})
                      (play {play})
                      (end (if (is Even 1) (result Mover Win)))))"
        ))
    };
    let around = "(sites Around 12 Empty)";
    let eight = [6, 7, 8, 11, 13, 16, 17, 18];
    let to = |set: &str| format!("(move Add (piece (mover)) (to {set}))");
    assert_eq!(game("", &format!("(move Select (from {around}))")).targets(), eight);
    let second = format!("(move Select (from (sites {{12}})) (to {around}))");
    assert_eq!(game("", &second).targets(), eight);
    let remember = format!("(set RememberValue {around})");
    assert_eq!(game(&remember, &to("(sites (values Remembered))")).targets(), eight);
    let hide = format!("(set Hidden {around} to:P1)");
    assert_eq!(game(&hide, &to("(sites Hidden to:P1)")).targets(), eight);
    let rest = "(union (sites {1}) (sites Occupied by:P2))";
    let remove = format!("(move Add (piece (mover)) (to {rest}) (then (remove {around})))");
    let mut removed = game("", &remove);
    assert_eq!(removed.targets(), [1, 7, 13, 18]);
    assert_eq!(removed.play(0).targets(), [1]);
}

#[test]
fn numbers_from_before_the_setup() {
    let first = "(if (is Enemy P1) 1 2)";
    let far = |range: &str| sites(&format!("(sites Distance from:0 {range})"));
    assert_eq!(far(&format!("(exact {first})")), [2, 7, 10, 11, 12]);
    let two = far(&format!("(range {first} 3)"));
    assert_eq!(two, [2, 3, 7, 8, 10, 11, 12, 13, 15, 16, 17, 18]);
    assert_eq!(sites("(sites (array {1 2 (if (is Enemy P1) 3 4)}))"), [1, 2, 4]);
}

#[test]
fn the_container_that_the_first_player_means() {
    let set = "(sites {(- (count Sites at:(- (mover) 1)) 1) 3 4})";
    let mut game = game(set, "(hand Shared size:3)");
    assert_eq!(game.targets(), [3, 4, 24]);
    assert_eq!(game.play(0).targets(), [3, 4, 24]);
}

#[test]
fn a_named_region_that_changes() {
    let set = "(if (is In 12 (sites P1)) (sites {1 2 3}) (sites {21 22 23}))";
    let occupied = "(regions \"Home\" P1 (forEach (sites {11 12}) if:(is Occupied (site))))";
    assert_eq!(game(set, occupied).targets(), [1, 2, 3]);
    // As a part of another set it is what it was at first.
    let part = "(if (is In 12 (union (sites P1) (sites {3}))) (sites {1 2 3}) (sites {21 22 23}))";
    assert_eq!(game(part, occupied).targets(), [21, 22, 23]);
}

/// The sites that a set gives on an empty board, in a game with other equipment and with a rule
/// after each move.
fn sites_on(board: &str, set: &str, more: &str, then: &str) -> Vec<i32> {
    let text = format!(
        "(game \"Test\" (players 2)
           (equipment {{(board {board}) (piece \"Ball\" P1) (piece \"Disc\" P2) {more}}})
           (rules (play (move Add (piece (mover)) (to {set}) {then}))
                  (end (if (is Even 1) (result Mover Win)))))"
    );
    Session::of(&text).targets()
}

/// A rule that asks for a layer makes rows and columns go by the ground, unless it is in a region.
#[test]
fn rows_of_a_pyramid() {
    let board = "(square 3 pyramidal:True) use:Vertex";
    let layer = "(then (set Var \"a\" (layer of:0)))";
    let region = "(regions \"Low\" (sites Layer Vertex (layer of:0 Vertex)))";
    assert_eq!(sites_on(board, "(sites Row 1)", "", ""), [3, 4]);
    assert_eq!(sites_on(board, "(sites Row 1)", region, ""), [3, 4]);
    assert_eq!(sites_on(board, "(sites Row 1)", "", layer), [5, 6, 7, 8]);
    let two = "(union (sites Row 1) (sites Row 3))";
    assert_eq!(sites_on(board, two, "", layer), [5, 6, 7, 8]);
    let coordinates = "(sites {0 (coord row:2 column:2) (coord row:1 column:3)})";
    assert_eq!(sites_on(board, coordinates, "", ""), [0, 4, 6]);
    assert_eq!(sites_on(board, coordinates, "", layer), [0, 4, 13]);
}

/// Java makes no table of distances for a named region, and uses that of other rules.
#[test]
fn a_region_that_counts_steps() {
    let far = "(union (sites \"Far\") (sites {24}))";
    let near = "(regions \"Far\" (sites Distance from:0 (exact 1)))";
    assert_eq!(sites_on("(square 5)", far, near, ""), [24]);
    let both = "(union (sites \"Far\") (sites Distance Orthogonal from:24 (exact 1)))";
    let second = "(regions \"Far\" (sites Distance Adjacent from:0 (exact 2)))";
    assert_eq!(sites_on("(square 5)", both, second, ""), [2, 6, 10, 19, 23]);
}

/// Java forgets to tell the condition of `(count Pieces ...)` which kind of site the board uses.
#[test]
fn pieces_that_pass_a_test() {
    let counted = |test: &str| {
        let text = format!(
            "(game \"Test\" (players 2)
               (equipment {{(board (square 4) use:Vertex) (piece \"Ball\" P1) (piece \"Disc\" P2)}})
               (rules (play (move Add (piece (mover)) (to (sites {{(count Pieces All if:{test})}}))))
                      (end (if (is Even 1) (result Mover Win)))))"
        );
        Session::of(&text).play(0).targets()
    };
    assert_eq!(counted("(is Occupied (site))"), [0]);
    assert_eq!(counted("(is Occupied Vertex (site))"), [1]);
    assert_eq!(counted("(= 0 (size Array (array (forEach Level at:(site)))))"), [1]);
}

/// The setup can give a site another phase. The lists of the phases stay as they were.
#[test]
fn phases_that_the_setup_changes() {
    let targets = |rule: &str, set: &str| {
        let text = format!(
            "(game \"Test\" (players 2)
               (equipment {{(board (square 5)) (piece \"Ball\" P1) (piece \"Disc\" P2)}})
               (rules (start {{ {rule} }})
                      (play (move Add (piece (mover)) (to {set})))
                      (end (if (is Even 1) (result Mover Win)))))"
        );
        Session::of(&text).targets()
    };
    let phases = "(sites {(phase of:3) (+ 10 (phase of:(max 3 (count Moves))))})";
    assert_eq!(targets("(set Phase 4 at:3)", phases), [4, 14]);
    let odd = [1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23];
    assert_eq!(targets("(set Phase 1 at:0)", "(sites Phase 1)"), odd);
    let costs = "(sites {(cost at:3) (cost Vertex at:3) (+ 10 (cost in:(sites {3 4 5}))) 1 2})";
    let both = "(set Cost 7 at:3) (set Cost 4 Vertex to:(sites {3 4}))";
    assert_eq!(targets(both, costs), [1, 2, 4, 7, 17]);
}

/// The consequences of a move see the level where its piece landed.
#[test]
fn the_level_of_the_last_move() {
    let landing = |effect: &str| {
        let text = format!(
            "(game \"Test\" (players 2)
               (equipment {{(board (square 3)) (piece \"Ball\" P1) (piece \"Disc\" P2)}})
               (rules (play (move Add (piece (mover)) (to (sites {{0}}) {effect}) stack:True
                                 (then (set Var \"level\" (last LevelTo)))))
                      (end (if (is Even 1) (result Mover Win)))))"
        );
        let mut game = Session::of(&text);
        game.play(0).play(0);
        game.trial.play().state.memory.named_value("level")
    };
    assert_eq!(landing(""), 1);
    assert_eq!(landing("(apply if:(is Occupied (to)) (remove (to) level:0))"), 0);
}

/// While a move is being made, what its `(apply ...)` takes away does not count as a place it went to.
#[test]
fn where_the_last_move_went() {
    let sum = |more: &str| {
        let text = format!(
            "(game \"Test\" (players 2)
               (equipment {{(board (square 5)) (piece \"Ball\" P1) (piece \"Disc\" P2)}})
               (rules (start {{(place \"Ball1\" {{0 12}}) (place \"Disc2\" {{7 13 18}})}})
                      (play (move Add (piece (mover)) (to (sites {{17}}) {more})
                                 (then (set Var \"sum\" 0
                                     (then (set Var \"sum\" (+ (array (sites LastTo)))))))))
                      (end (if (is Even 1) (result Mover Win)))))"
        );
        Session::of(&text).play(0).trial.play().state.memory.named_value("sum")
    };
    assert_eq!(sum(""), 17);
    assert_eq!(sum("(apply (remove (sites Around (to))))"), 17);
}
