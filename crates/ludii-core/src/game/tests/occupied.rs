//! Which sites rules find occupied or empty. Each answer follows Java's source.

use super::Session;

#[test]
fn the_empty_sites_of_a_hand_are_numbered_from_its_first_site() {
    // Three cells, then a hand for each player at sites 3 and 4.
    let game = Session::new(
        3,
        "(play (move Add (to (sites Empty 2)))) (end (if (is Even 1) (result Mover Win)))",
    );
    assert_eq!(game.targets(), [4]);
}

#[test]
fn naming_the_board_still_leaves_out_covered_pieces() {
    let game = Session::new(
        3,
        "(start {(place Stack \"Ball1\" 0) (place Stack \"Ball2\" 0) (place Stack \"Ball1\" 1)})
         (play (move Select (from (sites Occupied by:P1 container:\"Board\"))))
         (end (if (is Even 1) (result Mover Win)))",
    );
    assert_eq!(game.targets(), [1]);
}

#[test]
fn the_id_of_a_named_piece_for_player_is_the_player_gone_through() {
    let mut game = Session::new(
        3,
        "(play (move Add (to (sites Empty))))
         (end (forEach Player if:(= (id \"Disc\" Player) 1) (result Player Win)))",
    );
    game.play(0);
    let standing = &game.trial.play().standing;
    assert_eq!(standing.outcome.map(|outcome| outcome.winner), Some(1));
}
