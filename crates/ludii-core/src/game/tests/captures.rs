//! Hops and captures around a site. Each expected board is what Java gives for the same rules.

use super::Session;
use crate::play::Action;
use crate::site::SiteType;

const ENEMY_BETWEEN: &str = "if:(is Enemy (who at:(between)))";
const ENEMY_TO: &str = "if:(is Enemy (who at:(to)))";
const EMPTY_TO: &str = "(to if:(is Empty (to)))";
const END: &str = "(end (if (is Even 1) (result Mover Win)))";

/// A row of seven sites after the first legal move.
fn after(start: &str, play: &str) -> Vec<i32> {
    let mut game = Session::new(7, &format!("(start {{{start}}}) (play {play}) {END}"));
    game.play(0);
    game.board()
}

/// The board once the mover has put a piece on a site and the rule has run.
fn after_adding(start: &str, site: i32, rule: &str) -> Vec<i32> {
    after(start, &format!("(move Add (piece \"Ball1\") (to {site}) (then {rule}))"))
}

#[test]
fn a_hop_can_clear_several_pieces() {
    let hop = format!(
        "(forEach Piece (move Hop (between (range 1 2) {ENEMY_BETWEEN}
         (apply (remove (between)))) {EMPTY_TO}))"
    );
    let board = after("(place \"Ball1\" 0) (place \"Ball2\" {1 2})", &hop);
    assert_eq!(board, [0, 0, 0, 1, 0, 0, 0]);
}

#[test]
fn a_conditional_effect_on_landing_leaves_only_the_moves_that_stop() {
    let hop = format!(
        "(forEach Piece (move Hop (between {ENEMY_BETWEEN})
         (to if:(is Empty (to)) (apply {ENEMY_TO} (remove (to))))))"
    );
    let start = "(place \"Ball1\" 0) (place \"Ball2\" {1 2})";
    assert_eq!(after(start, &hop), [0, 2, 1, 0, 0, 0, 0]);
    let rules = format!("(start (place \"Ball1\" 0)) (play {hop}) {END}");
    let empty_behind = rules.replace(
        "(start (place \"Ball1\" 0))",
        "(start {(place \"Ball1\" 0) (place \"Ball2\" 1)})",
    );
    // Nothing is left but to pass.
    assert_eq!(Session::new(7, &empty_behind).targets(), [-1]);
}

#[test]
fn custodial_takes_the_row_up_to_a_friend() {
    let rule = format!(
        "(custodial (from (last To)) (between {ENEMY_BETWEEN})
         (to if:(is Friend (who at:(to)))))"
    );
    let board = after_adding("(place \"Ball1\" 0) (place \"Ball2\" {1 2})", 3, &rule);
    assert_eq!(board, [1, 0, 0, 1, 0, 0, 0]);
}

#[test]
fn custodial_without_conditions_compares_site_numbers_with_players() {
    let start = "(place \"Ball1\" 0) (place \"Ball2\" {1 2})";
    let board = after_adding(start, 3, "(custodial (from (last To)))");
    assert_eq!(board, [1, 2, 0, 1, 0, 0, 0]);
}

#[test]
fn intervene_takes_both_sides() {
    let rule = format!("(intervene (from (last To)) (to {ENEMY_TO}))");
    let board = after_adding("(place \"Ball2\" {2 4})", 3, &rule);
    assert_eq!(board, [0, 0, 0, 1, 0, 0, 0]);
}

#[test]
fn enclose_takes_a_group_without_room() {
    let rule = format!("(enclose (from (last To)) (between {ENEMY_BETWEEN}))");
    let board = after_adding("(place \"Ball1\" 0) (place \"Ball2\" {1 2})", 3, &rule);
    assert_eq!(board, [1, 0, 0, 1, 0, 0, 0]);
}

#[test]
fn surround_takes_a_neighbour_with_friends_on_all_sides() {
    let rule = format!(
        "(surround (from (last To)) (between {ENEMY_BETWEEN}) (to if:(is Friend (who at:(to)))))"
    );
    let board = after_adding("(place \"Ball1\" 0) (place \"Ball2\" {1 4})", 2, &rule);
    assert_eq!(board, [1, 0, 1, 0, 2, 0, 0]);
}

#[test]
fn directional_takes_a_line_but_its_usual_effect_takes_nothing() {
    let start = "(place \"Ball2\" {1 2})";
    let rule =
        format!("(directional (from (last To)) Orthogonal (to {ENEMY_TO} (apply (remove (to)))))");
    assert_eq!(after_adding(start, 0, &rule), [1, 0, 0, 0, 0, 0, 0]);
    let usual = format!("(directional (from (last To)) Orthogonal (to {ENEMY_TO}))");
    assert_eq!(after_adding(start, 0, &usual), [1, 2, 2, 0, 0, 0, 0]);
}

#[test]
fn push_moves_a_line_on_by_one_site() {
    let board = after_adding("(place \"Ball2\" {1 2})", 0, "(push (from (last To)) E)");
    assert_eq!(board, [0, 1, 2, 2, 0, 0, 0]);
}

#[test]
fn attract_draws_every_piece_of_a_line_up_to_the_site() {
    let board = after_adding("(place \"Ball2\" {2 5})", 0, "(attract (from (last To)))");
    assert_eq!(board, [1, 2, 2, 0, 0, 0, 0]);
}

#[test]
fn max_captures_counts_what_a_move_takes_when_the_turn_ends() {
    let hop = format!(
        "(forEach Piece (move Hop (between {ENEMY_BETWEEN} (apply (remove (between) at:EndOfTurn)))
         {EMPTY_TO} (then (if (can Move (hop (from (last To))
         (between if:(and (not (is In (between) (sites ToClear))) (is Enemy (who at:(between)))))
         {EMPTY_TO})) (moveAgain)))))"
    );
    let rules = format!(
        "(start {{(place \"Ball1\" {{0 7}}) (place \"Ball2\" {{1 3 6}})}})
         (play (max Captures {hop})) {END}"
    );
    let game = Session::new(9, &rules);
    // The hop to 2 starts two captures, but the hop to 5 ends the turn, which counts its removal
    // a second time.
    assert_eq!(game.targets(), [5]);
}

/// Two balls can hop to 5. The one from 7 makes room for the ball on 9, so the turn goes on for longer.
#[test]
fn max_moves_counts_the_hops_that_can_still_follow() {
    let hop = format!("(move Hop (between {ENEMY_BETWEEN} (apply (remove (between)))) {EMPTY_TO}");
    let rules = format!(
        "(start {{(place \"Ball1\" {{3 7 9 14}}) (place \"Ball2\" {{1 4 6 8 13}})}})
         (play (max Moves (forEach Piece
            {hop} (then (if (can Move (forEach Piece {hop}))) (moveAgain)))))))
         {END}"
    );
    let mut game = Session::new(15, &rules);
    let lands = |game: &Session, from: i32| {
        let moves = game.trial.legal().iter().filter(|m| m.from == from);
        moves.map(|m| m.to).collect::<Vec<_>>()
    };
    // With the ball from 7 there are three hops, but with the one from 3 there are only two.
    assert_eq!(game.targets(), [5, 12]);
    assert_eq!((lands(&game, 3), lands(&game, 7)), (vec![], vec![5]));
    game.play(1);
    assert_eq!(game.targets(), [5]);
    assert_eq!(lands(&game, 7), [5]);
}

/// The board once the ball on 5 has moved to 3, next to two enemies, and the rule has run.
fn after_moving(rule: &str) -> Vec<i32> {
    let start = "(place \"Ball1\" {1 5}) (place \"Ball2\" {2 4 6})";
    after(start, &format!("(move (from 5) (to 3) (then {rule}))"))
}

#[test]
fn a_kind_of_site_without_a_number_means_the_from_of_the_rule_outside() {
    // After a move that is no site, so nothing happens.
    let nothing = [0, 1, 2, 1, 2, 0, 2];
    let friend = "(to if:(is Friend (who at:(to))))";
    let rules = [
        format!("(custodial (from Cell) (between {ENEMY_BETWEEN}) {friend})"),
        format!("(intervene (from Cell) (to {ENEMY_TO}))"),
        format!("(surround (from Cell) (between {ENEMY_BETWEEN}) {friend} except:1)"),
        format!("(enclose (from Cell) (between {ENEMY_BETWEEN}))"),
        "(attract (from Cell))".to_owned(),
        "(push (from Cell) W)".to_owned(),
    ];
    for rule in rules {
        assert_eq!(after_moving(&rule), nothing, "{rule}");
    }
}

#[test]
fn enclose_does_not_look_at_a_region_in_from() {
    let rule = format!("(enclose (from (sites Corners)) (between {ENEMY_BETWEEN}))");
    assert_eq!(after_moving(&rule), [0, 1, 0, 1, 2, 0, 2]);
}

#[test]
fn the_sites_that_moves_pass_over_can_be_asked_for() {
    let start = "(place \"Ball1\" {1 5}) (place \"Ball2\" {2 4}) (place \"Disc1\" 0)";
    let passed = |moves: &str| {
        after(start, &format!("(move (from 5) (to 3) (then (remove (sites Between {moves}))))"))
    };
    let hop = format!("(hop (from (last To)) (between {ENEMY_BETWEEN}) {EMPTY_TO})");
    assert_eq!(passed(&hop), [3, 1, 2, 1, 0, 0, 0]);
    assert_eq!(passed("(step (from (last To)) (to if:(is Occupied (to))))"), [3, 1, 2, 1, 2, 0, 0]);
}

#[test]
fn a_piece_that_is_added_remembers_the_site_of_the_one_before() {
    let add = "(move Add (piece {\"Ball1\" \"Disc1\"})
               (to (sites {3}) (apply if:(!= (to) (from)) (set Var \"seen\" (to)))))";
    let game = Session::new(7, &format!("(play {add}) {END}"));
    // Java lists a move with an effect twice. It has the effect only for the first piece.
    assert_eq!(game.targets(), [3, 3, 3]);
}

#[test]
fn a_random_direction_can_be_asked_for() {
    let hop = format!(
        "(forEach Piece (move Hop (directions Random Orthogonal num:1)
         (between {ENEMY_BETWEEN} (apply (remove (between)))) {EMPTY_TO}))"
    );
    let board = after("(place \"Ball1\" 0) (place \"Ball2\" 1)", &hop);
    assert_eq!(board, [0, 0, 1, 0, 0, 0, 0]);
}

#[test]
fn a_hop_looks_for_no_piece_by_name_in_its_directions() {
    // Java prepares the other arguments of the rule, but not the directions.
    let hop = |from: &str| {
        let hop = format!(
            "(start {{(place \"Ball1\" 0) (place \"Ball2\" 1)}})
             (play (forEach Piece (move Hop (directions Cell from:{from} to:2)
             (between {ENEMY_BETWEEN}) {EMPTY_TO}))) {END}"
        );
        Session::new(7, &hop).targets()
    };
    assert_eq!(hop("0"), [2]);
    assert_eq!(hop("(where \"Ball\" Mover)"), [-1]);
}

/// A game on a board of vertices with a few balls.
fn on_vertices(play: &str) -> Session {
    Session::of(&format!(
        "(game \"Test\" (players 2)
         (equipment {{(board (rectangle 2 7) use:Vertex) (piece \"Ball\" Each) (piece \"Disc\" Each)}})
         (rules (start {{(place \"Ball1\" {{1 5}}) (place \"Ball2\" {{2 4}}) (place \"Disc2\" Cell 3)}})
         (play {play}) {END}))"
    ))
}

/// Where the first player can hop to with such directions.
fn hops_on_vertices(directions: &str) -> Vec<i32> {
    let hop = format!("(move Hop {directions} (between if:(is Occupied (between))) {EMPTY_TO})");
    on_vertices(&format!("(forEach Piece {hop})")).targets()
}

/// The first cells and vertices once the mover has put a ball on a vertex and the rule has run.
fn sites_after_adding(site: i32, rule: &str) -> [Vec<i32>; 2] {
    let add = format!("(move Add (piece \"Ball1\") (to {site}) (then {rule}))");
    let mut game = on_vertices(&add);
    let state = &game.play(0).trial.play().state;
    [SiteType::Cell, SiteType::Vertex]
        .map(|kind| (0..6).map(|site| state.what(kind, site)).collect())
}

#[test]
fn a_hop_asks_about_cells_in_its_directions() {
    let towards =
        |site: &str| hops_on_vertices(&format!("(directions Vertex from:(from) to:{site})"));
    // Java does not know the usual kind of site here. Pieces are found on all kinds.
    assert_eq!(towards("(if (is Occupied 2) 0 6)"), [3]);
    assert_eq!(towards("(max (array (sites Occupied by:Mover)))"), [3]);
}

#[test]
fn the_least_number_of_a_range_asks_about_cells() {
    let between = |least: &str| format!("(between (range {least} 9) if:(is Empty (between)))");
    let slide = |least: &str| {
        let slide = format!("(move Slide {} {EMPTY_TO})", between(least));
        on_vertices(&format!("(forEach Piece {slide})")).targets()
    };
    assert_eq!(slide("(what at:2)"), [8, 0, 12, 6]);
    assert_eq!(slide("2"), [-1]);
    let custodial = format!(
        "(custodial (from (last To)) (between (range (what at:2) 2) {ENEMY_BETWEEN})
         (to if:(is Friend (who at:(to)))))"
    );
    let [_, vertices] = sites_after_adding(3, &custodial);
    assert_eq!(vertices, [0, 1, 0, 1, 0, 1]);
}

#[test]
fn swapping_pieces_moves_cells_but_puts_the_other_on_the_usual_kind() {
    let [cells, vertices] = sites_after_adding(0, "(swap Pieces 3 1)");
    assert_eq!(cells, [0, 4, 0, 0, 0, 0]);
    assert_eq!(vertices, [1, 1, 2, 0, 2, 1]);
    let [cells, vertices] = sites_after_adding(0, "(swap Pieces 0 3)");
    assert_eq!(cells, [0, 0, 0, 4, 0, 0]);
    assert_eq!(vertices, [1, 1, 2, 0, 2, 1]);
}

/// A row of seven cells with a track, for the moves that go farthest along it.
fn on_a_track(track: &str, named: &str) -> Session {
    Session::of(&format!(
        "(game \"Test\" (players 2)
         (equipment {{(board (rectangle 1 7) (track {track})) (piece \"Ball\" Each)}})
         (rules (start {{(place \"Ball1\" {{1 5}}) (place \"Ball2\" {{2 4}})}})
         (play (max Distance {named} (forEach Piece (move Step {EMPTY_TO})))) {END}))"
    ))
}

#[test]
fn max_distance_keeps_all_moves() {
    let game = on_a_track("\"Path\" {0 1 2 3 4 5 6}", "");
    assert_eq!(game.targets(), [0, 6]);
}

#[test]
fn max_distance_without_its_track_finds_no_moves() {
    let mut game = on_a_track("\"Path1\" {0 1 2 3 4 5 6} P1", "\"Path\" Mover");
    assert_eq!(game.targets(), [0, 6]);
    assert_eq!(game.play(1).targets(), [-1]);
}

#[test]
fn surround_asks_for_no_piece_if_there_is_a_list() {
    let start = "(place \"Ball1\" 0) (place \"Ball2\" 1)";
    let with = |pieces: &str| {
        let friend = "(to if:(is Friend (who at:(to))))";
        let rule = format!("(surround (from (last To)) (between {ENEMY_BETWEEN}) {friend}");
        after_adding(start, 2, &format!("{rule} with:(piece {pieces}))"))
    };
    assert_eq!(with("\"Disc1\""), [1, 2, 1, 0, 0, 0, 0]);
    assert_eq!(with("{\"Disc1\" \"Disc2\"}"), [1, 0, 1, 0, 0, 0, 0]);
}

#[test]
fn the_first_position_only_counts_without_its_turn() {
    // Selecting a piece leaves the position as it is.
    let moves = |repeat: &str| {
        let rules = format!(
            "(meta (no Repeat {repeat})) (start {{(place \"Ball1\" {{1 5}})}})
             (play (forEach Piece (move Select (from)))) {END}"
        );
        Session::new(7, &rules).targets()
    };
    assert_eq!(moves("Situational"), [1, 5]);
    assert_eq!(moves("SituationalInTurn"), [1, 5]);
    assert_eq!(moves("Positional"), [-1]);
    assert_eq!(moves("PositionalInTurn"), [-1]);
}

#[test]
fn a_position_is_new_once_a_player_has_left() {
    let mut game = Session::of(
        "(game \"Test\" (players 3) (equipment {(board (rectangle 1 5)) (piece \"Ball\" Each)})
         (rules (meta (no Repeat Situational))
          (start {(place \"Ball1\" 0) (place \"Ball2\" 1) (place \"Ball3\" 2)})
          (play (forEach Piece (move Select (from))))
          (end (if (= (count Moves) 4) (result P3 Loss)))))",
    );
    let mut targets = vec![];
    for _ in 0..7 {
        targets.extend(game.targets());
        game.play(0);
    }
    assert_eq!(targets, [0, 1, 2, 0, 1, 0, -1]);
}

#[test]
fn a_claim_off_the_board_still_has_consequences() {
    let claim = "(claim (to -1) (then (claim (to 6) (then (claim (to 5))))))";
    let rule = format!("(forEach Piece (move Select (from) (then {claim})))");
    assert_eq!(after("(place \"Ball1\" 2)", &rule), [0, 0, 1, 0, 0, 1, 1]);
}

#[test]
fn pieces_fall_once_more_for_a_move_that_java_lists_twice() {
    let tower = |rule: &str| {
        let mut game = Session::of(&format!(
            "(game \"Test\" (players 2)
             (equipment {{(board (square 4 pyramidal:True) use:Vertex) (piece \"Ball\" Each)}})
             (rules (meta (gravity))
              (start (place \"Ball2\" {{0 1 2 7 8 10 17 18 20 4 5 13 14 9}})) (play {rule}) {END}))"
        ));
        let state = &game.play(0).trial.play().state;
        [8, 4, 9].map(|site| state.what(SiteType::Vertex, site))
    };
    // Site 8 is below site 4, which is below site 9.
    let once = "(move Add (to (sites {3})) (then (remove 8 at:EndOfTurn)))";
    assert_eq!(tower(once), [0, 2, 0]);
    let twice = "(move Add (to (sites {3}) (apply (remove 8 at:EndOfTurn))))";
    assert_eq!(tower(twice), [0, 0, 0]);
}

/// Joining two moves with the same second part lists that part twice. In Java it is one object, so it
/// shows the last level and can only be chosen or not chosen as a whole.
#[test]
fn moves_that_were_joined_share_their_parts() {
    let added = |rule: &str| -> Vec<(i32, i32, bool)> {
        let mut game = Session::new(6, &format!("(play {rule}) {END}"));
        let last = game.play(0).trial.play().moves.last().expect("a move").clone();
        let place = |action: &Action| {
            let (_, to) = action.effect.places().expect("a piece that was added");
            (to.site, to.level, action.decision)
        };
        last.actions.iter().map(place).collect()
    };
    let effects = "(allCombinations (add (piece \"Ball1\") (to (sites {1 2})))
        (add (piece \"Ball2\") (to (sites {3}))))";
    assert_eq!(
        added(&format!("(move Add (to (sites {{0}}) (apply {effects})) stack:True)")),
        [(1, 0, false), (3, 1, false), (2, 0, false), (3, 1, false), (0, 0, true)]
    );
    let choices = "(allCombinations (move Add (piece \"Ball1\") (to (sites {1 2})) stack:True)
        (move Add (piece \"Ball2\") (to (sites {3})) stack:True))";
    assert_eq!(
        added(&format!("(append {choices})")),
        [(1, 0, true), (3, 1, false), (2, 0, false), (3, 1, false)]
    );
}
