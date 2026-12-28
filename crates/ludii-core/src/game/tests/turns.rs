//! Turns, phases, results, payoffs and what (no Repeat ...) leaves behind.
//!
//! The expected results come from the same games played in Java.

use super::{First, Session};
use crate::game::Flags;
use crate::play::notation::write_move;

/// Players who put pieces on a row, with these rules for the end.
fn placing(players: usize, start: &str, end: &str) -> Session {
    Session::of(&format!(
        r#"(game "Test" (players {players}) (equipment {{ (board (rectangle 1 12)) (piece "Disc" Each) }})
         (rules {start} (play (move Add (piece (id "Disc" Mover)) (to (sites Empty)))) (end {end})))"#
    ))
}

impl Session {
    /// Makes the first legal move this many times.
    fn go_on(&mut self, moves: usize) -> &mut Self {
        (0..moves).for_each(|_| {
            self.play(0);
        });
        self
    }

    /// The ranks, the winners, the losers and, once it is over, who won in the end.
    fn results(&self) -> String {
        let standing = &self.trial.play().standing;
        let (ranks, winners, losers) = (&standing.ranks[1..], &standing.winners, &standing.losers);
        let outcome = standing.outcome.map_or(String::new(), |o| format!(" -> {}", o.winner));
        format!("{ranks:?} {winners:?} {losers:?}{outcome}")
    }

    fn scores(&self) -> &[i32] {
        &self.trial.play().standing.scores[1..]
    }

    /// The legal moves in Java's notation.
    fn legal(&self) -> Vec<String> {
        self.trial.legal().iter().map(write_move).collect()
    }
}

/// When nobody wins, that takes a place like a player.
#[test]
fn nobody_can_win() {
    let end = "{ (forEach Player if:(and (is Mover Player) (= (count Moves) 1)) (result Prev Win))
        (if (= (count Moves) 3) (result Mover Win)) (if (= (count Moves) 5) (result Mover Win))
        (if (= (count Moves) 6) (result All Draw)) }";
    let mut game = placing(4, "", end);
    assert_eq!(game.go_on(1).results(), "[0.0, 0.0, 0.0, 0.0] [0] []");
    assert_eq!(game.go_on(2).results(), "[0.0, 0.0, 2.0, 0.0] [0, 3] []");
    assert_eq!(game.go_on(2).results(), "[3.0, 0.0, 2.0, 0.0] [0, 3, 1] []");
    assert_eq!(game.go_on(1).results(), "[3.0, 4.5, 2.0, 4.5] [0, 3, 1] [] -> 0");

    let end = "{ (forEach Player if:(= (count Moves) 1) (result Neutral Win))
        (if (= (count Moves) 3) (result P1 Win)) }";
    let mut game = placing(2, "", end);
    assert_eq!(game.go_on(1).results(), "[0.0, 0.0] [0, 0] []");
    // Nobody has the first place, so the game never gets a winner.
    assert_eq!(game.go_on(2).results(), "[3.0, 4.0] [0, 0, 1] [2]");
}

/// The end rules of a track stop once everyone is out of the game.
#[test]
fn every_track_can_decide_a_game() {
    let covered = |players: usize, result: &str| {
        let mut game = Session::of(&format!(
            r#"(game "Tracks" (players {players}) (equipment {{
              (board (rectangle 1 12) {{ (track "A" {{0 1 2}} directed:True)
               (track "B" {{3 4}} P1 directed:True) (track "C" {{5 6 7}} directed:True) }})
              (piece "Disc" Each) }})
             (rules (play (move Add (piece (id "Disc" Mover)) (to (sites Empty))))
              (end (forEach Track if:(all Sites (sites Track) if:(not (is Empty (site)))) {result}))))"#
        ));
        game.play(5).play(4).play(3);
        game
    };
    assert_eq!(covered(2, "(result P1 Win)").results(), "[1.0, 2.0] [1] [2] -> 1");
    let mut game = covered(3, "(result Mover Win)");
    assert_eq!(game.results(), "[0.0, 0.0, 1.0] [3] []");
    assert_eq!(game.play(2).results(), "[2.0, 3.0, 1.0] [3, 1] [2] -> 3");
}

#[test]
fn teams_win_together_and_only_if_there_are_teams() {
    let end =
        "{ (if (= (count Moves) 2) (result Team1 Win)) (if (= (count Moves) 4) (result P2 Win)) }";
    let mut game = placing(3, "", end);
    assert_eq!(game.go_on(3).results(), "[0.0, 0.0, 0.0] [] []");
    assert_eq!(game.go_on(1).results(), "[0.0, 1.0, 0.0] [2] []");

    let teams = "(start { (set Team 1 {P1 P2}) (set Team 2 {P3 P4}) })";
    let mut game = placing(4, teams, "(if (= (count Moves) 2) (result Team2 Win))");
    assert_eq!(game.go_on(2).results(), "[3.0, 3.0, 1.0, 1.0] [3, 4] [] -> 3");

    let teams = "(start { (set Team 1 {P1 P3}) (set Team 2 {P2}) })";
    let end = "{ (if (= (count Moves) 2) { (if (is Even 1) (result P1 Win)) } (result Team1 Win))
        (if (= (count Moves) 2) (result Team2 Win)) }";
    let mut game = placing(3, teams, end);
    assert_eq!(game.go_on(2).results(), "[1.0, 2.0, 1.0] [1, 3, 2] [] -> 1");
}

/// A later rule pays on top of an earlier one and ranks everyone again, but a winner stays a winner.
#[test]
fn payoffs_rank_the_players() {
    let end = "{ (if (= (count Moves) 4) (payoffs { (payoff P1 2.0) (payoff P2 5.0) }))
        (if (= (count Moves) 4) (payoffs { (payoff P3 5.0) (payoff P1 -1.0) })) }";
    let mut game = placing(4, "", end);
    assert_eq!(game.go_on(4).results(), "[4.0, 1.5, 1.5, 3.0] [2] [] -> 0");
    assert_eq!(game.trial.play().standing.payoffs[1..], [-1.0, 5.0, 5.0, 0.0]);

    let end = "(if (= (count Moves) 4) (payoffs
        { (payoff P1 (sin 1.0)) (payoff P2 (toFloat (counter))) (payoff P3 (* 2.0 1.5)) }))";
    let mut game = placing(3, "", end);
    assert_eq!(game.go_on(4).results(), "[3.0, 2.0, 1.0] [3] [] -> 3");
    assert_eq!(game.trial.play().standing.payoffs[1..], [0.8414709568023682, 2.0, 3.0]);
}

/// A player who plays alone wins with anything above 0.
#[test]
fn a_payoff_can_be_lost_alone() {
    let alone = |payoff| {
        let end = format!("(if (= (count Moves) 4) (payoffs {{ (payoff P1 {payoff}) }}))");
        placing(1, "", &end).go_on(4).results()
    };
    assert_eq!(alone("-2.0"), "[0.0] [] [] -> 0");
    assert_eq!(alone("0.25"), "[1.0] [1] [] -> 1");
}

/// Java keeps only the keys without the mover of the position before the first move.
#[test]
fn the_first_position_counts_for_some_repeats() {
    let asks = [
        ("Repeat Positional", 1),
        ("Repeat Situational", 10),
        ("Repeat PositionalInTurn", 100),
        ("Repeat SituationalInTurn", 1000),
        ("Cycle", 10000),
    ];
    let asks = asks.map(|(asked, worth)| format!("(if (is {asked}) (addScore P1 {worth}))"));
    let mut game = Session::of(&format!(
        r#"(game "Keys" (players 2) (equipment {{ (board (rectangle 1 12)) (piece "Disc" Each) }})
         (rules (meta (passEnd NoEnd))
          (play (move Pass (then (and {{ {} (if (is Odd (count Moves)) (moveAgain)) }}))))
          (end (if (= (count Moves) 7) (result Mover Win)))))"#,
        asks.join(" ")
    ));
    let scores: Vec<_> = (0..7).map(|_| game.go_on(1).scores()[0]).collect();
    assert_eq!(scores, [101, 102, 203, 204, 305, 306, 407]);
}

#[test]
fn players_go_through_phases_on_their_own() {
    let mut game = Session::of(
        r#"(game "Next Phase" (players 2) (equipment { (board (rectangle 1 12)) (piece "Disc" Each) })
         (rules (meta (passEnd NoEnd)) phases:{
          (phase "A" (play (move Pass))
           (nextPhase (player (+ 1 (% (count Moves) 2))) (> (count Moves) 1)))
          (phase "B" (play (move Pass (then (addScore Mover 1)))) (nextPhase Mover (= (count Moves) 4)))
          (phase "C" (play (move Pass (then (addScore Mover 10))))) }
          (end (if (= (count Moves) 9) (result Mover Win)))))"#,
    );
    let phases =
        |game: &Session| [1, 2].map(|player| game.trial.play().state.players.phase(player));
    let seen: Vec<_> = (0..4).map(|_| phases(game.go_on(1))).collect();
    assert_eq!(seen, [[0, 0], [1, 0], [1, 1], [1, 2]]);
    assert_eq!(game.go_on(5).scores(), [4, 21]);
}

/// Numbers are written as Java writes them.
#[test]
fn notes_can_say_anything() {
    let notes = |message: &str| {
        let mut game = Session::of(&format!(
            r#"(game "Note" (players 2) (equipment {{ (board (rectangle 1 12)) (piece "Disc" Each) }})
             (rules (play (move Add (piece (id "Disc" Mover)) (to (sites Empty)) (then (note {message} to:All))))
              (end (if (= (count Moves) 3) (result Mover Win)))))"#
        ));
        [5, 4, 3].map(|choice| {
            game.play(choice);
            let memory = &game.trial.play().state.memory;
            let last: Vec<_> = memory.notes().map(|(_, _, text)| text.to_owned()).collect();
            assert_eq!(last[last.len() - 2], last[last.len() - 1]);
            last[last.len() - 1].clone()
        })
    };
    let always = |message, expected: &str| assert_eq!(notes(message), [expected; 3]);
    always("(/ 1.0 3.0)", "0.33333334");
    always("(* 1000.0 123456.0)", "1.23456E8");
    always("(/ 1.0 7000.0)", "1.4285714E-4");
    always("(toFloat 10000000)", "1.0E7");
    always("(toFloat 9999999)", "9999999.0");
    always("(log10 1000.0)", "3.0");
    always("(exp 100.0)", "Infinity");
    always("(max 1 (counter))", "1");
    always("(sites Around 3)", "{2, 4}");
    always("Orthogonal", "[Orthogonal]");
    always("(directions {N SE})", "[N, SE]");
    always("Forward", "[]");
    assert_eq!(notes("(= 1 (counter))"), ["false", "false", "true"]);
    assert_eq!(notes("(sites Occupied by:Mover)"), ["{5}", "{4}", "{3, 5}"]);
    assert_eq!(notes("(range 1 (counter))"), ["[1;-1]", "[1;0]", "[1;1]"]);
}

/// Looking at a move for (no Repeat ...) leaves what it forgot at the front of the list, although
/// nobody had remembered it.
#[test]
fn moves_that_are_tried_out_leave_something_behind() {
    let mut game = Session::of(
        r#"(game "Tried" (players 2) (equipment { (board (rectangle 1 12)) (piece "Disc" Each) })
         (rules (meta (no Repeat Positional))
          (play (move Add (piece (id "Disc" Mover)) (to (sites Empty)) (then (and {
           (remember Value "x" (to)) (forget Value "x" 9) (forget Value 4) (remember Value 3)
           (trigger "Fire" P2) }))))
          (end (if (= (count Moves) 5) (result Mover Win)))))"#,
    );
    let listed = |game: &Session| {
        let memory = &game.trial.play().state.memory;
        (memory.values().to_vec(), memory.named("x").to_vec())
    };
    assert_eq!(listed(&game), (vec![4], vec![9]));
    game.play(5);
    assert_eq!(listed(&game), (vec![4, 3], vec![9, -1]));
    assert!(!game.trial.play().state.players.is_triggered(2));
    game.play(4).play(3).play(2).play(5);
    assert_eq!(listed(&game), (vec![3; 5], vec![-1; 5]));
    assert!(game.trial.play().state.players.is_triggered(2));
}

/// Taking a move back forgets the variables that it sets, if they were -1 before.
#[test]
fn a_variable_of_minus_one_is_gone_once_a_move_that_sets_it_is_tried_out() {
    let mut game = Session::of(
        r#"(game "Tried" (players 2) (equipment { (board (rectangle 1 4)) (piece "Ball" Each) })
         (rules (meta (no Repeat))
          (play (move Add (to (sites Empty)) (then (set Var "kept" -1))))
          (end (if (>= (count Turns) 4) (result Mover Loss)))))"#,
    );
    let names = |game: &Session| {
        let memory = &game.trial.play().state.memory;
        memory.named_values().map(|(name, _)| name.to_owned()).collect::<Vec<_>>()
    };
    game.play(1).play(0).play(1);
    assert!(names(&game).is_empty());
    // Nothing is tried out any more once the game is over.
    game.play(0);
    assert_eq!(names(&game), ["kept"]);
}

/// The first change of places is the player's choice, and the second change follows from it.
#[test]
fn players_change_places() {
    let mut game = Session::of(
        r#"(game "Swapped" (players 3) (equipment { (board (rectangle 1 12)) (piece "Disc" Each) })
         (rules (play (or (move Pass) (move Swap Players (mover) P3)))
          (end (if (= (count Moves) 6) (result Mover Win)))))"#,
    );
    let swap =
        "[Move:mover=1,actions=[Swap:player1=1,player2=3,decision=true],[SetNextPlayer:player=1]]";
    assert_eq!(game.legal(), ["[Move:mover=1,actions=[Pass:decision=true]]", swap]);
    let agents = |game: &Session| {
        let players = &game.trial.play().state.players;
        [1, 2, 3].map(|player| players.agent(player))
    };
    assert_eq!((game.mover(), agents(&game)), (1, [Some(1), Some(2), Some(3)]));
    game.play(1);
    assert_eq!((game.mover(), agents(&game)), (1, [Some(3), Some(2), Some(1)]));
}

/// What a try leaves behind changes the order of the votes and proposals: Java takes the first equal
/// one back.
#[test]
fn votes_that_are_tried_out_change_their_order() {
    let mut game = Session::of(
        r#"(game "Votes" (players 5) (equipment { (board (rectangle 1 12)) (piece "Disc" Each)
           (regions "Yes" {0}) (regions "No" {0}) })
         (rules (meta (no Repeat Positional))
          (play (move Add (piece (id "Disc" Mover)) (to (sites Empty)) (then (and {
            (if (= (count Moves) 2) (vote "Yes")) (if (= (count Moves) 3) (vote "No"))
            (if (= (count Moves) 4) (vote "Yes")) (if (= (count Moves) 2) (propose "Yes"))
            (if (= (count Moves) 3) (propose "No")) (if (= (count Moves) 4) (propose "Yes"))
            (if (= (count Moves) 5) (vote "No")) (if (= (count Moves) 6) (vote "No"))
            (if (= (count Moves) 6) (propose "No")) }))))
          (end (if (= (count Moves) 8) (result Mover Win)))))"#,
    );
    let mut said = |moves| {
        let memory = &game.go_on(moves).trial.play().state.memory;
        (memory.votes.clone(), memory.propositions.clone())
    };
    assert_eq!(said(2), (vec![0], vec![0]));
    assert_eq!(said(1), (vec![1, 0], vec![1, 0]));
    assert_eq!(said(1), (vec![0, 0, 1], vec![1, 0, 0]));
    assert_eq!(said(1), (vec![0, 0, 1, 1], vec![1, 0, 0]));
    assert_eq!(said(1), (vec![], vec![1]));
}

/// The move of everyone is a pass only if the first player passes and nobody else chooses a site.
#[test]
fn one_player_who_passes_does_not_pass_for_everyone() {
    let mut game = Session::of(
        r#"(game "Together" (players 2) (mode Simultaneous)
         (equipment { (board (rectangle 1 12)) (piece "Disc" Each) })
         (rules (play (or (if (is Even (count Moves)) (move Select (from 0) P1))
           (move Select (from 1) P2
             (then (if (was Pass) (addScore P2 1) (addScore P2 10)) applyAfterAllMoves:True))))
          (end (if (= (count Moves) 4) (byScore)))))"#,
    );
    for score in [10, 20, 30, 40] {
        let made = game.game.apply_together(&mut game.trial, &[0, 1], &mut First, &game.budget);
        made.expect("legal moves");
        assert_eq!(game.scores(), [0, score]);
    }
    assert_eq!(game.results(), "[2.0, 1.0] [2] [] -> 2");
}

/// One player makes one move after the other, whatever the mode says.
#[test]
fn a_mode_means_nothing_to_a_single_player() {
    for mode in ["Simultaneous", "Simulation"] {
        let mut game = Session::of(&format!(
            r#"(game "Alone" (players 1) (mode {mode})
             (equipment {{ (board (rectangle 1 12)) (piece "Disc" Each) }})
             (rules (play (move Add (piece (id "Disc" Mover)) (to (sites Empty))))
              (end (if (= (count Moves) 4) (result Mover Win)))))"#
        ));
        assert_eq!(game.go_on(4).results(), "[1.0] [1] [] -> 1");
        assert!(!game.game.flags.has(Flags::SIMULTANEOUS));
    }
}

/// Java numbers the texts of votes and proposals as it meets them: first those of the end, and there
/// a condition before the cases under it.
#[test]
fn a_condition_numbers_votes_before_its_cases() {
    let end =
        r#"(if (is Proposed "End") (if (is Proposed "Go On") (result All Win)) (result P2 Loss))"#;
    let game = Session::of(&format!(
        r#"(game "Test" (players 2) (equipment {{ (board (rectangle 1 12)) (piece "Disc" Each)
           (regions "End" {{0}}) (regions "Go On" {{0}}) }})
         (rules (play (move Vote "Go On")) (end {end})))"#
    ));
    assert_eq!(game.legal(), ["[Move:mover=1,actions=[Vote:vote=Go On,voteInt=1,decision=true]]"]);
}

/// How many moves of a player who may take the last piece are left if nobody stored a position. In
/// Java an empty flat board differs from no position at all, but an empty board for stacks does not.
#[test]
fn a_board_can_be_emptied_if_no_position_is_stored() {
    let moves = |stacks: &str| {
        let mut game = Session::of(&format!(
            r#"(game "Test" (players 2) (equipment {{ (board (square 2)) (piece "Disc" Each) }})
             (rules (play (or {{ {stacks} (move Add (piece (id "Disc" Mover)) (to (sites Empty)))
               (avoidStoredState (move Remove (sites Occupied by:All))) }}))
              (end (if (= (count Moves) 12) (result P1 Win)))))"#
        ));
        let legal = game.go_on(1).legal();
        legal.iter().filter(|m| m.contains("[Remove:")).count()
    };
    assert_eq!(moves(""), 1);
    let stack = r#"(move Add (piece (id "Disc" Mover)) (to (sites Occupied by:Next)) stack:True)"#;
    assert_eq!(moves(stack), 0);
}

/// Nobody is to move in a game that runs by itself, even if it has players.
#[test]
fn a_simulation_can_have_players() {
    let game = Session::of(
        r#"(game "Test" (players 3) (mode Simulation)
         (equipment { (board (rectangle 1 12)) (piece "Disc" Each) })
         (rules (play (move Add (piece (id "Disc" Mover)) (to (sites Empty))))
          (end (if (no Moves Next) (result Mover Win)))))"#,
    );
    assert_eq!((game.mover(), game.legal().len()), (0, 0));
}
