//! The opponent in tiny games.

use std::thread;
use std::time::{Duration, Instant};

use ludii_core::budget::{Budget, CancelFlag};
use ludii_core::chance::Chance;
use ludii_core::equipment::Equipment;
use ludii_core::game::{Game, Match, MatchTrial};
use ludii_core::language::match_game;
use ludii_core::play::Move;
use ludii_core::site::SiteType;

use super::*;

/// SplitMix64, so that tests can be repeated.
#[derive(Clone)]
struct Seeded(u64);

impl Chance for Seeded {
    fn below(&mut self, bound: u32) -> u32 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let z = (self.0 ^ self.0 >> 30).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let z = (z ^ z >> 27).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ z >> 31) % u64::from(bound.max(1))) as u32
    }

    fn unit(&mut self) -> f64 {
        f64::from(self.below(1 << 30)) / f64::from(1_u32 << 30)
    }

    fn fork(&self) -> Box<dyn Chance> {
        Box::new(self.clone())
    }
}

const WORK: u64 = 200_000;

fn build(text: &str) -> (Match, MatchTrial) {
    let budget = Budget::unlimited();
    let call = match_game(text, &budget).unwrap_or_else(|problem| panic!("{problem:?}"));
    let equipment = Equipment::build(&call, &budget).expect("equipment").into();
    let game = Game::compile(&call, equipment, &|_| None, &mut Seeded(0), &budget);
    let game: Match = game.expect("a game that compiles").into();
    let trial = game.start(&mut Seeded(0), &budget).expect("a game that starts");
    (game, trial)
}

/// A game on a row of cells.
fn row(players: usize, cells: usize, rules: &str) -> (Match, MatchTrial) {
    build(&format!(
        "(game \"Test\" (players {players}) (equipment {{(board (rectangle 1 {cells}))
         (piece \"Ball\" Each) (piece \"Disc\" Each)}}) (rules {rules}))"
    ))
}

fn think(game: &Match, trial: &MatchTrial, seed: u64, work: u64) -> Search {
    let mover = worth::mover(trial);
    let mut search = Search::new(mover);
    search.think(game, trial, &mut Seeded(seed), work, &CancelFlag::new());
    search
}

/// The site that the search would move to.
fn choice(game: &Match, trial: &MatchTrial, seed: u64, work: u64) -> i32 {
    let best = think(game, trial, seed, work).best(game, trial);
    trial.legal()[best.expect("a move")].to
}

#[test]
fn a_win_is_taken_at_once() {
    let (game, trial) = row(
        2,
        40,
        "(play (move Add (to (sites Empty)))) (end (if (= (last To) 27) (result Mover Win)))",
    );
    for seed in 0..5 {
        assert_eq!(choice(&game, &trial, seed, 20_000), 27);
    }
}

#[test]
fn a_search_says_when_it_has_nothing_left_to_find_out() {
    let ending = |site| {
        let last = format!("(end (if (= (last To) {site}) (result Mover Win)))");
        row(2, 40, &format!("(play (move Add (to (sites Empty)))) {last}"))
    };
    let (game, trial) = ending(27);
    assert!(!think(&game, &trial, 1, 10).is_done(&game, &trial));
    assert!(think(&game, &trial, 1, 20_000).is_done(&game, &trial), "a win has been found");
    let (game, trial) = ending(99);
    assert!(!think(&game, &trial, 1, WORK).is_done(&game, &trial), "there is more to learn");
    let (game, trial) =
        row(2, 1, "(play (move Add (to (sites Empty)))) (end (if (is Full) (result Mover Loss)))");
    let search = think(&game, &trial, 1, WORK);
    assert!(search.is_done(&game, &trial) && search.playouts() == 0, "there is one move");
}

#[test]
fn an_opponent_is_stopped_from_winning() {
    let (game, trial) = row(
        2,
        9,
        "(play (move Add (to (sites Empty))))
         (end {(if (and (= (mover) 2) (= (last To) 4)) (result P2 Win))
               (if (is Full) (result Mover Draw))})",
    );
    for seed in 0..5 {
        assert_eq!(choice(&game, &trial, seed, WORK), 4);
    }
}

/// Balls that step to either side and take what they land on.
fn takers(ours: &str, theirs: &str) -> (Match, MatchTrial) {
    build(&format!(
        "(game \"Test\" (players 2)
         (equipment {{(board (rectangle 1 9)) (piece \"Ball\" Each (move Step
           (to if:(not (is Friend (who at:(to)))) (apply (remove (to))))))}})
         (rules (start {{(place \"Ball1\" {{{ours}}}) (place \"Ball2\" {{{theirs}}})}})
          (play (forEach Piece)) (end (if (no Pieces Next) (result Mover Win)))))"
    ))
}

/// So little work that hardly any game is played on to its end.
const GLANCE: u64 = 500;

#[test]
fn a_piece_is_taken_when_nothing_takes_it_back() {
    let (game, trial) = takers("1 5", "4 8");
    for seed in 0..5 {
        assert_eq!(choice(&game, &trial, seed, GLANCE), 4);
    }
}

#[test]
fn a_piece_is_not_put_where_it_is_taken() {
    let (game, trial) = takers("0 4", "6 8");
    for seed in 0..9 {
        assert_ne!(choice(&game, &trial, seed, GLANCE), 5);
    }
}

#[test]
fn the_next_of_three_players_is_stopped() {
    let (game, trial) = row(
        3,
        9,
        "(play (move Add (to (sites Empty))))
         (end {(if (and (= (mover) 2) (= (last To) 4)) (result P2 Win))
               (if (is Full) (result Mover Draw))})",
    );
    for seed in 0..5 {
        assert_eq!(choice(&game, &trial, seed, WORK), 4);
    }
}

#[test]
fn a_team_wins_and_is_defended_together() {
    let teams = "(start {(set Team 1 {P1 P3}) (set Team 2 {P2 P4})})
                 (play (move Add (to (sites Empty))))";
    let win = format!("{teams} (end (if (= (last To) 6) (result TeamMover Win)))");
    let (game, trial) = row(4, 9, &win);
    assert_eq!(choice(&game, &trial, 1, WORK), 6);
    let threat = format!(
        "{teams} (end {{(if (and (= (mover) 2) (= (last To) 4)) (result TeamMover Win))
                       (if (is Full) (result Mover Draw))}})"
    );
    let (game, trial) = row(4, 9, &threat);
    assert_eq!(choice(&game, &trial, 1, WORK), 4);
}

/// The rules name one winner, whose partner has won too.
#[test]
fn a_player_wins_with_their_partner() {
    let (game, mut trial) = row(
        4,
        9,
        "(start {(set Team 1 {P1 P3}) (set Team 2 {P2 P4})})
         (play (move Add (to (sites Empty))))
         (end (if (= (last To) 6) (result P3 Win)))",
    );
    let search = think(&game, &trial, 1, WORK);
    assert!(search.guard.has_won());
    let best = search.best(&game, &trial).expect("a move");
    assert_eq!(trial.legal()[best].to, 6);
    game.apply(&mut trial, best, &mut Seeded(0), &Budget::unlimited()).expect("a legal move");
    assert!(!trial.is_over());
    assert_eq!(worth::of(&game, &trial), [0.0, 1.0, 0.5, 1.0, 0.5]);
    assert!([2, 4].iter().all(|&seat| worth::is_beaten(&trial, seat)));
}

/// Each turn throws a die with two sides, and whoever takes the middle with a two wins.
#[test]
fn dice_are_thrown_as_the_game_goes_on() {
    let (game, trial) = build(
        "(game \"Test\" (players 2) (equipment {(board (rectangle 1 7)) (dice d:2 num:1)
         (piece \"Ball\" Each)}) (rules (play (do (roll) next:(move Add (to (sites Empty)))))
         (end (if (and (> (count Moves) 4) (and (= (count Pips) 2) (= (last To) 3))) (result Mover Win)))))",
    );
    assert!(game.game(&trial).random);
    let search = think(&game, &trial, 3, WORK);
    assert!(search.playouts() > 20);
    assert!(search.best(&game, &trial).is_some());
}

const ENDLESS: &str = "(start {(place \"Ball1\" 0) (place \"Ball2\" 3)})
    (play (move Select (from (sites Occupied by:Mover))))
    (end (if (is Empty 0) (result Mover Win)))";

#[test]
fn a_game_that_never_ends_is_cut_off() {
    let (game, trial) = row(2, 4, ENDLESS);
    let search = think(&game, &trial, 1, WORK);
    assert_eq!(search.best(&game, &trial), Some(0));
    let (game, trial) = row(
        2,
        4,
        "(play (move Add (to (sites Empty)) (then (remove (last To)))))
         (end (if (is Full) (result Mover Win)))",
    );
    let search = think(&game, &trial, 1, 50_000);
    assert!(search.playouts() > 0);
    assert!(search.best(&game, &trial).is_some());
}

#[test]
fn the_search_stops_when_cancelled() {
    let (game, trial) =
        row(2, 30, "(play (move Add (to (sites Empty)))) (end (if (is Full) (result Mover Draw)))");
    let flag = CancelFlag::new();
    flag.cancel();
    let mut search = Search::new(1);
    search.think(&game, &trial, &mut Seeded(1), u64::MAX, &flag);
    assert_eq!(search.playouts(), 0);
    assert!(search.best(&game, &trial).is_some());

    let flag = CancelFlag::new();
    let other = flag.clone();
    let stopper = thread::spawn(move || {
        thread::sleep(Duration::from_millis(50));
        other.cancel();
        Instant::now()
    });
    search.think(&game, &trial, &mut Seeded(1), u64::MAX, &flag);
    let asked = stopper.join().expect("the stopper runs");
    assert!(asked.elapsed() < Duration::from_secs(2));
    assert!(search.best(&game, &trial).is_some());
}

#[test]
fn the_same_chance_and_work_give_the_same_search() {
    let (game, trial) = row(
        2,
        12,
        "(play (move Add (to (sites Empty))))
         (end {(if (= (last To) (count Moves)) (result Mover Win))
               (if (is Full) (result Mover Draw))})",
    );
    let whole = think(&game, &trial, 7, WORK);
    let mut steps = Search::new(1);
    let mut chance = Seeded(7);
    for _ in 0..200 {
        steps.think(&game, &trial, &mut chance, WORK / 200, &CancelFlag::new());
    }
    assert_eq!(whole.playouts(), steps.playouts());
    assert_eq!(whole.best(&game, &trial), steps.best(&game, &trial));
    assert_eq!(whole.tree.size(), steps.tree.size());
}

#[test]
fn a_certain_win_is_taken_where_pieces_are_hidden() {
    let (game, trial) = row(
        2,
        6,
        "(start {(place \"Ball2\" 1) (place \"Disc2\" 2) (set Hidden What (sites {1 2}) to:P1)})
         (play (move Add (to (sites Empty))))
         (end {(if (= (last To) 5) (result Mover Win)) (if (is Full) (result Mover Loss))})",
    );
    let search = think(&game, &trial, 2, 20_000);
    assert!(search.guard.has_won());
    let best = search.best(&game, &trial).expect("a move");
    assert_eq!(trial.legal()[best].to, 5);
}

/// The second of three players wins at site 4, and the others would play on.
#[test]
fn a_win_of_another_counts_against_a_player_while_the_game_goes_on() {
    let (game, trial) = row(
        3,
        9,
        "(play (move Add (to (sites Empty))))
         (end {(if (and (= (mover) 2) (= (last To) 4)) (result P2 Win))
               (if (is Full) (result Mover Draw))})",
    );
    let search = think(&game, &trial, 1, WORK);
    let other = trial.legal().iter().position(|m| m.to != 4).expect("another site");
    assert!(search.guard.is_unsafe(other));
}

#[test]
fn a_search_that_has_learnt_nothing_does_not_favour_the_first_move() {
    let (game, trial) =
        row(2, 30, "(play (move Add (to (sites Empty)))) (end (if (is Full) (result Mover Draw)))");
    let choices: Vec<_> = (0..6).map(|seed| choice(&game, &trial, seed, 1)).collect();
    assert!(choices.iter().any(|&site| site != choices[0]), "{choices:?}");
}

/// Distances and the ends of walks are kept, which must not change what the next search does.
#[test]
fn a_search_is_the_same_after_the_game_has_kept_something() {
    for asked in ["(count Steps (last To) (to))", "(count Sites in:(sites (last To) {{F} {F F}}))"]
    {
        let rules = format!(
            "(play (move Add (to (sites Empty) if:(>= {asked} 0))))
             (end (if (= (count Moves) 7) (result Mover Win)))"
        );
        let (game, trial) = row(2, 12, &rules);
        let first = think(&game, &trial, 5, 30_000);
        let again = think(&game, &trial, 5, 30_000);
        assert!(first.playouts() > 1);
        assert_eq!((first.playouts(), first.credit), (again.playouts(), again.credit), "{asked}");
    }
}

/// The first player takes one of two hidden pieces, and wins if it was the right one.
fn hidden(first: &str, second: &str) -> (Match, MatchTrial) {
    row(
        2,
        4,
        &format!(
            "(start {{(place \"{first}\" 1) (place \"{second}\" 2)
                     (set Hidden What (sites {{1 2}}) to:P1)}})
             (play (move Select (from (sites Occupied by:Next))))
             (end {{(if (= (what at:(last From)) (id \"Ball2\")) (result Mover Win))
                   (if (= 1 1) (result Mover Loss))}})"
        ),
    )
}

#[test]
fn the_choice_does_not_depend_on_what_is_hidden() {
    let (game, one) = hidden("Ball2", "Disc2");
    let (_, two) = hidden("Disc2", "Ball2");
    let what = |trial: &MatchTrial| trial.play().state.what(SiteType::Cell, 1);
    assert_ne!(what(&one), what(&two));
    let choices: Vec<_> = (0..12)
        .map(|seed| {
            let choice_of = |trial| choice(&game, trial, seed, 20_000);
            assert_eq!(choice_of(&one), choice_of(&two), "seed {seed}");
            choice_of(&one)
        })
        .collect();
    // It cannot know, so it does not settle on one of the two.
    assert!(choices.contains(&1) && choices.contains(&2), "{choices:?}");
}

#[test]
fn games_that_cannot_be_judged_fairly_are_refused() {
    let (game, _) =
        row(2, 4, "(play (move Add (to (sites Empty)))) (end (if (is Full) (result Mover Win)))");
    assert_eq!(can_play(&game), Ok(()));
    let (game, _) = build(
        "(game \"Test\" (players 2) (mode Simultaneous) (equipment {(board (rectangle 1 4))
         (piece \"Ball\" Each)}) (rules (start {(place \"Ball1\" 0) (set Hidden What (sites {0}) to:P2)})
         (play (move Add (to (sites Empty)))) (end (if (is Full) (result Mover Win)))))",
    );
    assert!(can_play(&game).is_err_and(|why| why.to_string().contains("same time")));
}

#[test]
fn players_who_move_together_each_get_a_move() {
    let (game, trial) = build(
        "(game \"Test\" (players 2) (mode Simultaneous) (equipment {(board (rectangle 1 4))
         (piece \"Ball\" Each)}) (rules (play (or (move Select (from (sites {0 1})) P1)
         (move Select (from (sites {2 3})) P2)))
         (end (if (is Full) (result Mover Win)))))",
    );
    for player in 1..=2 {
        let mut search = Search::new(player);
        search.think(&game, &trial, &mut Seeded(1), 20_000, &CancelFlag::new());
        let best = search.best(&game, &trial).expect("a move");
        assert_eq!(trial.legal()[best].mover, player);
        assert!(search.playouts() > 0);
    }
}

/// Every cell has to be filled, the first one last.
#[test]
fn a_puzzle_is_solved_and_followed() {
    let (game, mut trial) = row(
        1,
        6,
        "(play (move Add (to (sites Empty))))
         (end {(if (and (is Full) (= (last To) 0)) (result P1 Win))
               (if (is Full) (result P1 Loss))})",
    );
    let mut search = think(&game, &trial, 1, WORK);
    loop {
        let best = search.best(&game, &trial).expect("the next move of the solution");
        game.apply(&mut trial, best, &mut Seeded(0), &Budget::unlimited()).expect("a legal move");
        if !search.go_on() {
            break;
        }
    }
    assert!(trial.is_over() && trial.standing().winners == [1]);
}

#[test]
fn a_puzzle_without_a_solution_gets_no_help() {
    let (game, trial) =
        row(1, 5, "(play (move Add (to (sites Empty)))) (end (if (is Full) (result P1 Loss)))");
    let search = think(&game, &trial, 1, 10_000_000);
    assert_eq!(search.best(&game, &trial), None);
    assert!(search.tree.is_exhausted());
}

/// The first player steps onto one of two hidden pieces. The rules write what is taken into the
/// legal moves themselves.
fn ambush(left: &str, right: &str) -> (Match, MatchTrial) {
    row(
        2,
        3,
        &format!(
            "(start {{(place \"Ball1\" 1) (place \"{left}\" 0) (place \"{right}\" 2)
                     (set Hidden What (sites {{0 2}}) to:P1)}})
             (play (if (is Mover P1)
                (move Step (from 1) (to if:(is Enemy (who at:(to)))
                    (apply (if (= (what at:(to)) (id \"Ball2\")) (trigger \"Found\" P1) (remove (to))))))
                (move Pass)))
             (end {{(if (is Triggered \"Found\" P1) (result P1 Win))
                   (if (= 1 1) (result P1 Loss))}})"
        ),
    )
}

/// The first player looks for a piece on two sites that look empty. The game has stacks, so that a
/// legal move says at which level it finds something.
fn search_for(site: i32) -> (Match, MatchTrial) {
    row(
        2,
        2,
        &format!(
            "(start {{(place \"Ball2\" {site}) (set Hidden (sites {{{site}}}) to:P1)}})
             (play (or (move Select (from (sites Board)))
                       (if (= 0 1) (move Add (to (sites Board)) stack:True))))
             (end {{(if (= (what at:(last To)) (id \"Ball2\")) (result Mover Win))
                   (if (= 1 1) (result Mover Loss))}})"
        ),
    )
}

#[test]
fn legal_moves_do_not_give_away_what_is_hidden() {
    let taking = [ambush("Ball2", "Disc2"), ambush("Disc2", "Ball2")];
    let finding = [search_for(0), search_for(1)];
    for [(game, one), (_, two)] in [taking, finding] {
        assert_ne!(one.legal(), two.legal());
        let choices: Vec<_> = (0..12)
            .map(|seed| [&one, &two].map(|trial| choice(&game, trial, seed, 20_000)))
            .collect();
        assert!(choices.iter().all(|[one, two]| one == two), "{choices:?}");
        assert!(choices.iter().any(|&choice| choice != choices[0]), "{choices:?}");
    }
}

#[test]
fn a_position_that_is_made_up_has_the_same_pieces() {
    let (game, trial) = row(
        2,
        9,
        "(start {(place \"Ball1\" 0) (place \"Ball2\" 1) (place \"Disc2\" 2) (place \"Disc2\" 3)
                 (place \"Ball2\" 7) (set Hidden (sites {2 3 4}) to:P1)
                 (set Hidden What (sites {1 7}) to:P1)})
         (play (move Add (to (sites Empty)))) (end (if (is Full) (result Mover Win)))",
    );
    let pieces = |trial: &MatchTrial| -> Vec<i32> {
        (0..9).map(|site| trial.play().state.what(SiteType::Cell, site)).collect()
    };
    let real = pieces(&trial);
    let mut places = std::collections::BTreeSet::new();
    for seed in 0..40 {
        let other = look_alike(&game, &trial, 1, &mut Seeded(seed)).expect("another position");
        let mut found = pieces(&other);
        assert_eq!([found[0], found[1], found[7]], [real[0], real[1], real[7]]);
        places.extend((0..9).filter(|&site| found[site] == real[2]));
        found.sort_unstable();
        let mut wanted = real.clone();
        wanted.sort_unstable();
        assert_eq!(found, wanted);
        let owned = |trial: &MatchTrial| trial.play().state.owned.sites(2).len();
        assert_eq!(owned(&other), owned(&trial));
    }
    assert_eq!(places.into_iter().collect::<Vec<_>>(), [2, 3, 4, 5, 6, 8]);
}

#[test]
fn a_move_that_the_rules_cannot_carry_out_is_avoided() {
    let (game, trial) = row(
        2,
        3,
        "(play (move Add (to (sites Empty)) (then (if (!= (last To) 1) (set Score P1 (/ 1 0))))))
         (end (if (is Full) (result Mover Win)))",
    );
    for seed in 0..5 {
        assert_eq!(choice(&game, &trial, seed, 20_000), 1);
    }
    // With nothing to look forward to it stops by itself.
    assert!(think(&game, &trial, 1, u64::MAX).best(&game, &trial).is_some());
}

/// Only the setup is random, so what an opponent can answer is certain.
#[test]
fn an_opponent_is_stopped_after_a_random_setup() {
    let (game, trial) = row(
        2,
        9,
        "(start (place Random (sites {7 8}) {\"Disc1\"}))
         (play (move Add (to (sites Empty))))
         (end {(if (and (= (mover) 2) (= (last To) 4)) (result P2 Win))
               (if (is Full) (result Mover Draw))})",
    );
    assert!(game.game(&trial).random);
    let search = think(&game, &trial, 1, WORK);
    let legal = trial.legal();
    assert!((0..legal.len()).all(|at| search.guard.is_unsafe(at) == (legal[at].to != 4)));
}

/// Chance that presses a flag after a number of draws.
struct Interrupting {
    chance: Seeded,
    left: u32,
    flag: CancelFlag,
}

impl Chance for Interrupting {
    fn below(&mut self, bound: u32) -> u32 {
        match self.left.checked_sub(1) {
            Some(left) => self.left = left,
            None => self.flag.cancel(),
        }
        self.chance.below(bound)
    }

    fn unit(&mut self) -> f64 {
        self.chance.unit()
    }

    fn fork(&self) -> Box<dyn Chance> {
        self.chance.fork()
    }
}

#[test]
fn a_search_can_be_stopped_at_any_point_and_go_on() {
    let dice = "(game \"Test\" (players 2) (equipment {(board (rectangle 1 7)) (dice d:2 num:1)
        (piece \"Ball\" Each)}) (rules (play (do (roll) next:(move Add (to (sites Empty)))))
        (end (if (is Full) (result Mover Win)))))";
    let puzzle = "(play (move Add (to (sites Empty))))
        (end {(if (and (is Full) (= (last To) 0)) (result P1 Win)) (if (is Full) (result P1 Loss))})";
    for (game, trial) in [build(dice), ambush("Ball2", "Disc2"), row(1, 5, puzzle)] {
        for left in 0..60 {
            let mut search = Search::new(1);
            let flag = CancelFlag::new();
            let mut chance = Interrupting { chance: Seeded(3), left, flag: flag.clone() };
            search.think(&game, &trial, &mut chance, 20_000, &flag);
            let helps = |search: &Search| {
                search.best(&game, &trial).is_some_and(|best| trial.legal()[best].mover == 1)
            };
            assert!(helps(&search) || walk::is_puzzle(game.game(&trial)));
            search.think(&game, &trial, &mut Seeded(4), 20_000, &CancelFlag::new());
            assert!(helps(&search));
        }
    }
}

#[test]
fn a_puzzle_of_many_dead_ends_is_followed_to_its_end() {
    let (game, trial) =
        row(1, 40, "(play (move Add (to (sites Empty)))) (end (if (= 1 1) (result P1 Loss)))");
    let search = think(&game, &trial, 1, 1_000_000);
    assert!(search.tree.is_exhausted());
    assert_eq!(search.best(&game, &trial), None);
}

#[test]
fn sixteen_players_take_wins_and_stop_the_next_one() {
    let rules = |winner: i32| {
        format!(
            "(play (move Add (to (sites Empty))))
             (end {{(if (and (= (mover) {winner}) (= (last To) 11)) (result Mover Win))
                   (if (is Full) (result Mover Draw))}})"
        )
    };
    for winner in [1, 2] {
        let (game, trial) = row(16, 20, &rules(winner));
        assert_eq!(choice(&game, &trial, 1, WORK), 11);
    }
}

#[test]
fn a_winning_move_is_found_among_thousands() {
    let (game, trial) = build(
        "(game \"Test\" (players 2) (equipment {(board (square 50)) (piece \"Ball\" Each)})
         (rules (play (move Add (to (sites Empty))))
                (end (if (= (last To) 2499) (result Mover Win)))))",
    );
    assert_eq!(trial.legal().len(), 2_500);
    // The least work gives a legal move too.
    for work in [0, 1] {
        assert!(think(&game, &trial, 1, work).best(&game, &trial).is_some());
    }
    assert_eq!(choice(&game, &trial, 1, 50_000_000), 2_499);
}

#[test]
fn there_is_nothing_to_choose_once_a_game_is_over() {
    let (game, mut trial) =
        row(2, 4, "(play (move Add (to (sites Empty)))) (end (if (= 1 1) (result Mover Win)))");
    game.apply(&mut trial, 0, &mut Seeded(0), &Budget::unlimited()).expect("a legal move");
    let mut search = Search::new(1);
    search.think(&game, &trial, &mut Seeded(1), u64::MAX, &CancelFlag::new());
    assert_eq!((search.best(&game, &trial), search.playouts()), (None, 0));
}

/// The rules may give a move to another player than the one whose turn it is, as Java does.
#[test]
fn a_move_that_names_another_player_belongs_to_the_one_whose_turn_it_is() {
    let (game, trial) = row(
        2,
        4,
        "(start (place \"Ball1\" 0))
         (play (move (from (sites Occupied by:All)) (to (sites Empty)) P2))
         (end (if (= (last To) 3) (result P1 Win)))",
    );
    assert!(trial.legal().iter().all(|m| m.mover == 2));
    let search = think(&game, &trial, 1, WORK);
    let best = search.best(&game, &trial).expect("a move");
    assert_eq!(trial.legal()[best].to, 3);
}

/// Whoever owns the last cell wins, and the second player may swap sides after the first move.
#[test]
fn sides_are_swapped_when_the_other_side_is_better() {
    let (game, mut trial) = row(
        2,
        5,
        "(meta (swap)) (play (move Add (to (sites Empty))))
         (end {(if (and (is Full) (= (who at:4) 1)) (result P1 Win)) (if (is Full) (result P2 Win))})",
    );
    let opened = |site| {
        let mut trial = trial.clone();
        let first = trial.legal().iter().position(|m| m.to == site).expect("a cell");
        game.apply(&mut trial, first, &mut Seeded(0), &Budget::unlimited()).expect("a legal move");
        trial
    };
    let (taken, missed) = (opened(4), opened(0));
    for seed in 0..5 {
        let best = think(&game, &taken, seed, WORK).best(&game, &taken).expect("a move");
        assert!(taken.legal()[best].is_swap());
        assert_eq!(choice(&game, &missed, seed, WORK), 4);
    }
    // After the swap the first one goes on as the second player, who has lost the last cell.
    trial = taken;
    let swap = trial.legal().iter().position(Move::is_swap).expect("the offer to swap");
    game.apply(&mut trial, swap, &mut Seeded(0), &Budget::unlimited()).expect("a legal move");
    assert_eq!((worth::mover(&trial), trial.player_at(1)), (1, 2));
    while !trial.is_over() {
        game.apply(&mut trial, 0, &mut Seeded(0), &Budget::unlimited()).expect("a legal move");
    }
    assert!(worth::is_won(&trial, 2) && worth::is_beaten(&trial, 1));
    assert_eq!(worth::of(&game, &trial), [0.0, 0.0, 1.0]);
}

/// The first player may swap sides and then sees the others win or not.
#[test]
fn a_swap_that_wins_or_loses_at_once_is_noticed() {
    let rules = |winner: i32| {
        format!(
            "(play (or (move Swap Players P1 P2) (move Add (to (sites Empty)))))
             (end (if (= 1 1) (result P{winner} Win)))"
        )
    };
    for (winner, swaps) in [(2, true), (1, false)] {
        let (game, trial) = row(2, 9, &rules(winner));
        let best = think(&game, &trial, 1, WORK).best(&game, &trial).expect("a move");
        assert_eq!(trial.legal()[best].is_swap(), swaps, "player {winner} wins");
    }
}

/// Once there are two pieces, the legal moves take far more work to list than the search allows.
#[test]
fn a_move_that_takes_too_much_work_is_left_out() {
    let (game, trial) = row(
        2,
        6,
        "(play (or (move Add (to (sites Empty)))
                   (if (>= (count Moves) 1) (forEach Value min:0 max:20000000
                       (if (= (value) -1) (move Pass))))))
         (end (if (is Full) (result Mover Win)))",
    );
    let mut search = Search::new(1);
    let mut chance = Seeded(1);
    for _ in 0..20 {
        search.think(&game, &trial, &mut chance, 1, &CancelFlag::new());
        assert!(search.credit > -5_000_000, "{}", search.credit);
        search.credit = 0;
    }
    assert!(search.playouts() > 0);
    assert!((0..6).all(|at| !search.guard.is_unsafe(at)));
    assert!(search.best(&game, &trial).is_some());
}

#[test]
fn a_match_of_games_where_all_move_together_is_played_to_its_end() {
    let budget = Budget::unlimited();
    let parse = |text: &str| match_game(text, &budget).unwrap_or_else(|why| panic!("{why:?}"));
    let round = parse(
        "(game \"Round\" (players 2) (mode Simultaneous) (equipment {(board (rectangle 1 4))
         (piece \"Ball\" Each)}) (rules (play (or (move Select (from (sites {0 1})) P1)
         (move Select (from (sites {2 3})) P2))) (end (if (= 1 1) (result P2 Win)))))",
    );
    let equipment = Equipment::build(&round, &budget).expect("equipment").into();
    let round = Game::compile(&round, equipment, &|_| None, &mut Seeded(0), &budget);
    let rounds = parse(
        "(match \"Test\" (players 2) (games {(subgame \"Round\" next:0)})
         (end (if (= (count Trials) 3) (result P2 Win))))",
    );
    let game = Match::compile(&rounds, vec![round.expect("a round")], &|_| None).expect("a match");
    let mut trial = game.start(&mut Seeded(0), &budget).expect("a match that starts");
    for _ in 0..3 {
        let choices = [1, 2].map(|player| {
            let mut search = Search::new(player);
            search.think(&game, &trial, &mut Seeded(1), 5_000, &CancelFlag::new());
            assert!(search.playouts() > 1);
            search.best(&game, &trial).expect("a move")
        });
        game.apply_together(&mut trial, &choices, &mut Seeded(0), &budget).expect("both moves");
        assert_eq!((trial.is_over(), trial.legal().len()), (false, 1));
        game.apply_together(&mut trial, &[0], &mut Seeded(0), &budget).expect("the next round");
    }
    assert!(trial.is_over() && worth::is_won(&trial, 2));
}
