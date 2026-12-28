//! Deduction puzzles. The expected moves are the ones that Java gives for the same texts.

use super::First;
use crate::budget::{Budget, CancelFlag};
use crate::equipment::Equipment;
use crate::error::Error;
use crate::game::{Game, Trial};
use crate::language::match_game;
use crate::play::{Effect, Move, Place, notation};
use crate::rules::{Context, Vars};
use crate::site::SiteType;

/// A move as "S4=1" to set site 4 to 1, or "T4=1" to toggle that value.
fn short(m: &Move) -> String {
    let text = notation::write_move(m);
    let field = |name: &str| {
        let after = text.split_once(name).map_or("", |(_, rest)| rest);
        after.split([',', ']']).next().unwrap_or_default().to_owned()
    };
    let what = if text.contains("[Set:") { "S" } else { "T" };
    format!("{what}{}={}", field(",var="), field(",value="))
}

fn legal(trial: &Trial) -> Vec<String> {
    trial.legal().iter().map(short).collect()
}

/// A puzzle with the usual way of ending.
fn compile(equipment: &str, rules: &str, budget: &Budget) -> Result<Game, Error> {
    let text = format!(
        "(game \"Test\" (players 1) (equipment {{{equipment}}})
         (rules {rules} (end (if (is Solved) (result P1 Win)))))"
    );
    let unlimited = Budget::unlimited();
    let call = match_game(&text, &unlimited).unwrap_or_else(|problem| panic!("{problem:?}"));
    let equipment = Equipment::build(&call, &unlimited).expect("equipment").into();
    Game::compile(&call, equipment, &|_| None, &mut First, budget)
}

/// Plays a puzzle and checks the legal moves against Java: the first ones in full, then their
/// number at every turn, and whether the puzzle is solved at the end.
fn follow(equipment: &str, rules: &str, first: &str, counts: &[usize], chosen: &str, solved: bool) {
    let budget = Budget::unlimited();
    let game = compile(equipment, rules, &budget).expect("a game that compiles");
    let mut trial = game.start(&mut First, &budget).expect("a game that starts");
    assert_eq!(legal(&trial).join(" "), first);
    for (turn, (&count, choice)) in counts.iter().zip(chosen.split(' ')).enumerate() {
        let moves = legal(&trial);
        assert_eq!(moves.len(), count, "turn {turn}: {moves:?}");
        let at = moves.iter().position(|m| m == choice).expect("Java's move");
        game.apply(&mut trial, at, &mut First, &budget).expect("a legal move");
    }
    assert_eq!(trial.is_over(), solved);
}

/// (is Sum (hint)) over hinted regions, and (forAll Hint ...) over the same ones.
#[test]
fn hinted_regions_bound_sums_and_counts() {
    follow(
        "(board (rectangle 2 3) (values Cell (range 0 2))) (hints {(hint {0 1 2} 3) (hint {3 4 5} 2) (hint {0 3} 2)}) (regions HintRegions)",
        "(start (set {{0 1}})) (play (satisfy {(is Sum (hint)) (forAll Hint (is Count (sites {(from) (to)}) of:2 (- (hint) 1))) }))",
        "T1=0 T1=1 T1=2 S2=0 T2=0 S2=1 T2=1 S2=2 T2=2 T3=0 T3=1 T3=2 S4=0 T4=0 S4=1 T4=1 S4=2 T4=2 S5=0 T5=0 S5=1 T5=1 S5=2 T5=2",
        &[
            24, 24, 24, 24, 23, 13, 13, 13, 14, 24, 23, 22, 19, 19, 19, 20, 22, 22, 21, 22, 19, 21,
            21, 21, 21,
        ],
        "T4=2 T3=0 T5=1 T5=2 T3=2 T1=0 T2=0 T5=1 T3=2 T4=1 S2=0 S5=2 T1=0 T1=1 T2=1 S5=0 T2=2 S2=0 T4=1 S4=2 S4=0 S5=0 S4=0 S2=0 T3=2",
        false,
    );
}

/// (hint Cell at:...) is -1 where no hint starts.
#[test]
fn a_hint_is_read_from_the_site_it_starts_at() {
    follow(
        "(board (rectangle 2 2) (values Cell (range 0 1))) (hints {(hint 0 1) (hint 3 0)})",
        "(play (satisfy (forAll Cell (or (= (hint Cell at:(from)) -1) (is Count (sites {(from) 1}) of:1 (hint Cell at:(from)))))))",
        "S0=0 T0=0 S0=1 T0=1 S1=0 T1=0 T1=1 S2=0 T2=0 S2=1 T2=1 S3=0 T3=0 T3=1",
        &[14, 13, 14, 13],
        "S2=1 T2=0 S2=1 T0=0",
        true,
    );
}

/// (hint Cell at:...) gives the first of the hints that start at a site.
#[test]
fn the_first_of_two_hints_at_a_site_counts() {
    follow(
        "(board (rectangle 1 4) (values Cell (range 0 2))) (hints {(hint {1 2} 1) (hint 1 2) (hint {2 1} 2) (hint {1 3} 0)} Cell)",
        "(play (satisfy (forAll Cell (or (= (hint Cell at:(from)) -1) (is Count (sites {(from) 3}) of:1 (hint Cell at:(from)))))))",
        "S0=0 T0=0 S0=1 T0=1 S0=2 T0=2 S1=0 T1=0 S1=1 T1=1 S1=2 T1=2 S2=0 T2=0 S2=1 T2=1 S2=2 T2=2 S3=0 T3=0 S3=1 T3=1 S3=2 T3=2",
        &[24, 24, 24, 24, 18, 18, 18, 17, 19, 16, 20, 19],
        "T2=2 T1=1 T3=1 T3=2 T0=1 T2=2 S0=0 S3=1 S1=2 T3=2 S2=1 T3=2",
        true,
    );
}

/// Java compares the values at the sites named, and lets an unsettled one pass.
#[test]
fn puzzles_compare_the_values_of_sites() {
    follow(
        "(board (rectangle 1 5) (values Cell (range 1 3))) ",
        "(start (set {{1 2} {3 3}})) (play (satisfy {(forAll Cell (or (!= (from) 0) (< 0 1))) (forAll Cell (or (!= (from) 2) (> 2 3))) (all Different (sites {0 2 4}))}))",
        "S0=1 T0=1 S0=2 T0=2 S0=3 T0=3 S2=1 T2=1 S2=2 T2=2 S2=3 T2=3 S4=1 T4=1 S4=2 T4=2 S4=3 T4=3",
        &[18, 18, 18, 18, 15, 15, 18, 18, 18, 15, 15, 12, 12, 8],
        "T0=1 T4=3 T0=3 S4=2 T0=3 T4=1 T0=3 T0=1 S0=2 S0=3 S2=1 S2=2 T4=1 S4=1",
        true,
    );
}

/// (is Unique) looks only at regions that are filled.
#[test]
fn no_two_regions_may_be_filled_alike() {
    follow(
        "(board (square 2) (values Cell (range 1 2))) (regions {Rows Columns})",
        "(play (satisfy {(is Unique) (forAll Cell True)}))",
        "S0=1 T0=1 S0=2 T0=2 S1=1 T1=1 S1=2 T1=2 S2=1 T2=1 S2=2 T2=2 S3=1 T3=1 S3=2 T3=2",
        &[16, 16, 16, 16, 16, 16],
        "T0=1 T2=1 T3=1 T1=2 T3=1 S2=2",
        true,
    );
}

/// Java skips the lines of AllDirections while the first site is empty.
#[test]
fn all_directions_are_checked_through_the_first_site() {
    follow(
        "(board (square 3) (values Cell (range 0 2))) (regions {AllDirections})",
        "(play (satisfy (all Different except:0)))",
        "S0=0 T0=0 S0=1 T0=1 S0=2 T0=2 S3=0 T3=0 S3=1 T3=1 S3=2 T3=2 S6=0 T6=0 S6=1 T6=1 S6=2 T6=2 S4=0 T4=0 S4=1 T4=1 S4=2 T4=2 S8=0 T8=0 S8=1 T8=1 S8=2 T8=2 S1=0 T1=0 S1=1 T1=1 S1=2 T1=2 S2=0 T2=0 S2=1 T2=1 S2=2 T2=2 S7=0 T7=0 S7=1 T7=1 S7=2 T7=2 S5=0 T5=0 S5=1 T5=1 S5=2 T5=2",
        &[54],
        "T8=2",
        true,
    );
}

/// Java never fills in the diagonals that puzzle regions ask for, so only the corners are
/// variables.
#[test]
fn diagonals_of_a_puzzle_hold_no_sites() {
    follow(
        "(board (square 3) (values Cell (range 1 3))) (regions {Diagonals Corners})",
        "(play (satisfy {(is Sum 4) (all Different)}))",
        "T0=1 T0=2 T0=3 T2=1 T2=2 T2=3 T6=1 T6=2 T6=3 T8=1 T8=2 T8=3",
        &[12; 25],
        "T2=3 T8=1 T8=1 T8=3 T8=1 T6=1 T0=1 T2=3 T2=3 T2=1 T6=3 T0=3 T8=2 T2=1 T0=1 T6=2 T0=1 T8=1 T6=2 T6=2 T8=1 T2=2 T0=3 T2=1 T6=2",
        false,
    );
}

/// Rows and columns must all differ.
#[test]
fn a_latin_square_is_played_to_its_solution() {
    follow(
        "(board (square 2) (values Cell (range 1 2))) (regions {Columns Rows})",
        "(play (satisfy (all Different)))",
        "S0=1 T0=1 S0=2 T0=2 S2=1 T2=1 S2=2 T2=2 S1=1 T1=1 S1=2 T1=2 S3=1 T3=1 S3=2 T3=2",
        &[16, 16, 16, 16, 13, 8, 8, 7, 8, 10, 9, 6, 9],
        "T3=1 T0=1 T3=1 S1=2 T0=2 T3=1 T3=2 T3=2 S0=1 S2=2 T3=2 T3=2 S3=1",
        true,
    );
}

/// With many values a variable starts with 0 up to one less than their number. Java gives this
/// text, whose constraint names no variables, a forced pass.
#[test]
fn a_large_variable_starts_below_the_largest_value() {
    let budget = Budget::unlimited();
    let board = "(board (square 2) (values Cell (range 1 64)))";
    let game = compile(board, "(play (satisfy (all Different)))", &budget);
    let game = game.expect("a game that compiles");
    let trial = game.start(&mut First, &budget).expect("a game that starts");
    let board = trial.play().state.container(0).expect("a board");
    let values: Vec<_> = board.values(SiteType::Cell, 0).collect();
    assert_eq!(values, (0..64).collect::<Vec<_>>());
    assert_eq!(trial.legal().len(), 1);
}

/// A constraint sees the value being tried as the last move, so `(is Line ...)` looks through it.
#[test]
fn a_line_is_looked_for_through_the_value_being_tried() {
    follow(
        "(board (rectangle 1 3) (values Cell (range 0 1)))",
        "(start (set {{0 1} {1 1}})) (play (satisfy {(is Sum (sites Board) 3) (not (is Line 3 Orthogonal))}))",
        "T2=0 T2=1",
        &[],
        "",
        false,
    );
}

/// Java compares two regions only as far as the earlier one goes.
#[test]
fn a_longer_region_may_not_begin_like_an_earlier_one() {
    follow(
        "(board (rectangle 1 5) (values Cell (range 1 2))) (hints {(hint {0 1} 1) (hint {2 3 4} 1)}) (regions HintRegions)",
        "(start (set {{0 1} {1 2} {2 1}})) (play (satisfy {(is Unique) (forAll Cell True)}))",
        "S3=1 T3=1 S3=2 T3=2 S4=1 T4=1 S4=2 T4=2",
        &[8, 5],
        "S3=2 T3=1",
        true,
    );
}

/// The rows are given twice, but (is Unique) compares rows only with others of the same list.
#[test]
fn regions_are_compared_with_those_of_the_same_word() {
    follow(
        "(board (square 2) (values Cell (range 1 2))) (regions {Rows Rows})",
        "(play (satisfy {(is Unique) (forAll Cell True)}))",
        "S0=1 T0=1 S0=2 T0=2 S1=1 T1=1 S1=2 T1=2 S2=1 T2=1 S2=2 T2=2 S3=1 T3=1 S3=2 T3=2",
        &[16, 16, 16, 16],
        "T3=1 T0=1 T3=1 S2=2",
        true,
    );
}

/// A list of sites keeps a site that the author wrote twice.
#[test]
fn a_site_listed_twice_never_differs_from_itself() {
    follow(
        "(board (rectangle 1 4) (values Cell (range 1 3))) (regions {2 0 0 1}) (regions \"B\" {3 1})",
        "(play (satisfy (all Different)))",
        "S2=1 T2=1 S2=2 T2=2 S2=3 T2=3 T0=1 T0=2 T0=3 S1=1 T1=1 S1=2 T1=2 S1=3 T1=3 S3=1 T3=1 S3=2 T3=2 S3=3 T3=3",
        &[21, 21, 19, 19, 19, 19, 21, 19, 17, 17, 18, 19, 19, 16],
        "T3=1 S2=2 S2=1 T1=1 T0=1 T2=2 S3=2 S2=3 S3=2 S2=2 T3=3 T3=1 S1=1 T3=2",
        false,
    );
}

/// The sites that a constraint is about are worked out once, after the setup.
#[test]
fn the_variables_are_those_of_the_setup() {
    follow(
        "(board (rectangle 1 5) (values Cell (range 0 3)))",
        "(start (set {{1 1} {3 2}})) (play (satisfy {(is Sum (forEach (sites Board) if:(= (what at:(site)) 0)) 0) (all Different (sites {1 2}))}))",
        "S0=0 T0=0 S0=1 T0=1 S0=2 T0=2 S0=3 T0=3 T2=0 T2=1 S2=2 T2=2 S2=3 T2=3 S4=0 T4=0 S4=1 T4=1 S4=2 T4=2 S4=3 T4=3",
        &[22, 22, 22, 22, 21, 21],
        "T2=3 T0=2 T0=1 S0=1 T2=0 T2=1",
        true,
    );
}

/// Java works out a comparison of numbers that never change before the game starts.
#[test]
fn fixed_numbers_are_compared_before_any_site_has_a_value() {
    follow(
        "(board (rectangle 1 5) (values Cell (range 1 3)))",
        "(start (set {{1 2} {3 3}})) (play (satisfy {(forAll Cell (> (count Rows) (- 4 1))) (forAll Cell (>= (count Columns Cell) (- 4 1)))}))",
        "S0=1 T0=1 S0=2 T0=2 S0=3 T0=3 S2=1 T2=1 S2=2 T2=2 S2=3 T2=3 S4=1 T4=1 S4=2 T4=2 S4=3 T4=3",
        &[18],
        "T2=3",
        true,
    );
}

/// A coordinate is a fixed number, so Java never compares the values of these two sites.
#[test]
fn named_sites_and_calculations_are_fixed_numbers_too() {
    follow(
        "(board (rectangle 1 4) (values Cell (range 1 4)))",
        "(play (satisfy {(forAll Cell (< (from) (min (+ (from) 1) 3))) (< (coord \"A1\") (coord \"B1\")) (> (coord \"A1\") (mapEntry 1))} ))",
        "S0=1 T0=1 S0=2 T0=2 S0=3 T0=3 S0=4 T0=4 S1=1 T1=1 S1=2 T1=2 S1=3 T1=3 S1=4 T1=4 S2=1 T2=1 S2=2 T2=2 S2=3 T2=3 S2=4 T2=4 T3=1 T3=2 T3=3 T3=4",
        &[28, 28, 22, 22, 22, 22, 22, 22, 22, 28, 28, 28, 24, 24, 24, 15, 16, 16],
        "T3=3 S1=1 T2=3 T0=4 T3=1 T2=1 T2=1 T0=3 T1=3 T0=2 T1=4 S2=2 T1=1 T3=4 T3=2 T2=3 T0=1 T0=4",
        false,
    );
}

/// With only one value every site is settled from the start, so 0 < 1 compares equal values.
#[test]
fn sites_with_one_value_are_settled_when_fixed_numbers_are_compared() {
    follow(
        "(board (rectangle 1 3) (values Cell (range 0 0)))",
        "(play (satisfy {(forAll Cell (< 0 1)) (all Different (sites {0 1}) except:0)}))",
        "T=",
        &[1],
        "T=",
        true,
    );
}

/// While a value is tried, the turn is over: the last mover is player 1.
#[test]
fn a_tried_value_has_ended_the_turn() {
    follow(
        "(board (rectangle 1 3) (values Cell (range 1 2)))",
        "(play (satisfy {(forAll Cell (or (= (prev) 1) (= (what at:0) 2))) (forAll Cell (or (!= (count Turns) 1) (!= (what at:1) 2)))}))",
        "S0=1 T0=1 S0=2 T0=2 S1=1 T1=1 T1=2 S2=1 T2=1 S2=2 T2=2",
        &[11, 11],
        "T2=2 S1=1",
        true,
    );
}

/// While a value is tried, it counts as a move.
#[test]
fn a_tried_value_counts_as_a_move() {
    follow(
        "(board (rectangle 1 3) (values Cell (range 1 2)))",
        "(play (satisfy {(forAll Cell (if (= (counter) 3) (is Count (sites {0 1}) of:1 0)))}))",
        "T0=1 T0=2 T1=1 T1=2 T2=1 T2=2",
        &[6, 6, 6, 10, 5],
        "T0=2 T2=2 T2=2 S1=2 T2=2",
        true,
    );
}

/// With a label, HintRegions are the hints of vertices if there are any.
#[test]
fn hint_regions_with_a_label_can_be_of_vertices() {
    follow(
        "(board (square 3) {(values Cell (range 0 2)) (values Vertex (range 0 2))} use:Vertex) (hints {(hint {0 1} 1) (hint {3 4 5} 3)} Vertex) (hints {(hint {0 1} 2)} Cell) (regions \"H\" HintRegions \"x\")",
        "(play (satisfy {(is Sum Vertex \"H\" (hint)) (all Different Vertex except:0)}))",
        "S0=0 T0=0 S0=1 T0=1 T0=2 S1=0 T1=0 S1=1 T1=1 T1=2 S3=0 T3=0 S3=1 T3=1 S3=2 T3=2 S4=0 T4=0 S4=1 T4=1 S4=2 T4=2 S5=0 T5=0 S5=1 T5=1 S5=2 T5=2",
        &[28, 27, 27, 25, 25, 21, 19, 21, 19],
        "S3=0 T4=0 S0=1 T1=1 S5=1 T1=2 T1=2 S1=0 S4=2",
        true,
    );
}

/// The second phase has its own constraints, but the variables and the solution of the first.
#[test]
fn another_phase_has_its_own_constraints() {
    follow(
        "(board (rectangle 1 4) (values Cell (range 1 3)))",
        "phases:{(phase \"A\" (play (satisfy {(all Different (sites {0 1}))})) (nextPhase (= (count Moves) 3) \"B\")) (phase \"B\" (play (satisfy {(all Different (sites {1 2 3}))})))}",
        "S0=1 T0=1 S0=2 T0=2 S0=3 T0=3 S1=1 T1=1 S1=2 T1=2 S1=3 T1=3",
        &[12, 10, 10, 11, 11, 12, 12, 12, 11, 11],
        "S1=3 T0=3 S1=3 T0=2 T1=1 T1=2 T0=2 S0=3 T1=2 T1=3",
        true,
    );
}

/// The regions of a puzzle are worked out once. Running out of work halfway is an error, and the
/// next try goes the same way as always.
#[test]
fn stopping_early_leaves_nothing_half_done() {
    let board = "(board (square 3) (values Cell (range 0 1))) (regions {AllDirections Rows})";
    let rules = "(play (satisfy {(all Different except:0) (is Unique) (is Sum 1)}))";
    let whole = compile(board, rules, &Budget::unlimited()).expect("a game that compiles");
    let whole = legal(&whole.start(&mut First, &Budget::unlimited()).expect("a game that starts"));
    let (mut compiled, mut started) = (0, 0);
    for work in (0..4000).step_by(7) {
        let few = || Budget::new(work, CancelFlag::new());
        let Ok(game) = compile(board, rules, &few()) else { continue };
        compiled += 1;
        if let Ok(trial) = game.start(&mut First, &few()) {
            started += 1;
            assert_eq!(legal(&trial), whole);
        }
        let again = game.start(&mut First, &Budget::unlimited()).expect("a game that starts");
        assert_eq!(legal(&again), whole);
    }
    assert!(started > 0 && started < compiled && compiled < 572, "{started} of {compiled}");
}

/// Java has no room for negative values and changes those of other sites instead.
#[test]
fn values_below_zero_are_refused() {
    let board = "(board (rectangle 1 3) (values Cell (range -2 1)))";
    let rules = "(play (satisfy (is Sum (sites Board) 1)))";
    let problem = compile(board, rules, &Budget::unlimited()).unwrap_err();
    assert!(problem.to_string().contains("below 0"), "{problem}");
}

/// The values that may be settled are those after which every constraint holds, however few of the
/// constraints are looked at to find out.
#[test]
fn values_on_offer_are_those_that_every_constraint_allows() {
    let square = "(board (square 4) (values Cell (range 1 4)))";
    let puzzles = [
        ("(regions {Columns Rows})", "(all Different)"),
        ("(regions {AllDirections})", "(all Different)"),
        ("(regions {Columns Rows})", "{(is Sum 10) (all Different)}"),
        ("(regions {Columns Rows})", "(all Different except:(what at:0))"),
        // While site 0 is open or 2, the other lists may hold a value twice.
        (
            "(regions {Columns Rows})",
            "{ANY (if (is Count (sites {0}) of:2 1) ANY (all Different))}",
        ),
        (
            "(regions (if (is Count (sites {0}) of:2 1) (sites Row 1) (sites Row 2)))",
            "{ANY (all Different)}",
        ),
    ];
    for (regions, constraints) in puzzles {
        let budget = Budget::unlimited();
        // This names every variable and always holds.
        let constraints =
            constraints.replace("ANY", "(forAll Cell (is Count (sites {(from)}) of:9 0))");
        let rules = format!("(play (satisfy {constraints}))");
        let game = compile(&format!("{square} {regions}"), &rules, &budget).expect("a game");
        let puzzle = game.puzzle().expect("constraints");
        let mut trial = game.start(&mut First, &budget).expect("a game that starts");
        for turn in 0..60 {
            if trial.legal().is_empty() || trial.is_over() {
                break;
            }
            let mut wanted = vec![];
            for &site in trial.play().variables.iter() {
                for value in 1..=4 {
                    let (mut play, mut chance) = (trial.play().clone(), First);
                    let at = Place::new(SiteType::Cell, site);
                    play.change(&Effect::Solve { at, value }, &game.dice);
                    let vars = Vars::default();
                    let (play, chance) = (&mut play, &mut chance);
                    let mut ctx = Context { game: &game, play, chance, budget: &budget, vars };
                    if puzzle.holds(&mut ctx) {
                        wanted.push(format!("S{site}={value}"));
                    }
                }
            }
            let mut offered = legal(&trial);
            offered.retain(|m| m.starts_with('S'));
            assert_eq!(offered, wanted, "{constraints} {regions} at turn {turn}");
            let settling: Vec<usize> = (0..trial.legal().len())
                .filter(|&at| turn % 4 == 0 || short(&trial.legal()[at]).starts_with('S'))
                .collect();
            let Some(&choice) = settling.get((turn * 11 + 5) % settling.len().max(1)) else {
                break;
            };
            game.apply(&mut trial, choice, &mut First, &budget).expect("a legal move");
        }
    }
}
