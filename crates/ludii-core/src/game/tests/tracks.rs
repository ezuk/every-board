//! Tracks and sowing. What is expected here was written down by running the same texts in Java.

use super::{First, Session};
use crate::play::Effect;
use crate::site::SiteType;

/// A row of six holes with three seeds each, sown along a track that goes round.
fn sowing(sow: &str) -> Session {
    Session::of(&format!(
        "(game \"Test\" (players 2) (equipment {{
            (board (rectangle 1 6) (track \"T\" \"0,E\" loop:True))
            (piece \"Seed\" Shared)}})
         (rules (start (set Count 3 to:(sites Board)))
            (play (move Select (from (sites Board) if:(< 0 (count at:(from)))) (then {sow})))
            (end (if (>= (count Turns) 30) (result Mover Win)))))"
    ))
}

impl Session {
    /// Plays the legal moves with these numbers, one turn after another.
    fn play_all(&mut self, choices: &[usize]) -> &mut Self {
        choices.iter().for_each(|&choice| {
            self.play(choice);
        });
        self
    }

    /// How many pieces each cell has.
    fn counts(&self) -> Vec<i32> {
        let cells = 0..self.game.equipment.board.topology.cells.len() as i32;
        cells.map(|site| self.trial.play().state.count(SiteType::Cell, site)).collect()
    }

    /// What each legal move does to the seeds, with everything that follows from it: `3>4` takes
    /// one from cell 3 to cell 4 and `-4` removes one from cell 4.
    fn shifts(&self) -> Vec<String> {
        let shift = |effect: &Effect| match *effect {
            Effect::Shift(shift) => Some(format!("{}>{}", shift.from.site, shift.to.site)),
            Effect::Remove(at) => Some(format!("-{}", at.site)),
            _ => None,
        };
        let listed = (0..self.trial.legal().len()).map(|choice| {
            let (game, mut trial) = (&self.game, self.trial.clone());
            let done = game.apply(&mut trial, choice, &mut First, &self.budget);
            let done = done.expect("a legal move");
            let shifts: Vec<String> =
                done.actions.iter().filter_map(|action| shift(&action.effect)).collect();
            shifts.join(" ")
        });
        listed.collect()
    }
}

#[test]
fn seeds_go_round_the_track() {
    let mut game = sowing("(sow)");
    assert_eq!(game.shifts()[3], "3>4 3>5 3>0");
    game.play_all(&[5, 1, 3, 0, 0, 2, 0, 5, 3, 3, 2]);
    assert_eq!(game.counts(), [4, 3, 0, 1, 7, 3]);
    assert_eq!(
        game.shifts(),
        ["0>1 0>2 0>3 0>4", "1>2 1>3 1>4", "3>4", "4>5 4>0 4>1 4>2 4>3 4>4 4>5", "5>0 5>1 5>2",]
    );
}

#[test]
fn seeds_can_stay_behind_and_pass_holes_by() {
    let mut game = sowing("(sow count:7 includeSelf:False origin:True skipIf:(= (to) 2))");
    assert_eq!(game.shifts()[2], "2>2 2>3 2>4 2>5 2>0 2>1 2>3");
    assert_eq!(game.shifts()[4], "4>4 4>5 4>0 4>1 4>3 4>5 4>0");
    game.play_all(&[5, 1, 3, 0, 0, 2, 0, 1, 1, 0, 0]);
    assert_eq!(game.counts(), [0, 0, 0, 5, 4, 9]);
}

#[test]
fn captures_can_go_back_along_the_track() {
    let mut game = sowing(
        "(sow if:(= (count at:(to)) 2) apply:(remove (to) count:(count at:(to)))
          backtracking:(= (count at:(to)) 2))",
    );
    game.play_all(&[5, 1, 3]);
    assert_eq!(game.shifts()[3], "3>4 3>5 3>0 3>1 -1 -1");
    game.play_all(&[0, 0, 2, 0, 2, 1, 3, 2]);
    assert_eq!(game.counts(), [2, 1, 0, 11, 0, 0]);
    assert_eq!(game.shifts()[2], "3>4 3>5 3>0 3>1 3>2 3>3 3>4 3>5 3>0 3>1 3>2 -2 -2");
}

#[test]
fn captures_can_go_on_along_the_track() {
    let mut game = sowing(
        "(sow if:(= (count at:(to)) 1) apply:(remove (to) count:(count at:(to)))
          forward:(= (count at:(to)) 1))",
    );
    game.play_all(&[5]);
    assert_eq!(game.shifts()[1], "1>2 1>3 1>4 1>5 -5");
    game.play_all(&[1, 1, 3]);
    assert_eq!(game.counts(), [6, 0, 0, 5, 5, 0]);
    assert_eq!(game.shifts()[0], "0>1 0>2 0>3 0>4 0>5 0>0 -0 -1 -2");
    game.play_all(&[0, 0, 3, 5, 3, 3, 0]);
    assert_eq!(game.counts(), [0, 4, 4, 1, 0, 0]);
    assert_eq!(game.shifts(), ["1>2 1>3 1>4 1>5 -5", "2>3 2>4 2>5 2>0 -0", "3>4 -4"]);
}

/// Two tracks on a row of seven cells. The first crosses itself at cell 1.
const TRACKS: &str = "(board (rectangle 1 7) {
    (track \"T1\" \"0,1,2,3,1,4,5,6\" P1 directed:True)
    (track \"T2\" \"6,5,4,3,2,1,0\" loop:True P2)})";

fn racing(rules: &str) -> Session {
    Session::of(&format!(
        "(game \"Test\" (players 2) (equipment {{{TRACKS} (piece \"Marker\" Each)}})
         (rules {rules} (end (if (>= (count Turns) 30) (result Mover Win)))))"
    ))
}

#[test]
fn a_piece_on_a_crossing_track_knows_which_visit_it_is_on() {
    let mut game = racing(
        "(start {(place \"Marker1\" 0) (place \"Marker2\" 6)})
         (play (if (is Mover 1)
            (move Select (from (sites Occupied by:Mover)) (to (trackSite Move steps:1))
                (then (sow (last From) count:1 \"T1\")))
            (move Pass)))",
    );
    let way = |game: &Session| (game.trial.legal()[0].from, game.trial.legal()[0].to);
    // The first time on cell 1 the track goes on to cell 2, and the second time to cell 4.
    for wanted in [(0, 1), (1, 2), (2, 3), (3, 1), (1, 4)] {
        assert_eq!(way(&game), wanted);
        game.play_all(&[0, 0]);
    }
}

#[test]
fn sites_of_a_track_can_be_asked_for() {
    let mut game = racing(
        "(play (or {
            (move Add (to (trackSite FirstSite Mover from:2 if:(is Empty (to)))))
            (move Add (to (difference (sites Track Mover from:4 to:1) (sites Occupied by:All))))
            (move Add (to (trackSite EndSite Mover)))}))",
    );
    assert_eq!(game.targets(), [2, 0, 1, 4, 5, 6, 6]);
    game.play(0);
    assert_eq!(game.targets(), [1, 1, 3, 4, 0]);
    game.play_all(&[1, 3, 3]);
    assert_eq!(game.targets(), [3, 4, 6, 6]);
}

#[test]
fn the_first_site_on_a_track_with_a_move_gets_it() {
    let mut game =
        racing("(play (firstMoveOnTrack \"T2\" (move Add (to (site) if:(is Empty (site))))))");
    for site in [6, 5, 4, 3] {
        assert_eq!(game.targets(), [site]);
        game.play(0);
    }
}

#[test]
fn steps_along_a_track_can_be_counted() {
    let mut game = racing(
        "(play (move Add (to (sites {
            (count StepsOnTrack Mover 2 5)
            (count StepsOnTrack Mover 5 2)}))))",
    );
    // The first track crosses itself and ends, so the count cannot go back.
    assert_eq!(game.targets(), [4]);
    // The second one goes round.
    game.play(0);
    assert_eq!(game.targets(), [3, 4]);
}

/// A row of six cells with these tracks, on which pieces are placed anywhere.
fn placing(tracks: &str, then: &str, end: &str) -> Session {
    Session::of(&format!(
        "(game \"Test\" (players 2) (equipment {{
            (board (rectangle 1 6) {{{tracks}}}) (piece \"Disc\" Each)}})
         (rules (play (move Add (to (sites Empty)) {then}))
            (end {{(if (>= (count Turns) 5) (result Mover Loss)) {end}}})))"
    ))
}

impl Session {
    /// The value of a variable that rules have set.
    fn variable(&self, name: &str) -> i32 {
        self.trial.play().state.memory.named_value(name)
    }
}

#[test]
fn a_condition_without_an_action_does_nothing() {
    let plain = sowing("(sow)").shifts();
    assert_eq!(sowing("(sow if:(= 1 1) backtracking:True)").shifts(), plain);
}

#[test]
fn sowing_may_stop_past_the_end_of_a_track_if_it_leaves_nothing_there() {
    let game = Session::of(
        "(game \"Test\" (players 2) (equipment {
            (board (rectangle 1 6) (track \"T\" \"0,E\" loop:False)) (piece \"Seed\" Shared)})
         (rules (start (set Count 3 to:(sites Board)))
            (play (move Select (from (sites {3}))
                (then (sow numPerHole:(if (= (to) Off) 0 1)))))
            (end (if (no Moves Next) (result Mover Win)))))",
    );
    assert_eq!(game.shifts(), ["3>4 3>5"]);
}

#[test]
fn sites_of_a_fixed_track_ignore_the_one_that_is_looked_at() {
    let tracks = "(track \"A\" {0 1 2} P1) (track \"B\" {3 4 5} P2)";
    let ends_at_once = |player: &str| {
        let end = format!("(forEach Track if:(is In 5 (sites Track {player})) (result P1 Win))");
        let mut game = placing(tracks, "", &end);
        game.play(0);
        game.trial.is_over()
    };
    // Java works the first one out before the game.
    assert!(!ends_at_once("P1"));
    assert!(ends_at_once("(player (mover))"));
}

#[test]
fn the_first_site_is_found_before_the_game_if_its_condition_is_fixed() {
    let mut game = placing(
        "(track \"A\" {0 1 2 3 4 5})",
        "(then (and
            (set Var \"early\" (trackSite FirstSite from:(mover)))
            (set Var \"now\" (trackSite FirstSite from:(mover) if:(is Empty (to))))))",
        "",
    );
    game.play(5);
    assert_eq!((game.variable("early"), game.variable("now")), (1, 1));
    game.play(4);
    assert_eq!((game.variable("early"), game.variable("now")), (1, 2));
}

#[test]
fn a_calculation_with_a_crossing_track_is_done_before_the_game() {
    let mut game = racing(
        "(start (place \"Marker1\" 0))
         (play (if (is Mover P1)
            (move (from (sites Occupied by:Mover)) (to (trackSite Move steps:1))
                (then (and {
                    (set Var \"next\" (trackSite Move from:1 P1 steps:1))
                    (set Var \"sum\" (+ 100 (trackSite Move from:1 P1 steps:1)))
                    (set Var \"way\" (count StepsOnTrack P1 1 4))
                    (set Var \"more\" (+ 100 (count StepsOnTrack P1 1 4)))
                    (set Var \"largest\" (max 0 (trackSite Move from:1 P1 steps:1)))})))
            (move Pass)))",
    );
    let names = ["next", "sum", "way", "more", "largest"];
    let mut seen = vec![];
    for _ in 0..4 {
        game.play(0);
        seen.push(names.map(|name| game.variable(name)));
        game.play(0);
    }
    assert_eq!(
        seen,
        [[2, 102, 4, 104, 2], [2, 102, 4, 104, 2], [2, 102, 4, 104, 2], [4, 102, 1, 104, 4]]
    );
}

#[test]
fn the_farthest_moves_need_a_track() {
    let on_track = |owner: &str| {
        let game = Session::of(&format!(
            "(game \"Test\" (players 2) (equipment {{
                (board (rectangle 1 6) (track \"A\" {{0 1 2 3 4 5}} P1)) (piece \"Disc\" Each)}})
             (rules (play (max Distance \"A\" {owner} (move Add (to (sites Empty)))))
                (end (if (>= (count Turns) 5) (result Mover Loss)))))"
        ));
        game.targets()
    };
    assert_eq!(on_track("P1"), [0, 1, 2, 3, 4, 5]);
    assert_eq!(on_track("P2"), [-1]);
}

#[test]
fn sowing_from_beside_the_track_does_nothing_even_if_it_starts_at_the_origin() {
    let mut game = sowing("(sow Off count:2 origin:True (then (set Var \"sown\" 1)))");
    game.play(0);
    assert_eq!(game.variable("sown"), -1);
}
