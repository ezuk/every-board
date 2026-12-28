//! Asking for the moves to one site gives the same moves as asking for all of them.

use super::{First, follow};
use crate::budget::Budget;
use crate::chance::Chance;
use crate::equipment::Equipment;
use crate::game::Game;
use crate::language::match_game;
use crate::play::Play;
use crate::rules::{Context, Moves, Vars};
use crate::site::SiteType;

fn game(text: &str) -> Game {
    let budget = Budget::unlimited();
    let call = match_game(text, &budget).unwrap_or_else(|problem| panic!("{problem:?}"));
    let equipment = Equipment::build(&call, &budget).expect("equipment").into();
    Game::compile(&call, equipment, &|_| None, &mut First, &budget).expect("a game that compiles")
}

/// Chance that never gives the same number twice in a row.
struct Count(u32);

impl Chance for Count {
    fn below(&mut self, bound: u32) -> u32 {
        self.0 += 1;
        self.0 % bound.max(1)
    }

    fn unit(&mut self) -> f64 {
        self.0 += 1;
        1.0 / f64::from(self.0)
    }

    fn fork(&self) -> Box<dyn Chance> {
        Box::new(Self(self.0))
    }
}

/// Asks the rules something on a copy of the game.
fn ask<T>(game: &Game, play: &Play, vars: &Vars, ask: impl Fn(&mut Context<'_>) -> T) -> T {
    let (mut play, mut chance, budget) = (play.clone(), Count(0), Budget::unlimited());
    let vars = vars.clone();
    ask(&mut Context { game, play: &mut play, chance: &mut chance, budget: &budget, vars })
}

/// Compares one rule, seen from the site in `vars`, for every target.
fn compare(game: &Game, play: &Play, rule: &Moves, vars: &Vars, targets: i32) -> usize {
    let all = ask(game, play, vars, |ctx| rule.generate(ctx));
    for target in 0..targets {
        let wanted: Vec<_> = all.iter().filter(|m| m.to == target).cloned().collect();
        let mut near = ask(game, play, vars, |ctx| rule.moves_to(target, ctx));
        near.retain(|m| m.to == target);
        assert_eq!(near, wanted, "moves to {target} from {}", vars.from);
        let reached = ask(game, play, vars, |ctx| rule.can_move_to(target, ctx));
        assert_eq!(reached, !wanted.is_empty(), "a move to {target} from {}", vars.from);
    }
    all.len()
}

/// Plays a while and compares the rules of the mover and of every piece in each position.
fn agrees(text: &str) {
    let game = game(text);
    let budget = Budget::unlimited();
    let mut trial = game.start(&mut Count(0), &budget).expect("a game that starts");
    let targets = game.equipment.board.topology.elements(game.default_site).len() as i32;
    let mut found = 0;
    for turn in 0..40 {
        if trial.legal().is_empty() {
            break;
        }
        let play = trial.play().clone();
        // As while looking for a threat, when sets of sites may be asked about one site at a time.
        let vars = Vars { testing_threats: true, ..Vars::default() };
        let mover = play.state.turn.mover as i32;
        found += compare(&game, &play, game.moves_of(mover, &play), &vars, targets);
        for from in 0..targets {
            let what = play.state.what(SiteType::Cell, from);
            if let Some(Some(rule)) = game.piece_moves.get(what as usize) {
                found += compare(&game, &play, rule, &Vars { from, ..vars.clone() }, targets);
            }
        }
        let choice = (turn * 7 + 3) % trial.legal().len();
        game.apply(&mut trial, choice, &mut Count(0), &budget).expect("a legal move");
    }
    assert!(found > 30, "only {found} moves compared");
}

/// A game of two players with pieces that move by these rules.
fn with_pieces(rule: &str) -> String {
    format!(
        r#"(game "Targets" (players 2)
  (equipment {{(board (square 6)) (piece "Stone" Each {rule})}})
  (rules (start {{(place "Stone1" (sites Bottom)) (place "Stone2" (sites Top))
                  (place "Stone1" 14) (place "Stone2" 21)}})
    (play (forEach Piece))
    (end (if (no Moves Next) (result Mover Win)))))"#
    )
}

#[test]
fn hops_and_steps_to_one_site() {
    agrees(&with_pieces(
        r#"(or
            (move Hop (between if:(not (is Empty (between))) (apply (remove (between))))
                (to if:(is Empty (to))))
            (move Step (to if:(is Empty (to))) (then (addScore Mover 1))))"#,
    ));
}

/// Which piece can be jumped depends on where the line before it led to.
#[test]
fn hops_that_ask_where_another_line_went() {
    agrees(&with_pieces(
        r#"(or
            (move Hop (between if:(and (is Occupied (between)) (not (is Friend (who at:(to))))))
                (to if:(not (is Friend (who at:(to))))))
            (move Hop (between if:(and (is Occupied (between)) (not (is In (sites Inner)))))
                (to if:(is Empty (to)))))"#,
    ));
}

#[test]
fn slides_and_leaps_to_one_site() {
    agrees(&with_pieces(
        r#"(or
            (move Slide Orthogonal (to if:(is Enemy (who at:(to))) (apply (remove (to)))))
            (move Leap {{F F R F} {F F L F}} (to if:(not (is Friend (who at:(to)))))))"#,
    ));
}

#[test]
fn moves_from_a_set_of_sites_to_one_site() {
    agrees(&with_pieces(
        r#"(move (from (from)) (to (forEach (difference (sites Around (from)) (sites {0 1}))
            if:(is Empty (site))) (apply (remove (to)))))"#,
    ));
}

/// A list of a region that can change gives what it was at first, unlike a question about one site.
#[test]
fn moves_to_a_region_that_changes() {
    let pieces = with_pieces(
        "(or (move Step (to if:(is Empty (to)))) (move (from (from)) (to (sites P1))))",
    );
    let home = r#"(regions "Home" P1 (forEach (sites Board) if:(is Occupied (site))))"#;
    agrees(&pieces.replace("(piece ", &format!("{home} (piece ")));
}

/// Where the second piece may go depends on where the first one went.
#[test]
fn moves_from_sites_that_ask_where_the_piece_before_went() {
    agrees(&with_pieces(
        r#"(move (from (sites Occupied by:Mover) if:(or (= (to) -1) (= 0 (% (to) 2))))
            (to (sites Around (from)) if:(is Empty (to))))"#,
    ));
}

/// Lines have a `(to)` of their own. The one that they start from may still be the last destination.
#[test]
fn moves_to_the_sites_of_lines() {
    for start in ["(from)", "(max 0 (to))"] {
        agrees(&with_pieces(&format!(
            "(move (from (sites Occupied by:Mover)) (to (sites Direction from:{start} Orthogonal
                stop:(is In (to) (sites Direction from:(to) stop:(is Occupied (to)))))
                if:(is Empty (to))))"
        )));
    }
}

#[test]
fn turning_moves_to_one_site() {
    agrees(&with_pieces(
        r#"(forEach Direction Orthogonal (between (range 1 4) if:(is Empty (to)))
            (to if:(is Empty (to))
                (apply (forEach Direction (from (to)) Diagonal
                    (to if:(is Empty (to)) (apply (fromTo (from (from)) (to (to))))))))
            (then (addScore Mover 1)))"#,
    ));
}

/// The test of the sites in between can ask for `(to)`, which is then still the one of the line before.
#[test]
fn turning_moves_that_ask_where_another_line_went() {
    agrees(&with_pieces(
        r#"(forEach Direction Orthogonal (between (range 2 4) if:(!= 1 (% (to) 3)))
            (to (apply (fromTo (from (from)) (to (to))))))"#,
    ));
}

#[test]
fn moves_that_need_something_afterwards_to_one_site() {
    agrees(&with_pieces(r#"(do (move Step (to if:(is Empty (to)))) ifAfterwards:(is Empty 14))"#));
}

/// How long a turn can go on is worked out once at each step. A build with checks compares that with
/// working it out anew.
#[test]
fn turns_that_go_on_as_long_as_possible() {
    let pieces = with_pieces(
        r#"(or
            (move Hop (between if:(is Enemy (who at:(between))) (apply (remove (between))))
                (to if:(is Empty (to))) (then (moveAgain)))
            (if (not (is Prev Mover)) (move Step (to if:(is Empty (to))))))"#,
    );
    agrees(&pieces.replace("(play (forEach Piece))", "(play (max Moves (forEach Piece)))"));
}

/// Such a turn can also depend on what the rule around it was looking at.
#[test]
fn turns_that_go_on_as_long_as_possible_for_each_value() {
    let hops = r#"(or
        (move Hop (between if:(is Enemy (who at:(between))) (apply (remove (between))))
            (to if:(is Empty (to))) (then (moveAgain)))
        (if (and (= (value) 1) (not (is Prev Mover))) (move Step (to if:(is Empty (to))))))"#;
    let play = "(play (or (forEach Value min:1 max:2 (max Moves (forEach Piece))) \
                (if (= (value) 2) (move Step (from (sites Occupied by:Mover)) (to if:(is Empty (to)))))))";
    agrees(&with_pieces(hops).replace("(play (forEach Piece))", play));
}

/// The stone on top of the stack can only go to the corner because it looked at the levels of its
/// neighbour before, on the way to another site.
#[test]
fn a_threat_that_depends_on_the_level_of_another_stack() {
    let text = r#"(game "Stack" (players 2)
        (equipment {(board (square 3)) (piece "Stone" Each (or
            (move Step Orthogonal (to if:(is Enemy (who at:(to)))
                (apply (forEach Level (to) (remove (to) level:(level))))))
            (if (= (level) 0) (move Step Diagonal (to if:(is Empty (to)))))))})
        (rules (start {(place "Stone1" 3) (place Stack "Stone2" 4 count:2)})
            (play (if (is Threatened (id "Stone" Mover) at:0 (forEach Piece top:True))
                (move Pass) (forEach Piece)))
            (end (if (no Moves Next) (result Mover Win)))))"#;
    follow(text, &[("P", 0)], None);
}

/// Rules that Java leaves traces of, and a later rule that sees them.
#[test]
fn rules_that_leave_traces_are_not_passed_over() {
    let rules = [
        // The level that a step looked at, for the rule after it and for whoever asked.
        "(move Step (to if:(is Enemy (who at:(to)))
            (apply (forEach Level (to) FromBottom (remove (to) level:(level))))))",
        // The site that a line went through.
        "(if (is Line 2 Orthogonal through:(from) what:(id \"Stone\" Next))
            (move Step (to if:(is Empty (to)))))",
        // The site on which nothing could be added.
        "(add (to (from) if:(is Empty (to))))",
        // Where a piece is that cannot go.
        "(move Step (from 14 if:(is Empty (from))) (to))",
        // The group for which something does not hold.
        "(move Step (to if:(all Groups Orthogonal if:(= 1 (count Sites in:(sites))))))",
        // The same in a rule that a region is made of.
        "(move Step (to if:(is In (to) (sites P1))))",
        // Whatever the rules leave that follow from the last move.
        "(move Step (to if:(is In (to) (sites LastTo))))",
        // Who is stuck.
        "(move Step (to if:(and (is Empty (to)) (no Moves Next))))",
    ];
    let home = r#"(regions "Home" P1 (if (all Groups Orthogonal if:(= 1 (count Sites in:(sites))))
        (sites Empty) (sites Top)))"#;
    for rule in rules {
        let pieces = with_pieces(&format!(
            "(or {{ {rule} (if (is Even (+ (to) (level))) (move Step Orthogonal (to if:(is Empty (to))))) \
              (if (= (from) 14) (move Step Diagonal (to if:(is Empty (to))))) }})"
        ));
        let pieces = pieces.replace("(piece ", &format!("{home} (piece "));
        agrees(&pieces.replace(r#"(place "Stone2" 21)"#, r#"(place Stack "Stone2" 21 count:3)"#));
    }
}

/// A set of sites that is asked about one site at a time leaves the same traces as the whole set.
#[test]
fn sets_of_sites_leave_traces_too() {
    let level = "(is Line 2 Orthogonal through:(site) what:(id \"Stone\" Next))";
    let sets = [
        format!("(union (sites Occupied by:Mover) (forEach (sites Board) if:{level}))"),
        format!("(difference (sites Board) (forEach (sites Empty) if:{level}))"),
        format!("(sites To (move Step (from (from)) (to if:{level})))"),
        format!("(sites Around (from) if:{level})"),
        format!("(sites Direction from:(from) Orthogonal stop:{level})"),
        format!("(sites Group at:(from) if:{level})"),
    ];
    for set in sets {
        agrees(&with_pieces(&format!(
            "(or (if (is In (- 20 (from)) {set}) (move Step (to if:(is Empty (to)))))
                (if (is Even (+ (to) (from))) (move Step Orthogonal (to if:(is Empty (to))))))"
        )));
    }
}

/// Asking about one site draws as many random numbers as a list of them all.
#[test]
fn sets_of_sites_that_depend_on_chance() {
    let pieces = with_pieces(
        "(move Step (to if:(or (is Empty (to)) \
            (is In (to) (sites Occupied by:Mover container:(value Random (range 0 0)))))))",
    );
    agrees(&pieces.replace("(piece ", r#"(tile "Long" Shared {F}) (piece "#));
}

/// A walk may keep its steps for the next one only if they do not depend on who asks. Sets of
/// sites asked about one at a time keep none, so they show whether the ones built at once are right.
#[test]
fn steps_that_are_kept_are_those_that_would_be_taken_anew() {
    for open in ["(is Empty (to))", "(or (is Empty (to)) (= (to) (site)))"] {
        agrees(&with_pieces(&format!(
            r#"(move (from) (to (forEach (sites Board) if:(and (is Empty (site))
                (> 4 (count Steps Orthogonal (step Orthogonal (to if:{open})) (from) (site)))))))"#
        )));
    }
}

/// The table of sites in line says what the radials say, and every step of a site is in line.
#[test]
fn the_table_of_sites_in_line_agrees_with_the_radials() {
    let boards = [
        "(square 6)",
        "(hex 4)",
        "(tri 5)",
        "(concentric {1 8 8})",
        "(spiral turns:3 sites:40)",
        "(rectangle 3 9) largeStack:True",
    ];
    for shape in boards {
        let text = with_pieces("(move Step (to if:(is Empty (to))))");
        let game = game(&text.replace("(square 6)", shape));
        let board = &game.equipment.board.topology;
        for kind in SiteType::ALL {
            let count = board.elements(kind).len() as i32;
            for from in 0..count {
                for to in 0..count {
                    let joined =
                        board.all_radials(kind, from).any(|r| r.sites()[1..].contains(&to));
                    assert_eq!(board.in_line(kind, from, to), joined, "{shape} {from} {to}");
                }
                for step in board.steps(kind, from).iter().filter(|step| step.kind() == kind) {
                    let to = step.to();
                    assert!(board.in_line(kind, from, to), "{shape}: a step {from} {to}");
                }
            }
        }
    }
}
