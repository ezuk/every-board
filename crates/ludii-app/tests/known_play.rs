//! What is known about famous games from their rules and from mathematics, not from Java. A mistake
//! that Java and this version share would show here.

#![allow(clippy::unwrap_used, reason = "a test may stop at the first problem")]

use std::collections::{BTreeMap, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};

use ludii_app::chance::Dice;
use ludii_app::load::{Loaded, Origin, load};
use ludii_core::budget::Budget;
use ludii_core::chance::Chance;
use ludii_core::game::MatchTrial;
use ludii_core::play::Move;
use ludii_core::site::SiteType;
use ludii_core::text::{Library, Selection, Source};

/// A game of the pack being played.
struct Table {
    loaded: Loaded,
    trial: MatchTrial,
    dice: Box<dyn Chance>,
}

/// Dice that show what a test says, one number after another, and then ones.
#[derive(Clone)]
struct Thrown(VecDeque<u32>);

impl Chance for Thrown {
    fn below(&mut self, _sides: u32) -> u32 {
        self.0.pop_front().unwrap_or(1) - 1
    }

    fn unit(&mut self) -> f64 {
        0.0
    }

    fn fork(&self) -> Box<dyn Chance> {
        Box::new(self.clone())
    }
}

impl Table {
    fn open(id: &str) -> Self {
        Self::with(id, &[], Box::new(Dice::new([9; 32])))
    }

    /// A game with some options chosen, played with some dice.
    fn with(id: &str, options: &[&str], mut dice: Box<dyn Chance>) -> Self {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../games");
        let mut library = Library::new();
        for file in definitions(&root.join("def")) {
            let name = file.strip_prefix(&root).unwrap().to_string_lossy().into_owned();
            library.add_definition(&name, &fs::read_to_string(&file).unwrap()).unwrap();
        }
        let text = fs::read_to_string(root.join(format!("lud/{id}.lud"))).unwrap();
        let source = Source { name: id, text: &text };
        let (map, budget) = (Dice::new([9; 32]), Budget::unlimited());
        let origin = Origin::Pack(id.into());
        let options = options.iter().map(|&option| option.to_owned()).collect();
        let selection = Selection { options, ruleset: None };
        let loaded = load(origin, source, selection, &library, map, &budget);
        let loaded = loaded.unwrap_or_else(|problem| panic!("{id}: {problem}"));
        let trial = loaded.game.start(&mut *dice, &budget).unwrap();
        Self { loaded, trial, dice }
    }

    /// The name of a place on the board, such as `E4`.
    fn name(&self, site: i32) -> String {
        let game = self.loaded.game.game(&self.trial);
        let elements = game.equipment.board.topology.elements(game.default_site);
        usize::try_from(site)
            .ok()
            .and_then(|site| elements.get(site))
            .map_or("-", |e| &e.label)
            .to_owned()
    }

    /// The legal moves as `from-to`, in alphabetical order. A pass reads `pass`.
    fn moves(&self) -> Vec<String> {
        let written = |m: &Move| match m.is_pass() {
            true => "pass".to_owned(),
            false => format!("{}-{}", self.name(m.chosen_from()), self.name(m.chosen_to())),
        };
        let mut moves: Vec<_> = self.trial.legal().iter().map(written).collect();
        moves.sort();
        moves
    }

    fn mover(&self) -> usize {
        self.trial.play().state.turn.mover
    }

    /// The owner of the top piece on a place of the board, or 0.
    fn owner(&self, name: &str) -> i32 {
        let kind = self.loaded.game.game(&self.trial).default_site;
        let state = &self.trial.play().state;
        state.who(kind, self.site(name))
    }

    /// The number of the place with a name.
    fn site(&self, name: &str) -> i32 {
        (0..)
            .take_while(|&site| self.name(site) != "-")
            .find(|&site| self.name(site) == name)
            .unwrap_or_else(|| panic!("no place is called {name}"))
    }

    /// The legal moves between two places.
    fn between(&self, from: &str, to: &str) -> Vec<usize> {
        let fits = |m: &Move| self.name(m.chosen_from()) == from && self.name(m.chosen_to()) == to;
        let legal = self.trial.legal().iter().enumerate();
        legal.filter(|(_, m)| fits(m)).map(|(at, _)| at).collect()
    }

    fn can(&self, from: &str, to: &str) -> bool {
        !self.between(from, to).is_empty()
    }

    fn play(&mut self, choice: usize) {
        let budget = Budget::unlimited();
        self.loaded.game.apply(&mut self.trial, choice, &mut *self.dice, &budget).unwrap();
    }

    /// Plays moves such as `E2-E4`, or places a piece with `E4`.
    fn go(&mut self, moves: &str) {
        for text in moves.split_whitespace() {
            let (from, to) = text.split_once('-').unwrap_or((text, text));
            let choices = self.between(from, to);
            assert_eq!(choices.len(), 1, "{text} in {moves}");
            self.play(choices[0]);
        }
    }

    /// Puts a piece on a place, wherever it comes from.
    fn put(&mut self, to: &str) {
        let legal = self.trial.legal().iter();
        let choice = legal.map(|m| self.name(m.chosen_to())).position(|name| name == to);
        self.play(choice.unwrap_or_else(|| panic!("nothing can go to {to}")));
    }

    /// How many pieces there are on every place, in all containers.
    fn counts(&self) -> impl Iterator<Item = i32> {
        let state = &self.trial.play().state;
        let game = self.loaded.game.game(&self.trial);
        (0..game.equipment.total_default_sites() as i32).map(move |site| {
            let index = state.container_index(None, site);
            // Only a board has places other than cells.
            let kind = if index == 0 { game.default_site } else { SiteType::Cell };
            state.container(index).map_or(0, |container| container.count(Some(kind), site))
        })
    }

    /// The position after a move. The game itself stays where it is.
    fn after(&self, trial: &MatchTrial, choice: usize) -> MatchTrial {
        let (mut next, mut dice) = (trial.clone(), self.dice.fork());
        self.loaded.game.apply(&mut next, choice, &mut *dice, &Budget::unlimited()).unwrap();
        next
    }

    /// How many different ways there are to play this many moves.
    fn ways(&self, moves: usize) -> usize {
        self.ways_from(&self.trial, moves)
    }

    fn ways_from(&self, trial: &MatchTrial, moves: usize) -> usize {
        let choices = trial.legal().len();
        if moves == 1 {
            return choices;
        }
        (0..choices).map(|choice| self.ways_from(&self.after(trial, choice), moves - 1)).sum()
    }
}

fn definitions(folder: &Path) -> Vec<PathBuf> {
    let paths = fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().path());
    let mut files: Vec<_> = paths
        .flat_map(|path| if path.is_dir() { definitions(&path) } else { vec![path] })
        .filter(|path| path.extension().is_some_and(|extension| extension == "def"))
        .collect();
    files.sort();
    files
}

#[test]
fn noughts_and_crosses_has_as_many_games_as_mathematics_says() {
    let mut table = Table::open("board/space/line/Tic-Tac-Toe");
    assert_eq!((table.ways(1), table.ways(2)), (9, 72));
    // How the 255,168 games end, by winner. A draw is followed by two passes, always the same.
    let mut ends = BTreeMap::new();
    play_all(&table, &table.trial, &mut ends);
    assert_eq!(ends, BTreeMap::from([(None, 46_080), (Some(1), 131_184), (Some(2), 77_904)]));
    table.go("A1 B1 A2 B2 A3");
    assert!(table.trial.is_over());
}

/// Plays every possible game and counts them by winner.
fn play_all(table: &Table, trial: &MatchTrial, ends: &mut BTreeMap<Option<i32>, usize>) {
    if trial.is_over() {
        *ends.entry(trial.standing().winners.first().copied()).or_default() += 1;
    }
    for choice in 0..trial.legal().len() {
        play_all(table, &table.after(trial, choice), ends);
    }
}

#[test]
fn a_full_column_takes_no_more_pieces() {
    let table = Table::open("board/space/line/Connect Four");
    // Seven to the seventh power, less the games that put seven pieces in one column of six.
    assert_eq!(table.ways(7), 823_543 - 7);
}

#[test]
fn reversi_turns_the_right_pieces() {
    let table = Table::open("board/space/territory/Reversi");
    assert_eq!(
        (1..=7).map(|n| table.ways(n)).collect::<Vec<_>>(),
        [4, 12, 56, 244, 1_396, 8_200, 55_092]
    );
}

#[test]
fn draughts_must_capture_and_go_on_with_the_same_piece() {
    let table = Table::open("board/war/leaping/diagonal/English Draughts");
    assert_eq!((1..=4).map(|n| table.ways(n)).collect::<Vec<_>>(), [7, 49, 302, 1_469]);
    let table = Table::open("board/war/leaping/diagonal/International Draughts");
    assert_eq!((1..=4).map(|n| table.ways(n)).collect::<Vec<_>>(), [9, 81, 658, 4_265]);
}

#[test]
fn chess_has_as_many_openings_as_every_chess_program_counts() {
    let table = Table::open("board/war/replacement/checkmate/chess/Chess");
    assert_eq!((1..=4).map(|n| table.ways(n)).collect::<Vec<_>>(), [20, 400, 8_902, 197_281]);
}

#[test]
fn a_king_does_not_castle_through_check() {
    let open = |bishop| {
        let mut table = Table::open("board/war/replacement/checkmate/chess/Chess");
        table.go("E2-E4 B7-B6 G2-G3");
        table.go(bishop);
        table.go("F1-H3 H7-H6 G1-F3 H6-H5");
        table
    };
    // From A6 the bishop attacks F1, where the king would pass. From B7 it does not.
    assert!(!open("C8-A6").can("E1", "G1"));
    let mut table = open("C8-B7");
    table.go("E1-G1");
    assert!(table.can("A7", "A6"));
    table.go("A7-A6");
    assert!(table.can("F1", "E1"), "the rook has moved too");
}

#[test]
fn a_pawn_is_taken_in_passing_at_once_or_never() {
    let mut table = Table::open("board/war/replacement/checkmate/chess/Chess");
    table.go("E2-E4 A7-A6 E4-E5 D7-D5");
    assert!(table.can("E5", "D6"));
    table.go("H2-H3 H7-H6");
    assert!(!table.can("E5", "D6"));
}

#[test]
fn a_pawn_becomes_one_of_four_pieces() {
    let mut table = Table::open("board/war/replacement/checkmate/chess/Chess");
    table.go("H2-H4 G7-G5 H4-G5 H7-H6 G5-H6 A7-A6 H6-H7 A6-A5 H7-G8");
    let player = table.trial.play().state.turn.mover;
    assert_eq!((player, table.trial.legal().len()), (1, 4));
    table.play(0);
    assert_eq!(table.trial.play().state.turn.mover, 2);
}

#[test]
fn whoever_makes_a_mill_takes_a_piece() {
    let mut table = Table::open("board/space/line/Nine Men's Morris");
    let mover = |table: &Table| table.trial.play().state.turn.mover;
    let places = table.trial.legal().iter().map(|m| table.name(m.chosen_to())).collect::<Vec<_>>();
    assert_eq!(places.len(), 24);
    let corners = ["A1", "A4", "A7"];
    let others: Vec<_> = places.iter().filter(|place| !corners.contains(&place.as_str())).collect();
    for (own, other) in corners.iter().zip(others) {
        assert_eq!(mover(&table), 1);
        table.put(own);
        if *own != "A7" {
            table.put(other);
        }
    }
    // The first player goes on and can only take one of the two pieces of the other.
    assert_eq!((mover(&table), table.trial.legal().len()), (1, 2));
    table.play(0);
    assert_eq!(mover(&table), 2);
}

#[test]
fn oware_never_loses_a_seed() {
    let mut table = Table::open("board/sow/two_rows/Oware");
    assert_eq!(table.trial.legal().len(), 6);
    for turn in 0..60 {
        let seeds: i32 = table.counts().sum();
        assert_eq!(seeds, 48, "after {turn} turns");
        if table.trial.is_over() {
            break;
        }
        table.play(turn % table.trial.legal().len());
    }
}

#[test]
fn an_amazon_moves_and_shoots() {
    let table = Table::open("board/space/blocking/Amazons");
    assert_eq!(table.ways(2), 2_176);
}

/// Othello rules: a player who can place nothing has to pass, and the other goes on. The line of
/// play and the replies were worked out from the published rules, with the discs of the game file.
#[test]
fn a_reversi_player_without_a_place_has_to_pass() {
    let mut table = Table::open("board/space/territory/Reversi");
    table.go("C5 C6 C7 B7 E3 C8 A8 A6");
    let discs = |table: &Table| [1, 2].map(|player| table.trial.standing().scores[player]);
    assert_eq!((table.mover(), table.moves()), (1, vec!["pass".to_owned()]));
    assert_eq!(discs(&table), [8, 4]);
    table.play(0);
    assert_eq!((table.mover(), table.moves()), (2, vec!["C4-C4".to_owned(), "F3-F3".to_owned()]));
}

const ENGLISH: &str = "board/war/leaping/diagonal/English Draughts";

/// English draughts rules: after a capture the same man has to go on capturing while it can, even
/// if another man could capture too.
#[test]
fn only_the_man_that_captured_goes_on_capturing() {
    let mut table = Table::open(ENGLISH);
    table.go("E3-D4 F6-G5 F2-E3 G5-H4 D4-C5 B6-D4");
    // The man on H4 could take G3 and land on F2, but the turn belongs to the one on D4.
    assert_eq!((table.mover(), table.moves()), (2, vec!["D4-F2".to_owned()]));
    table.go("D4-F2");
    assert_eq!(table.mover(), 1);
}

/// English draughts rules: a man that reaches the far row is crowned, and then moves both ways.
#[test]
fn a_man_that_reaches_the_last_row_is_crowned() {
    let mut table = Table::open(ENGLISH);
    table.go("A3-B4 B6-A5 B2-A3 D6-E5 C3-D4 E5-C3 A1-B2");
    assert_eq!(table.moves(), ["C3-A1"]);
    let man = table.trial.play().state.what(SiteType::Cell, table.site("C3"));
    table.go("C3-A1");
    let king = table.trial.play().state.what(SiteType::Cell, table.site("A1"));
    assert!(king != man && table.owner("A1") == 2, "{man} stayed {king}");
    // The crowned man may leave the last row, which only goes backwards for a man.
    table.go("B4-C5");
    assert!(table.moves().contains(&"A1-B2".to_owned()), "{:?}", table.moves());
}

/// The same jumps under three sets of Alquerque rules. In the first a turn is one jump, in the
/// second the same piece may go on or stop, and in the third it has to go on.
#[test]
fn the_ruleset_decides_whether_the_same_piece_goes_on() {
    let after = |rules: &str| {
        let option = format!("Play Rules/{rules}");
        let dice = Box::new(Dice::new([9; 32]));
        let mut table = Table::with("board/war/leaping/lines/Alquerque", &[&option], dice);
        table.go("B2-C3 D4-B2 D2-C3 B2-D2");
        (table.mover(), table.moves())
    };
    let (mover, moves) = after("No force capture no sequence");
    assert!(mover == 1 && !moves.contains(&"D2-D4".to_owned()), "{moves:?}");
    // C4 could jump to C2, but it is not the piece that has just jumped.
    let go_on = |moves: &[&str]| (2, moves.iter().map(|&m| m.to_owned()).collect::<Vec<_>>());
    assert_eq!(after("No force capture sequence allowed"), go_on(&["D2-D4", "pass"]));
    assert_eq!(after("Force capture in sequence and huff rule"), go_on(&["D2-D4"]));
}

/// Hex rules: a player wins by joining their own two sides. On the board of 3 by 3, the middle
/// line joins the sides of the first player, and means nothing for the second.
#[test]
fn only_the_owner_of_two_sides_wins_by_joining_them() {
    let open = || {
        let options = ["Board Size/3x3", "Swap Rules/Off"];
        let dice = Box::new(Dice::new([9; 32]));
        Table::with("board/space/connection/Hex", &options, dice)
    };
    let mut table = open();
    table.go("A2 A1 B2 B1 C2");
    assert!(table.trial.is_over(), "{:?}", table.moves());
    assert_eq!(table.trial.standing().winners, [1]);
    // The same three cells for the second player.
    let mut table = open();
    table.go("A1 A2 C3 B2 B1 C2");
    assert!(!table.trial.is_over(), "{:?}", table.trial.standing().winners);
    assert_eq!(["A2", "B2", "C2"].map(|cell| table.owner(cell)), [2, 2, 2]);
}

/// The point of the Backgammon board that the first player calls by a number, from 24 where its
/// last checkers start down to 1. The second player calls the same point 25 less that.
fn point(number: i32) -> i32 {
    match number {
        19.. => number - 12,
        13..=18 => number - 13,
        7..=12 => 25 - number,
        _ => 26 - number,
    }
}

/// The legal moves as the points they join, for the first player's numbering.
fn jumps(table: &Table) -> Vec<(i32, i32)> {
    let number = |site| (1..=24).find(|&n| point(n) == site).unwrap_or(0);
    let legal = table.trial.legal().iter();
    let mut jumps: Vec<_> =
        legal.map(|m| (number(m.chosen_from()), number(m.chosen_to()))).collect();
    jumps.sort_unstable();
    jumps
}

fn jump(table: &mut Table, from: i32, to: i32) {
    let fits = |m: &Move| m.chosen_from() == point(from) && m.chosen_to() == point(to);
    let choice = table.trial.legal().iter().position(fits);
    table.play(choice.unwrap_or_else(|| panic!("{from} to {to} is not legal")));
}

/// The checkers on a point, as the owner and how many.
fn checkers(table: &Table, number: i32) -> (i32, usize) {
    let kind = table.loaded.game.game(&table.trial).default_site;
    let state = &table.trial.play().state;
    (state.who(kind, point(number)), state.stack_size(kind, point(number)))
}

/// An opening of Backgammon worked out from the published rules: the start, a point that is made,
/// a blot that is hit, and a player on the bar who cannot come back in.
#[test]
fn backgammon_hits_a_blot_and_keeps_it_on_the_bar() {
    let dice = Thrown([3, 1, 2, 1, 3, 4, 5, 6, 2, 1].into());
    let mut table = Table::with("board/race/escape/Backgammon", &[], Box::new(dice));
    let start = [(24, (1, 2)), (13, (1, 5)), (8, (1, 3)), (6, (1, 5))];
    for (number, there) in start {
        assert_eq!(checkers(&table, number), there, "point {number}");
        assert_eq!(checkers(&table, 25 - number), (2, there.1), "point {}", 25 - number);
    }
    // 3 and 1: every checker of the first player moves either number, unless two or more of the
    // other side are there, as on 12.
    assert_eq!(jumps(&table), [(6, 3), (6, 5), (8, 5), (8, 7), (13, 10), (24, 21), (24, 23)]);
    jump(&mut table, 8, 5);
    jump(&mut table, 6, 5);
    assert_eq!((checkers(&table, 5), table.mover()), ((1, 2), 2));
    // 2 and 1: the second player moves both last checkers out, each then alone.
    jump(&mut table, 1, 3);
    jump(&mut table, 1, 2);
    assert_eq!((checkers(&table, 3), checkers(&table, 2)), ((2, 1), (2, 1)));
    // 3 and 4: the checker from 6 hits the blot on 3.
    jump(&mut table, 6, 3);
    assert_eq!(checkers(&table, 3), (1, 1));
    jump(&mut table, 13, 9);
    // 5 and 6 would enter on the points 5 and 6, which the first player holds.
    assert_eq!((table.mover(), table.moves()), (2, vec!["pass".to_owned()]));
}
