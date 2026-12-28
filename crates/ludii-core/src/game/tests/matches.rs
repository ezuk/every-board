//! Matches of several rounds. The choices and the standings are those of matches played in Java.

use super::{First, compile};
use crate::budget::Budget;
use crate::game::{Match, MatchTrial};
use crate::language::match_game;

const FOR_TWO: &str = r#"(game "Tic-Tac-Toe" (players 2)
 (equipment { (board (square 3)) (piece "Disc" P1) (piece "Cross" P2) })
 (rules (play (move Add (to (sites Empty)))) (end (if (is Line 3) (result Mover Win)))))"#;

const FOR_THREE: &str = r#"(game "Tic-Tac-Mo" (players 3)
 (equipment { (board (rectangle 3 5)) (piece "Disc" P1) (piece "Cross" P2) (piece "Y" P3) })
 (rules (play (move Add (to (sites Empty)))) (end (if (is Line 3) (result Mover Win)))))"#;

/// Two rounds for two players: a draw, and a win for the first.
const TWO_ROUNDS: [usize; 18] = [2, 1, 5, 5, 0, 2, 0, 1, 0, 0, 0, 0, 4, 7, 4, 1, 2, 0];

/// Two rounds for three players, which start with a win for the second and one for the first.
const THREE_PLAYERS: [usize; 32] = [
    8, 5, 4, 11, 3, 6, 0, 5, 0, 3, 2, 2, 1, 1, 0, 0, //
    12, 11, 0, 7, 8, 0, 8, 3, 3, 3, 1, 1, 2, 1, 0, 0,
];

/// Plays a match and tells how it stands after each round: the scores, the ranks, the
/// winners and losers so far and, once it is over, who won in the end.
fn standings(text: &str, choices: &[usize]) -> Vec<String> {
    play(text, choices).0
}

/// Plays a match. Returns how it stands after each round, and what it has come to.
fn play(text: &str, choices: &[usize]) -> (Vec<String>, MatchTrial) {
    let budget = Budget::unlimited();
    let call = match_game(text, &budget).unwrap_or_else(|problem| panic!("{problem:?}"));
    let round = |name: &str| compile(if name == "Tic-Tac-Toe" { FOR_TWO } else { FOR_THREE });
    let rounds = Match::round_names(&call).iter().map(|name| round(&name.game)).collect();
    let game = Match::compile(&call, rounds, &|_| None).expect("a match that compiles");
    let mut trial = game.start(&mut First, &budget).expect("a match that starts");
    let mut standings = vec![];
    for &choice in choices {
        let ends_round = trial.play().standing.outcome.is_some();
        game.apply(&mut trial, choice, &mut First, &budget).expect("a legal move");
        if ends_round {
            let standing = trial.standing();
            let (scores, ranks) = (&standing.scores[1..], &standing.ranks[1..]);
            let outcome = standing.outcome.map(|outcome| outcome.winner);
            let outcome = outcome.map_or(String::new(), |winner| format!(" -> {winner}"));
            let (winners, losers) = (&standing.winners, &standing.losers);
            standings.push(format!("{scores:?} {ranks:?} {winners:?} {losers:?}{outcome}"));
        }
    }
    assert_eq!(trial.is_over(), trial.standing().outcome.is_some());
    (standings, trial)
}

/// Whoever loses the match is not the next player of its last round any more.
#[test]
fn losing_a_match_changes_whose_turn_is_next() {
    let game = r#"(match "Lost" (players 2) (games (subgame "Tic-Tac-Toe"))
     (end (forEach NonMover if:(>= (score Player) 1) (result Player Loss))))"#;
    let (standings, trial) = play(game, &TWO_ROUNDS[..12]);
    assert_eq!(standings, ["[1, 1] [1.0, 2.0] [1] [2] -> 1"]);
    let turn = &trial.play().state.turn;
    assert_eq!((turn.mover, turn.next), (1, 1));
}

/// Java does nothing about a loss, and a draw ranks everyone but leaves them in the match.
#[test]
fn a_match_can_be_drawn() {
    let game = r#"(match "All Results" (players 2)
     (games { (subgame "Tic-Tac-Toe" result:3) (subgame "Tic-Tac-Toe" next:0) })
     (end { (if (= (count Trials) 1) (result P1 Loss)) (if (= (count Trials) 2) (result P2 Draw))
            (if (= (count Trials) 3) (result P1 Win)) }))"#;
    let expected = ["[1, 1] [0.0, 0.0] [] []", "[2, 1] [1.5, 1.5] [] [] -> 0"];
    assert_eq!(standings(game, &TWO_ROUNDS), expected);
}

/// Whoever wins at the same time shares the place, and Java names the first of them.
#[test]
fn several_can_win_a_match_together() {
    let game = r#"(match "Won Late" (players 2) (games (subgame "Tic-Tac-Toe"))
     (end { (if (= (count Trials) 2) (result P1 Win)) (if (= (count Trials) 2) (result P2 Win)) }))"#;
    let expected = ["[1, 1] [0.0, 0.0] [] []", "[2, 1] [1.0, 1.0] [1, 2] [] -> 1"];
    assert_eq!(standings(game, &TWO_ROUNDS), expected);
}

/// The others share the last place, even next to a winner whom two rules name.
#[test]
fn the_losers_of_a_match_share_the_last_place() {
    let game = r#"(match "Third Place" (players 3) (games (subgame "Tic-Tac-Mo"))
     (end { (if (= (count Trials) 2) (result P2 Win)) (if (= (count Trials) 2) (result P2 Win)) }))"#;
    let expected = ["[1, 1, 0] [0.0, 0.0, 0.0] [] []", "[2, 1, 1] [3.0, 1.0, 3.0] [2] [] -> 2"];
    assert_eq!(standings(game, &THREE_PLAYERS), expected);
}

/// `result:` is what a win counts, and every winner of a round gets it.
#[test]
fn scores_can_decide_a_match() {
    let game = |ends| {
        format!(
            r#"(match "By Score" (players 3) (games (subgame "Tic-Tac-Mo" result:2))
             (end (if (= (count Trials) 2) {ends})))"#
        )
    };
    let first = "[2, 2, 0] [0.0, 0.0, 0.0] [] []";
    let by_score = standings(&game("(byScore)"), &THREE_PLAYERS);
    assert_eq!(by_score, [first, "[4, 2, 2] [1.0, 2.5, 2.5] [1] [] -> 1"]);
    let tied = standings(&game("(result Mover Tie)"), &THREE_PLAYERS);
    assert_eq!(tied, [first, "[4, 2, 2] [0.0, 0.0, 0.0] [] [] -> 4"]);
}

/// The rules of a match count the moves of all its rounds, and those of a round only its own.
#[test]
fn moves_count_for_a_round_or_for_the_whole_match() {
    let game = r#"(match "Counted" (players 2) (games (subgame "Tic-Tac-Toe" result:(count Moves)))
     (end (if (= (count Trials) 2) (byScore { (score P1 (count Moves)) }))))"#;
    let expected = ["[1, 1] [0.0, 0.0] [] []", "[18, 1] [1.0, 2.0] [1] [] -> 1"];
    assert_eq!(standings(game, &TWO_ROUNDS), expected);

    let game = r#"(match "Counted" (players 2) (games (subgame "Tic-Tac-Toe" result:(count Moves)))
     (end (if (and (= (count Trials) 2) (is Even (count Moves))) (result P1 Win))))"#;
    let expected = ["[1, 1] [0.0, 0.0] [] []", "[7, 1] [1.0, 2.0] [1] [] -> 1"];
    assert_eq!(standings(game, &TWO_ROUNDS), expected);
}

/// Rules can look at a score in the match, for each player, and choose the next round.
#[test]
fn the_first_with_enough_points_wins() {
    let game = r#"(match "First Of Two" (players 2)
     (games { (subgame "Tic-Tac-Toe" next:1) (subgame "Tic-Tac-Toe" next:1) })
     (end (forEach Player if:(>= (matchScore Player) 4) (result Player Win))))"#;
    let more = [1, 3, 2, 4, 0, 3, 1, 1, 0, 3, 1, 5, 2, 4, 2, 0, 0, 0, 0, 6, 0, 6, 5, 1, 1, 1, 0];
    let expected = [
        "[1, 1] [0.0, 0.0] [] []",
        "[2, 1] [0.0, 0.0] [] []",
        "[2, 2] [0.0, 0.0] [] []",
        "[3, 2] [0.0, 0.0] [] []",
        "[4, 2] [1.0, 2.0] [1] [2] -> 1",
    ];
    assert_eq!(standings(game, &[&TWO_ROUNDS[..], &more].concat()), expected);
}
