//! Putting pieces down and changing them, where Java does something that is easy to miss.
//!
//! What the moves lead to comes from the same games played in Java.

use std::collections::VecDeque;

use super::{First, Session};
use crate::chance::Chance;
use crate::play::notation::write_move;
use crate::site::SiteType;

const PIECES: &str = r#"(piece "Disc" Each) (piece "Ball" Each)"#;
const FLIPPING: &str = r#"(piece "Disc" Each (flips 1 2)) (piece "Ball" Each (flips 1 2))"#;

/// A game for two that asks for counts and variables, so that it keeps them.
fn game(board: &str, pieces: &str, rules: &str) -> Session {
    Session::of(&format!(
        r#"(game "Test" (players 2) (equipment {{{board} {pieces}}}) (rules {rules}
         (end (if (and (< 9 (count Moves)) (!= -999 (+ {{(count at:0) (var "a") (var "b")}})))
          (result Mover Draw)))))"#
    ))
}

/// A game with discs and balls on a square board of nine cells.
fn on_cells(rules: &str) -> Session {
    game("(board (square 3))", PIECES, rules)
}

/// A game with pieces that have two sides, on the vertices of a square board and in hands. The first
/// hand starts at site 9, the number of cells.
fn with_hands(rules: &str) -> Session {
    game("(board (square 3) use:Vertex) (hand Each size:2)", FLIPPING, rules)
}

/// A game in which players put down discs, and something follows.
fn after_a_disc(start: &str, follows: &str) -> Session {
    with_hands(&format!(
        r#"(start {start})
         (play (move Add (piece (id "Disc" Mover)) (to Vertex (sites Empty Vertex))
          (then (and {{{follows}}}))))"#
    ))
}

impl Session {
    /// Makes several moves.
    fn after(mut self, choices: &[usize]) -> Self {
        choices.iter().for_each(|&choice| {
            self.play(choice);
        });
        self
    }

    /// All that a legal move would lead to, as Java writes it.
    fn shows(&self, choice: usize, chance: &dyn Chance) -> String {
        let chosen = &self.trial.legal()[choice];
        write_move(&self.game.preview(&self.trial, chosen, chance, &self.budget).unwrap())
    }

    /// The changes that a legal move would lead to, without where it goes and who makes it.
    fn changes(&self, choice: usize) -> String {
        let shown = self.shows(choice, &First);
        shown.split_once("actions=").map_or(shown.clone(), |(_, changes)| changes.to_owned())
    }

    /// The setup, one change for each move.
    fn setup(&self) -> Vec<String> {
        self.trial.play().moves.iter().map(|m| write_move(m)).collect()
    }
}

/// The numbers that Java drew, one after the other.
#[derive(Clone)]
struct Drawn(VecDeque<u32>);

impl Chance for Drawn {
    fn below(&mut self, bound: u32) -> u32 {
        self.0.pop_front().unwrap() % bound
    }

    fn unit(&mut self) -> f64 {
        0.0
    }

    fn fork(&self) -> Box<dyn Chance> {
        Box::new(self.clone())
    }
}

#[test]
fn a_later_piece_is_worked_out_at_the_last_site_of_the_one_before() {
    for word in ["Add", "Claim"] {
        let session = on_cells(&format!(
            r#"(play (move {word} (piece {{(id "Disc" Mover)
               (if (< (to) 0) (id "Disc" Mover) (id "Ball" Mover))}}) (to (sites Empty))))"#
        ));
        assert_eq!(session.changes(9), "[Add:type=Cell,to=0,what=3,decision=true]]");
    }
}

#[test]
fn large_pieces_before_a_small_one_get_what_follows() {
    let session = game(
        "(board (square 4))",
        r#"(tile "Bar" Each {F}) (piece "Disc" Each) (piece "Ball" Each)"#,
        r#"(play (move Add (piece {(id "Bar" Mover) (id "Disc" Mover)}) (to (count Moves))
            (then (addScore Mover 1))))"#,
    );
    assert_eq!(
        session.changes(0),
        "[Add:type=Cell,to=0,what=1,state=0,decision=true],[SetScore:player=1,score=1,add=true]]"
    );
}

#[test]
fn a_claim_of_no_site_is_still_a_move() {
    let session = on_cells(
        r#"(play (or (move Claim (piece {"Disc1" "Ball2"})
             (to (max (array (sites Occupied by:Mover)))))
            (move Add (to (sites Empty)))))"#,
    );
    assert_eq!(session.trial.legal().len(), 10);
    assert_eq!(session.changes(0), "[Add:type=Cell,to=-1,what=1,decision=true]]");
}

#[test]
fn effects_of_a_destination_do_not_know_the_origin() {
    let session = on_cells(
        r#"(start {(place "Disc1" {1 2}) (place "Disc2" {6 7})})
           (play (move (from (sites Occupied by:Mover))
            (to (sites Empty) (apply if:(< (from) 1) (set Counter 7)))))"#,
    );
    assert_eq!(
        session.changes(1),
        "[SetCounter:counter=7],[Move:typeFrom=Cell,from=1,typeTo=Cell,to=3,decision=true]]"
    );
}

/// Java does not prepare the level, so that it means cells where the board uses vertices.
#[test]
fn a_level_reads_cells_and_knows_no_names() {
    let vertices = |rules: &str| game("(board (square 3) use:Vertex)", PIECES, rules);
    let adding = "(play (move Add (to (sites {0 1 2 3}) level:(size Stack at:(to))) stack:True))";
    assert_eq!(
        vertices(adding).after(&[1]).changes(1),
        "[Insert:type=Vertex,to=1,level=0,what=2,decision=true]]"
    );
    let removing = r#"(start (place Stack items:{"Disc1" "Ball2" "Disc1"} 3))
        (play (or (move Add (to (sites {0 1})) stack:True)
         (move Remove 3 level:(size Stack at:(last To)))))"#;
    assert_eq!(vertices(removing).changes(2), "[Remove:type=Vertex,to=3,level=0,decision=true]]");
    let named = on_cells(
        r#"(start (place Stack items:{"Ball1" "Disc1"} 4)) (play (move Add (piece "Disc1")
            (to 4 level:(count Sites in:(sites Occupied by:All components:{"Ball"})))
            stack:True))"#,
    );
    assert_eq!(named.changes(0), "[Insert:type=Cell,to=4,level=0,what=1,decision=true]]");
}

#[test]
fn the_state_of_a_promotion_is_left_out() {
    let session = game(
        "(board (square 3))",
        FLIPPING,
        r#"(start {(place "Disc1" 0) (place "Disc2" 1)})
           (play (or (move Add (to (sites Empty))) (forEach Site (sites Occupied by:Mover)
            (move Promote (site) (piece "Ball" state:2) Mover
             (then (set Var "a" (state at:(last To))))))))"#,
    );
    assert_eq!(
        session.changes(7),
        "[Promote:type=Cell,to=0,what=3,decision=true],[SetVar:name=a,value=0]]"
    );
}

#[test]
fn a_piece_turns_where_the_move_starts_if_sites_are_named() {
    let session = on_cells(
        r#"(play (move Add (to (sites Empty)
            (apply (set Rotation (to (sites {0 1 2})) 1 previous:False next:False)))))"#,
    );
    assert_eq!(
        session.changes(0),
        "[SetRotation:type=Cell,to=0,rotation=1],[Add:type=Cell,to=0,what=1,decision=true]]"
    );
}

#[test]
fn pieces_turn_on_a_board_of_several_shapes() {
    let session = game(
        "(board (tiling T3636 2) use:Vertex)",
        PIECES,
        r#"(start {(place "Disc1" 0) (place "Disc2" 5)})
           (play (move (from (sites Occupied by:Mover))
            (to (sites Around (from)) (rotations {N NNE E}) if:(is Empty (to)))
            (then (set Var "a" (rotation at:(last To))))))"#,
    );
    assert_eq!(
        session.changes(0),
        "[Move:typeFrom=Vertex,from=0,typeTo=Vertex,to=1,decision=true],\
         [SetRotation:type=Vertex,to=1,rotation=0],[SetVar:name=a,value=0]]"
    );
}

#[test]
fn swapped_pieces_are_read_from_cells() {
    let session = game(
        "(board (square 3) use:Vertex)",
        PIECES,
        r#"(start (place "Disc1" 3))
           (play (or (move Swap Pieces 3 (last To)) (move Add (to (sites Empty)))))"#,
    );
    assert_eq!(
        session.changes(0),
        "[Move:typeFrom=Cell,from=3,typeTo=Cell,to=3,decision=true],[Add:type=Vertex,to=3,what=0]]"
    );
}

#[test]
fn turning_and_swapping_are_no_threats() {
    for threat in ["(move Set Rotation (to 4) 1)", "(move Swap Pieces 0 4)"] {
        let session = on_cells(&format!(
            r#"(start {{(place "Ball1" 4) (place "Ball2" 0)}})
               (play (or (move Add (piece (id "Disc" Mover)) (to (sites Empty))
                 (then (set Var "a" (if (is Threatened (id "Ball" P1) at:4) 1 0)))) {threat}))"#
        ));
        assert_eq!(
            session.changes(0),
            "[Add:type=Cell,to=1,what=1,decision=true],[SetVar:name=a,value=0]]"
        );
    }
}

/// The component for empty sites is a disc of nobody, and Java finds it before the real one.
#[test]
fn a_neutral_disc_is_not_found_by_name() {
    let session = game(
        "(board (square 3))",
        r#"(piece "Disc" Neutral) (piece "Ball" Each)"#,
        r#"(start (place "Disc0" 4)) (play (move Add (to (sites Empty))
            (then (set Var "a" (where "Disc" Neutral)))))"#,
    );
    assert_eq!(
        session.changes(0),
        "[Add:type=Cell,to=0,what=1,decision=true],[SetVar:name=a,value=-1]]"
    );
}

#[test]
fn a_site_that_a_rule_left_behind_is_there_in_the_next_turn() {
    let session =
        on_cells("(play (or (if (= 3 (to)) (move Pass)) (move Add (to 3 if:(is Empty (to))))))");
    assert_eq!(session.after(&[0, 0]).changes(0), "[Pass:decision=true]]");
}

/// Java works out several consequences that are one move for it as often, but they share what they
/// note down.
#[test]
fn a_consequence_listed_twice_notes_its_last_level() {
    let session = game(
        "(board (square 3))",
        r#"(piece "Disc" Each) (piece "Ball" Each) (piece "Rock" Neutral)"#,
        r#"(start (place Stack items:{"Disc1" "Ball1"} 4))
           (play (move Add (piece "Rock0") (to (sites Empty))
            (then (add (piece {(id "Disc" Mover) (id "Ball" Next)})
             (to (sites {4 5}) (apply (set Counter))) stack:True))))"#,
    );
    let twice = |site: i32, level: i32, what: i32| {
        let one =
            format!("[SetCounter:counter=-1],[Add:type=Cell,to={site},level={level},what={what}]");
        format!("{one},{one}")
    };
    assert_eq!(
        session.changes(0),
        format!(
            "[Add:type=Cell,to=0,level=0,what=5,decision=true],{},{},{},{}]",
            twice(4, 3, 1),
            twice(5, 1, 1),
            twice(4, 5, 4),
            twice(5, 3, 4)
        )
    );
}

/// Java adds the piece to its list once more, and takes only one of the two away when it leaves.
#[test]
fn a_large_piece_that_joins_others_is_listed_twice() {
    let sizes = r#"(then (set Var "a" (count Sites in:(sites Empty))))"#;
    let session = game(
        "(board (square 4))",
        r#"(tile "Bar" Each {F})"#,
        &format!(
            r#"(start {{(place "Bar1" 0 count:2 state:0) (place "Bar1" 8 state:0)
                (place "Bar2" 2 count:2 state:0) (place "Bar2" 10 state:0)}})
               (play (or
                (move (from (sites Occupied by:Mover))
                 (to (sites Occupied by:Mover) if:(!= (from) (to))) {sizes})
                (move (from (sites Occupied by:Mover)) (to (sites Empty)) count:2 {sizes})))"#
        ),
    );
    assert_eq!(
        session.after(&[1, 15, 23, 28, 10, 11]).changes(25),
        "[Move:typeFrom=Cell,from=8,typeTo=Cell,to=9,state=3,decision=true],\
         [SetVar:name=a,value=9]]"
    );
}

/// Hands only have cells, but Java looks for the hand first and at the kind of site later.
#[test]
fn a_hand_is_found_by_the_number_of_its_site() {
    let disc = "[Add:type=Vertex,to=0,what=1,decision=true]";
    let in_hands = r#"(place "Ball" "Hand" count:2 state:1)"#;
    let first = |start: &str, follows: &str| after_a_disc(start, follows).changes(0);
    assert_eq!(
        first(in_hands, "(take Control of:Next by:Mover)"),
        format!(
            "{disc},[Remove:type=Vertex,to=11],\
             [Add:type=Cell,to=11,what=3,count=2,state=1,rotation=0,value=0]]"
        )
    );
    assert_eq!(
        first(
            in_hands,
            r#"(flip (handSite Mover)) (set Var "a" (state Cell at:(handSite Mover)))"#
        ),
        format!("{disc},[SetState:type=Cell,to=9,state=2],[SetVar:name=a,value=1]]")
    );
    let hands = r#"(place "Ball" "Hand" count:2)"#;
    assert_eq!(
        first(hands, r#"(set Count at:(handSite Mover) 3) (set Var "a" (count Cell at:9))"#),
        format!("{disc},[SetCount:type=Cell,to=9,what=3,count=3],[SetVar:name=a,value=2]]")
    );
    assert_eq!(
        first(
            hands,
            r#"(remove Vertex (handSite Mover)) (set Var "a" (count Pieces Mover))
               (take Control of:Mover by:Next)"#
        ),
        format!(
            "{disc},[Remove:type=Cell,to=9],[SetVar:name=a,value=3],\
             [Remove:type=Vertex,to=0],[Add:type=Vertex,to=0,what=2,state=0,rotation=0,value=0],\
             [Remove:type=Vertex,to=9],\
             [Add:type=Cell,to=9,what=4,count=2,state=0,rotation=0,value=0]]"
        )
    );
}

#[test]
fn a_piece_in_a_hand_turns_and_is_hidden_whatever_kind_is_named() {
    let hands = r#"(place "Ball" "Hand" count:2)"#;
    let turning = r#"(set Rotation (to (handSite Mover)) {2 3})
                     (set Var "a" (rotation Cell at:(handSite Mover)))"#;
    let session = after_a_disc(hands, turning).after(&[2, 1]);
    assert!(session.changes(0).ends_with("[SetVar:name=a,value=1]]"));
    let hiding = r#"(set Hidden What Edge at:(handSite Next) to:Mover)
        (set Var "a" (if (is Hidden What Cell at:(handSite Next) to:Mover) 1 0))
        (set Var "b" (if (is Hidden What Edge at:(handSite Next) to:Mover) 1 0))"#;
    let session = after_a_disc(hands, hiding).after(&[2, 1]);
    assert!(session.changes(0).ends_with("[SetVar:name=a,value=1],[SetVar:name=b,value=1]]"));
}

#[test]
fn a_stack_in_a_hand_changes_hands() {
    let stack = r#"(place Stack items:{"Ball1" "Disc1"} (handSite P1))"#;
    assert_eq!(
        after_a_disc(stack, "(take Control of:Mover by:Next)").changes(0),
        "[Add:type=Vertex,to=0,level=0,what=1,decision=true],[Remove:type=Vertex,to=9],\
         [Add:type=Cell,to=9,level=1,what=2,state=0,rotation=0,value=0],[Remove:type=Vertex,to=0],\
         [Add:type=Vertex,to=0,level=0,what=2,state=0,rotation=0,value=0]]"
    );
}

/// The vertex 9 of the board gets a piece, but the move notes the height of the stack in the hand
/// that has the same number.
#[test]
fn a_piece_on_a_vertex_can_get_the_level_of_a_hand() {
    let session = game(
        "(board (square 3)) (hand Each size:2)",
        FLIPPING,
        r#"(start {(place Stack items:{"Disc1" "Ball1"} (handSite P1))
            (place Stack items:{"Disc2" "Ball2"} (handSite P2))})
           (play (move Add (to Vertex (sites {9 10 11})) (then (set Var "a" (last LevelTo)))))"#,
    );
    assert_eq!(session.trial.legal()[0].chosen_levels(), (2, 2));
    assert_eq!(
        session.changes(0),
        "[Add:type=Vertex,to=9,level=0,what=1,decision=true],[SetVar:name=a,value=0]]"
    );
}

#[test]
fn counted_pieces_from_a_hand_do_not_land_on_an_edge() {
    let session = game(
        "(board (square 3)) (hand Each size:3)",
        PIECES,
        r#"(start (place "Disc" "Hand" count:2)) (play (or
            (move Add (to (sites Empty)) (then (and (fromTo (from 9) (to Edge 10) count:1)
             (set Var "a" (count Sites in:(sites Empty Edge))))))
            (move Add (piece (id "Ball" Mover)) (to Edge (sites Empty Edge)))))"#,
    );
    assert_eq!(
        session.after(&[13, 1]).changes(0),
        "[Add:type=Cell,to=0,what=1,decision=true],\
         [Move:typeFrom=Cell,from=9,typeTo=Edge,to=10,count=1],[SetVar:name=a,value=23]]"
    );
}

#[test]
fn starting_sites_keep_their_order_and_repeats() {
    let session = on_cells(
        r#"(start {(set P1 {4 2 4 0}) (set P2 Cell {"C3" "A3"})})
           (play (move Add (to (sites Empty))))"#,
    );
    let on = |(site, what)| {
        format!(
            "[Move:mover=0,from={site},to={site},actions=[Add:type=Cell,to={site},what={what}]]"
        )
    };
    let sites = [(4, 1), (2, 1), (4, 1), (0, 1), (8, 2), (6, 2)];
    assert_eq!(session.setup(), sites.map(on));
}

/// Java draws the first of several counts once for nothing, and then again for every piece.
#[test]
fn starting_counts_can_be_drawn() {
    let session = game(
        "(board (square 3) use:Vertex)",
        PIECES,
        r#"(start {(place Stack "Disc1" (sites {4 1})
              counts:{(value Random (range 1 3)) (value Random (range 1 3))})
             (place Random {"Disc2" "Disc2"})})
           (play (move Add (to (sites Empty))))"#,
    );
    let mut drawn = Drawn([0, 0, 1, 2, 2, 0, 1, 1, 6, 4].into());
    let trial = session.game.start(&mut drawn, &session.budget).unwrap();
    let sites: Vec<i32> = trial.play().moves.iter().map(|m| m.to).collect();
    assert_eq!(sites, [1, 1, 1, 4, 4, 8, 6]);
}

/// Java first tries out nine other moves, on copies that use up the numbers of the preview.
#[test]
fn a_preview_shows_a_later_number_than_the_move_draws() {
    let mut session = on_cells(
        r#"(play (priority {
            (do (move Add (to (sites Empty))
              (then (set Score Mover (value Random (range 1 100)))))
             ifAfterwards:(< 100 (score Mover)))
            (move Pass (then (set Var "a" (value Random (range 1 100)))))}))"#,
    );
    let mut drawn = Drawn([22, 35, 76, 69, 76, 63, 64, 61, 27, 4].into());
    assert!(session.shows(0, &drawn).ends_with("[Pass:decision=true],[SetVar:name=a,value=5]]"));
    let made = session.game.apply(&mut session.trial, 0, &mut drawn, &session.budget).unwrap();
    assert!(write_move(&made).ends_with("[Pass:decision=true],[SetVar:name=a,value=23]]"));
}

/// Java does not see what the level of a piece to remove needs, and this game only asks for a level
/// there. It does work out how many pieces the setup puts together.
#[test]
fn a_game_stores_what_java_sees_that_it_needs() {
    let stacks = |rules: &str| on_cells(rules).game.layout.is_stacking();
    let removing = |level: &str| {
        format!(
            "(play (move Add (to (sites Empty)) (then (forEach Level (last To)
              (remove (last To) level:{level} count:(count Moves))))))"
        )
    };
    assert!(!stacks(&removing("(level)")));
    assert!(stacks(&format!("(start (place Stack \"Disc1\" 0)) {}", removing("0"))));
    let session = game(
        "(board (square 3))",
        PIECES,
        r#"(start {(place "Disc1" 0 count:(+ 1 2)) (place "Disc2" 8 count:(count Players))})
           (play (move (from (sites Occupied by:Mover)) (to (sites Empty)) count:1))"#,
    );
    let state = &session.trial.play().state;
    let counts = [0, 8].map(|site| state.count(SiteType::Cell, site));
    assert_eq!(counts, [3, 2]);
}

/// Java does not count the kind of a single starting site, so that this game only knows cells.
#[test]
fn a_game_on_cells_finds_all_its_pieces_on_cells() {
    let session = on_cells(
        r#"(start {(set P1 Vertex 4) (set P2 Cell 0)})
           (play (move (from (sites Occupied by:Mover)) (to (sites Empty))))"#,
    );
    assert_eq!(session.changes(0), "[Move:typeFrom=Cell,from=4,typeTo=Cell,to=1,decision=true]]");
}

/// The second domino is turned so that it does not fit on the board. Java then takes the first cell
/// for all of its cells, and opens the cells next to that one.
#[test]
fn a_domino_that_does_not_fit_opens_the_first_corner() {
    let session = Session::of(
        r#"(game "Test" (players 2)
         (equipment {(boardless Square 9) (hand Each size:3) (dominoes upTo:1)})
         (rules (start {(place "Domino00" 81) (place "Domino01" 82) (place "Domino11" 84)})
          (play (move (from (forEach (sites Hand Mover) if:(is Occupied (site))))
           (to (sites LineOfPlay)) (then (and {(set State at:(last To) 1)
            (set Var "a" (count Sites in:(sites LineOfPlay)))}))))
          (end (if (and (< 12 (count Moves)) (!= -99 (+ (value Piece at:0) (var "a"))))
           (result Mover Draw)))))"#,
    );
    assert_eq!(
        session.after(&[2, 1]).changes(11),
        "[Move:typeFrom=Cell,from=82,typeTo=Cell,to=79,state=2,decision=true],\
         [SetState:type=Cell,to=79,state=1],[SetVar:name=a,value=24]]"
    );
}

/// The tile in the centre has colour 1 at the north and east, and colour 2 at the south and west.
#[test]
fn tiles_can_be_turned_so_that_their_sides_match() {
    let game = r#"(game "Test" (players 2) (equipment { (board (square 3)) (hand Shared)
   (tile "Bend" numSides:4 { (path from:0 to:1 colour:1) (path from:2 to:3 colour:2) }) })
 (rules (start { (place "Bend" 4) (place "Bend" (handSite Shared)) })
   (play (do (move (from (handSite Shared)) (to (sites Empty) (rotations Orthogonal)) copy:True)
     ifAfterwards:(is SidesMatch)))
   (end (if (is Full) (result Mover Win)))))"#;
    let session = Session::of(game);
    let turns = |cell| -> Vec<_> {
        let there = session.trial.legal().iter().filter(|m| m.to == cell);
        let written = there.map(write_move);
        let turned = |turn: &i32, written: &str| written.ends_with(&format!("rotation={turn}]]"));
        written
            .filter_map(|text| [0, 2, 4, 6].into_iter().find(|turn| turned(turn, &text)))
            .collect()
    };
    assert_eq!(turns(5), [4, 6], "east of the centre");
    assert_eq!(turns(1), [2, 4], "south of the centre");
}
