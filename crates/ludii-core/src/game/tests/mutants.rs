//! Shipped games with something changed. What is expected comes from live Java, by `tools/oracle/random_games mutants`.

use super::{First, Session, compile};
use crate::budget::{Budget, CancelFlag};
use crate::equipment::Equipment;
use crate::error::{Error, ErrorKind};
use crate::game::Game;
use crate::language::match_game;
use crate::site::SiteType;
use crate::state::Secret;

/// An end that never comes.
const NO_END: &str = "(if false (result Mover Win))";

/// The flags of a game, as Java names them.
fn flags(text: &str) -> String {
    let names: Vec<&str> = Session::of(text).game.flags.names().collect();
    names.join(" ")
}

/// Why a game cannot be started.
fn refusal(text: &str) -> Error {
    let budget = Budget::unlimited();
    let call = match_game(text, &budget).unwrap_or_else(|problem| panic!("{text}: {problem:?}"));
    let start = || {
        let equipment = Equipment::build(&call, &budget)?.into();
        Game::compile(&call, equipment, &|_| None, &mut First, &budget)?.start(&mut First, &budget)
    };
    start().map(drop).expect_err("a game that does not start")
}

/// The scores after moves to these sites, one after the other.
fn scores(text: &str, sites: &[i32]) -> Vec<i32> {
    let mut session = Session::of(text);
    for site in sites {
        let choice = session.targets().iter().position(|target| target == site);
        session.play(choice.unwrap_or_else(|| panic!("no move to {site}")));
    }
    session.trial.play().standing.scores[1..].to_vec()
}

/// A game for two on a row of cells, with a rule for its one kind of piece.
fn piece_with(rule: &str) -> String {
    format!(
        "(game \"Test\" (players 2) (equipment {{(board (rectangle 1 5)) (piece \"Disc\" Each {rule})}})
         (rules (start (place \"Disc1\" 0)) (play (forEach Piece)) (end {NO_END})))"
    )
}

/// A game for two on a row of cells, with these rules.
fn with_rules(rules: &str) -> String {
    format!(
        "(game \"Test\" (players 2) (equipment {{(board (rectangle 1 5)) (piece \"Disc\" Each)}})
         (rules {rules} (end {NO_END})))"
    )
}

/// A game for two on the vertices of a small board, with these rules.
fn on_vertices(rules: &str) -> String {
    format!(
        "(game \"Test\" (players 2) (equipment {{(board (square 3) use:Vertex) (piece \"Disc\" Each)}})
         (rules {rules} (end {NO_END})))"
    )
}

/// Java's stack overflows when it compiles the first game, and when it makes a move in the second.
#[test]
fn rules_that_lead_back_to_themselves_are_refused() {
    let text = piece_with("(or (move Step (to if:(is Empty (to)))) (forEach Piece))");
    assert!(refusal(&text).message().contains("every piece"));
    let text =
        piece_with("(move Step All (to if:true) (then (do (moveAgain) next:(forEach Piece))))");
    assert!(refusal(&text).message().contains("every piece"));
    let text = piece_with("(or (forEach Piece) (move Pass))")
        .replace("(play (forEach Piece))", "(play (move Pass))");
    assert!(refusal(&text).message().contains("every piece"));
}

/// Java works on each of these without end.
#[test]
fn rules_that_look_ahead_without_end_are_refused() {
    let turns = "(max Moves (move Add (to (sites Board)) (then (moveAgain))))";
    let refusal_of = |rules: &str| refusal(&with_rules(rules)).message().to_owned();
    assert!(refusal_of(&format!("(play {turns})")).contains("look ahead without end"));
    for forced in [
        "(move Add (to (sites Empty) if:(= 0 (to))) (then (remove (last To))))",
        "(move Add (piece (id \"Disc\" Next)) (to (sites Empty) if:(is Even (to)))
           (then (remove (sites Occupied by:Next) at:EndOfTurn)))",
    ] {
        let refused = refusal_of(&format!("(meta (automove)) (play {forced})"));
        assert!(refused.contains("more forced moves without end"));
    }
}

/// Java crashes at the first of these when it compiles the game, or before the first move.
#[test]
fn rules_without_a_needed_part_are_refused() {
    let playing = |test: &str| with_rules(&format!("(play (if {test} (move Pass)))"));
    let refused = |text: &str, why: &str| {
        let refusal = refusal(text);
        assert!(refusal.message().contains(why), "{text}: {refusal}");
    };
    for test in ["(is Odd)", "(is Even)", "(is Visited)", "(is AnyDie)"] {
        refused(&playing(test), "needs the argument 'value'");
    }
    refused(&with_rules("(play (move Propose))"), "needs the argument 'message'");
    refused(&with_rules("(play (forEach Direction (to if:true)))"), "needs the argument 'moves'");
}

/// Java crashes too, on both the board and the sites of the hands.
#[test]
fn a_setup_past_the_last_site_is_refused() {
    let text = with_rules("(start (place \"Disc1\" {4 5})) (play (move Pass))");
    assert!(refusal(&text).message().contains("site 5"));
}

/// Java copies the first move of a step without what follows it.
#[test]
fn a_step_without_players_drops_what_follows_a_move() {
    let mut session = Session::of(
        "(game \"Test\" (players 0) (equipment {(board (rectangle 1 3)) (piece \"Ball\" Neutral)})
         (rules (play (move Add (piece \"Ball0\") (to (sites Empty)) (then (remove (last To)))))
          (end (if false (result P1 Win)))))",
    );
    session.play(0);
    assert_eq!(session.board(), [1, 1, 1]);
}

/// Where the first move of a turn began, which is nowhere at the start of the next one.
#[test]
fn a_turn_remembers_where_it_began() {
    let mut session = Session::of(&with_rules(
        "(start {(place \"Disc1\" 1) (place \"Disc2\" 4)})
         (play (forEach Piece (move Step (to if:(is Empty (to)))
            (then (and (set Var \"from\" (+ 10 (from at:StartOfTurn))) (if (= (last From) 1) (moveAgain)))))))",
    ));
    let mut remembered = vec![];
    for choice in [1, 0, 0] {
        session.play(choice);
        remembered.push(session.trial.play().state.memory.named_value("from"));
    }
    assert_eq!(remembered, [11, 11, 14]);
}

/// Java places the pieces of the setup while it looks for the flags, but does not look into a loop over
/// numbers.
#[test]
fn a_setup_tells_what_sites_keep() {
    for (setup, expected) in [
        ("(place \"Disc1\" 0 count:2 state:3)", "SiteState Count Cell"),
        ("(place \"Disc1\" 0 state:(count Moves))", "SiteState Cell"),
        ("(place \"Disc1\" 0 state:(last To))", "Cell"),
        ("(place Stack \"Disc1\" 0 count:2 value:3)", "Stacking Cell Value"),
        ("(forEach Player (place \"Disc1\" 0 state:3))", "SiteState Cell"),
        ("(forEach Site (sites Board) (place \"Disc1\" (site) count:2))", "Count Cell"),
        ("(forEach Value min:1 max:2 (place \"Disc1\" (value) state:3))", "Cell"),
    ] {
        let text = with_rules(&format!("(start {setup}) (play (move Pass))"));
        assert_eq!(flags(&text), expected, "{setup}");
    }
}

/// Some rules pass on the flags of what is inside them, and some forget them.
#[test]
fn rules_tell_what_sites_keep() {
    let slide = |range: &str| format!("(play (move Slide (from) (between {range}) (to)))");
    for (rules, expected) in [
        (slide("(range (size Stack at:0) 2)"), "UsesFromPositions Graph Vertex"),
        (slide("(range (size Stack at:0))"), "UsesFromPositions Stacking Graph Vertex"),
        (slide("(range 1 (size Stack at:0))"), "UsesFromPositions Stacking Graph Vertex"),
        ("(play (move Add (to (sites LineOfSight Edge at:0))))".into(), "Graph Vertex"),
        (
            "(play (if (> 1 (cost at:0)) (move Pass) (move Add (to (sites Empty)))))".into(),
            "Graph Vertex Cell",
        ),
        (
            "(start (set Cost 3 Edge at:(state at:1))) (play (move Pass))".into(),
            "Graph Vertex Edge",
        ),
        (
            "(start (set Score Each (rotation at:0))) (play (move Pass))".into(),
            "Score Graph Vertex",
        ),
    ] {
        assert_eq!(flags(&on_vertices(&rules)), expected, "{rules}");
    }
}

/// A rule that asks every piece needs what the rules of the pieces need, unless it brings its own.
#[test]
fn rules_of_pieces_count_only_when_they_are_asked() {
    let game = |play: &str| {
        format!(
            "(game \"Test\" (players 2) (equipment {{(board (square 3) use:Vertex)
              (piece \"Disc\" Each (move Step (to if:(= 0 (state at:(to))))))}})
             (rules (play {play}) (end {NO_END})))"
        )
    };
    let asked = flags(&game("(forEach Piece)"));
    assert_eq!(asked, "UsesFromPositions SiteState Graph Vertex");
    let own = flags(&game("(forEach Piece (move Step (to if:(is Empty (to)))))"));
    assert_eq!(own, "UsesFromPositions Graph Vertex");
}

/// Java works out these numbers when it compiles the game, before there is a position to ask.
#[test]
fn a_setup_cannot_look_at_the_position() {
    for look in [
        "state:(mover)",
        "value:(if (is Empty 0) 1 2)",
        "value:(count Sites in:(sites Around 4))",
        "value:(handSite Mover)",
        "count:(count Pieces P1)",
    ] {
        let text = with_rules(&format!("(start (place \"Disc1\" 0 {look})) (play (move Pass))"));
        let refusal = refusal(&text);
        assert!(refusal.message().contains("has to be known before the game begins"), "{look}");
    }
}

/// Java's `Count` and `Sites` drop some of their arguments, so what those need does not count.
#[test]
fn arguments_that_java_drops_ask_for_nothing() {
    for (ignoring, expected) in [
        ("(count Cell at:0 what:(what at:0 level:(level)))", "Count Graph Vertex Cell"),
        ("(count Sites in:(sites Board) what:(state at:0))", "Graph Vertex"),
        ("(count Pips in:(sites {(state at:0)}))", "Stochastic Graph Vertex"),
        ("(count Vertices Cell)", "Graph Vertex"),
        ("(count Cells Edge)", "Graph Vertex Cell"),
    ] {
        let rules =
            format!("(play (if (< 0 {ignoring}) (move Pass) (move Add (to (sites Empty)))))");
        assert_eq!(flags(&on_vertices(&rules)), expected, "{ignoring}");
    }
    let level = "(play (move Pass (then (set Count at:0 level:(state at:0) 1))))";
    assert_eq!(flags(&on_vertices(level)), "Graph Vertex");
}

/// Whether there are dominoes goes by the names of the pieces, but only real ones leave the pile.
#[test]
fn pieces_called_domino_stay_in_the_pile() {
    let mut session = Session::of(
        "(game \"Test\" (players 2)
          (equipment {(board (rectangle 1 5)) (piece \"Disc\" Each) (piece \"Domino\" Neutral)})
          (rules (play (move Add (to (sites Empty)) (then (set Var \"Disc\" (count Pieces \"Bag\")))))
           (end (if false (result Mover Win)))))",
    );
    session.play(0);
    assert_eq!(session.trial.play().state.memory.named_value("Disc"), 3);
}

/// Java finds the container of a hidden site by its number alone.
#[test]
fn sites_of_a_hand_are_hidden_whatever_their_kind() {
    let session = Session::of(
        "(game \"Test\" (players 2)
          (equipment {(board (square 3) use:Vertex) (piece \"Disc\" Each) (hand Each size:2)})
          (rules (start (set Hidden (sites Hand P1) to:P2)) (play (move Pass))
           (end (if false (result Mover Win)))))",
    );
    let hidden = |container: usize| {
        let container = session.trial.play().state.container(container).expect("a container");
        (0..13).filter(|&site| container.is_hidden(None, site, 0, 2, Secret::All)).count()
    };
    assert_eq!([hidden(0), hidden(1), hidden(2)], [0, 2, 0]);
}

/// Every word for the regions of a board can be connected or cut off. Java's scores say how often
/// each player did it.
#[test]
fn every_kind_of_region_can_be_connected() {
    let table = [
        ("(is Connected Rows)", [1, 1]),
        ("(is Connected 2 Rows)", [4, 6]),
        ("(is Connected Columns)", [0, 1]),
        ("(is Connected 2 Columns)", [5, 6]),
        ("(is Connected AllDirections)", [1, 4]),
        ("(is Connected Layers)", [7, 7]),
        ("(is Connected 2 Layers)", [0, 0]),
        ("(is Blocked 2 Layers)", [7, 7]),
        ("(is Connected Diagonals)", [0, 0]),
        ("(is Connected SubGrids)", [1, 2]),
        ("(is Connected 2 SubGrids)", [5, 6]),
        ("(is Blocked Regions)", [5, 7]),
        ("(is Connected 2 Vertices)", [7, 7]),
        ("(is Connected 2 Corners)", [0, 1]),
        ("(is Blocked Corners)", [3, 0]),
        ("(is Connected 2 Sides)", [2, 4]),
        ("(is Connected 2 SidesNoCorners)", [2, 0]),
        ("(is Blocked SidesNoCorners)", [4, 4]),
        ("(is Connected AllSites)", [7, 7]),
        ("(is Blocked 2 AllSites)", [7, 7]),
        ("(is Blocked Touching)", [5, 7]),
    ];
    for (test, expected) in table {
        let text = format!(
            "(game \"Test\" (players 2) (equipment {{(board (square 4)) (piece \"Disc\" Each)}})
              (rules (play (move Add (to (sites Empty)) (then (if {test} (addScore Mover 1)))))
               (end {NO_END})))"
        );
        let sites = [1, 7, 6, 10, 13, 11, 14, 15, 2, 9, 4, 5, 8, 0];
        assert_eq!(scores(&text, &sites), expected, "{test}");
    }
}

/// A side without a player or a direction has no sites. The kind of a player's sites and what some
/// counts look for make no difference.
#[test]
fn arguments_that_java_drops_change_nothing() {
    let table = [
        ("(count Sites in:(sites Side))", [0, 0]),
        ("(count Sites in:(sites Mover Vertex \"Home\"))", [6, 6]),
        ("(count Orthogonal at:(last To) who:P1)", [7, 10]),
        ("(count Orthogonal \"Home\" what:1)", [7, 10]),
        ("(count Orthogonal in:(sites Top) whats:{1 2})", [6, 6]),
        ("(count at:(last To) who:P2)", [3, 3]),
        ("(count Pips Edge)", [0, 0]),
    ];
    for (number, expected) in table {
        let text = format!(
            "(game \"Test\" (players 2)
              (equipment {{(board (square 3)) (piece \"Disc\" Each)
               (regions \"Home\" P1 (sites {{0 1}})) (regions \"Home\" P2 (sites {{2 3}}))}})
              (rules (start (place \"Disc1\" (sites Bottom)))
               (play (move Add (to (sites Empty)) (then (addScore Mover {number}))))
               (end {NO_END})))"
        );
        assert_eq!(scores(&text, &[8, 4, 5, 7, 6, 3]), expected, "{number}");
    }
}

/// Java writes a level as the author gave it, and rules can ask for it.
#[test]
fn a_level_below_the_ground_stays_as_given() {
    let mut session = Session::of(
        "(game \"Test\" (players 2) (equipment {(board (rectangle 1 5)) (piece \"Disc\" Each)})
          (rules (start (place \"Disc1\" 0))
           (play (move Select (from (sites Occupied by:P1)) (to (sites Empty) level:End)
            (then (addScore P1 (last LevelTo)))))
           (end (if false (result Mover Win)))))",
    );
    session.play(0);
    assert_eq!(session.trial.play().standing.scores[1], -2);
}

/// Java counts every site of the board for a set of sites, and each site of a list for itself. A list of
/// coordinates counts as one place.
#[test]
fn a_setup_tells_how_many_pieces_it_brings() {
    for (setup, expected) in [
        ("(place \"Disc1\" {0 1 2 4} counts:{3})", 12),
        ("(place \"Disc1\" {\"A1\" \"B1\" \"C1\" \"D1\"} counts:{3})", 5),
        ("(place \"Disc1\" (sites Bottom) counts:{3})", 15),
        ("{(place \"Disc1\" (sites Bottom)) (set P2 {\"A1\" \"B1\"})}", 6),
        ("{(place \"Disc1\" (sites Bottom)) (set P2 {0 1})}", 7),
    ] {
        let game = compile(&with_rules(&format!("(start {setup}) (play (move Pass))")));
        assert_eq!(game.layout.features().max_count, expected, "{setup}");
    }
}

/// Java looks at the counts only if all pieces are the same.
#[test]
fn a_mixed_stack_holds_one_of_each_piece() {
    let setup = "(start (place Stack items:{\"Disc1\" \"Disc2\"} 0 counts:{3 1}))";
    let session = Session::of(&with_rules(&format!("{setup} (play (move Pass))")));
    assert_eq!(session.trial.play().state.stack_size(SiteType::Cell, 0), 2);
}

/// Java takes the sites of one piece only, and does not look at the other arguments then.
#[test]
fn a_list_of_pieces_has_no_start_sites() {
    for (piece, sites) in [("\"Disc1\"", 2), ("{\"Disc1\" \"Disc2\"}", 0), ("{1 2}", 0)] {
        let session = Session::of(&with_rules(&format!(
            "(start (place \"Disc1\" {{0 1}}))
             (play (or (move Pass) (move Remove (sites Start (piece {piece})))))"
        )));
        assert_eq!(session.targets().len(), 1 + sites, "{piece}");
    }
    let given = "(play (move Remove (sites Start (piece \"Disc1\" state:(state at:0)))))";
    assert_eq!(flags(&with_rules(given)), "Cell");
}

#[test]
fn the_values_of_a_puzzle_can_depend_on_the_board() {
    let game = |highest: &str| {
        format!(
            "(game \"Test\" (players 1)
              (equipment {{(board (square 3) (values Cell (range 1 {highest})))}})
              (rules (play (satisfy (all Different except:0)))
               (end (if (is Solved) (result P1 Win)))))"
        )
    };
    for (highest, expected) in [("3", 3), ("(count Rows)", 3), ("(count Cells)", 9)] {
        let features = compile(&game(highest)).layout.features().clone();
        assert_eq!(features.ranges.cell, (1, expected), "{highest}");
    }
    assert!(refusal(&game("(count Moves)")).message().contains("plain numbers"));
}

/// Java leaves the mover out.
#[test]
fn a_roll_is_the_move_of_nobody() {
    let session = Session::of(
        "(game \"Test\" (players 2)
          (equipment {(board (square 3)) (piece \"Disc\" Each) (dice num:2)})
          (rules (play (or (roll) (move Pass))) (end (if false (result Mover Win)))))",
    );
    let movers: Vec<i32> = session.trial.legal().iter().map(|m| m.mover).collect();
    assert_eq!(movers, [0, 1]);
}

/// Java does not get through either game: the first has too many turns, the second goes in circles.
#[test]
fn a_turn_that_never_ends_is_given_up() {
    let start = |then: &str, work: u64| {
        let text = format!(
            "(game \"Test\" (players 1) (equipment {{(board (square 6)) (piece \"Disc\" Each)}})
              (rules (play (max Moves (move Add (to (sites Empty)) {then}))) (end {NO_END})))"
        );
        let budget = Budget::new(work, CancelFlag::new());
        compile(&text).start(&mut First, &budget).map(drop).unwrap_err()
    };
    assert_eq!(start("", 100_000).kind(), &ErrorKind::TooMuchWork);
    let circle = start("(then (remove (last To)))", u64::MAX);
    assert!(circle.message().contains("without end"), "{circle}");
}
