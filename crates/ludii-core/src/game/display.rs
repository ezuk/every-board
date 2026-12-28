//! What the apps ask of the rules when they draw a position.

use std::cell::RefCell;

use super::Game;
use crate::budget::Budget;
use crate::chance::Chance;
use crate::error::Error;
use crate::language::{Arg, Call};
use crate::play::{Place, Play};
use crate::region::Region;
use crate::rules::{Build, Builder, Context, Int, Probes, Role, Sites, Vars, is_attacked};
use crate::site::SiteType;

/// A set of sites that only a picture asks for.
#[derive(Clone, Debug)]
pub struct Shown {
    sites: Sites,
    changes: bool,
}

impl Shown {
    /// Whether it can give other sites later in the game.
    pub fn changes(&self) -> bool {
        self.changes
    }

    /// Its sites in a position. The position stays as it is.
    pub fn sites(&self, game: &Game, play: &Play, budget: &Budget) -> Region {
        game.look_at(play, budget, |ctx| self.sites.eval(ctx))
    }
}

/// A number that only an app asks for.
#[derive(Clone, Debug)]
pub struct ShownNumber(Int);

impl ShownNumber {
    /// Its value in a position. The position stays as it is.
    pub fn value(&self, game: &Game, play: &Play, budget: &Budget) -> i32 {
        game.look_at(play, budget, |ctx| self.0.eval(ctx))
    }
}

/// Pictures use up none of the dice.
struct NoChance;

impl Chance for NoChance {
    fn below(&mut self, _bound: u32) -> u32 {
        0
    }

    fn unit(&mut self) -> f64 {
        0.0
    }

    fn fork(&self) -> Box<dyn Chance> {
        Box::new(Self)
    }
}

impl Game {
    /// Builds a rule for a set of sites that is written in the settings of the game.
    pub fn shown_sites(&self, region: &Call) -> Result<Shown, Error> {
        let sites: Sites = self.build_shown(region)?;
        let mut changes = false;
        // A region looked up by name or owner can be one of those that change.
        let is_named = |call: &Call| {
            let names = |arg: &Arg| matches!(arg, Arg::Text(_) | Arg::Word(_));
            call.name() == "Sites" && call.word().is_empty() && call.args.iter().any(names)
        };
        region.visit(&mut |call| {
            changes |= !asks_the_board(call) || is_named(call) && self.regions_change();
        });
        Ok(Shown { sites, changes })
    }

    /// Builds a rule for a number that is written in the settings of the game.
    pub fn shown_number(&self, number: &Arg) -> Result<ShownNumber, Error> {
        match number {
            Arg::Call(call) => self.build_shown(call).map(ShownNumber),
            number => self.build(number).map(ShownNumber),
        }
    }

    fn build_shown<T: Build>(&self, rule: &Call) -> Result<T, Error> {
        self.build(&Arg::Call(rule.clone()))
    }

    /// Builds a rule. It is refused if a part of it is something that no rule reads.
    fn build<T: Build>(&self, arg: &Arg) -> Result<T, Error> {
        let proposals = RefCell::default();
        let probes = Probes::default();
        let b = Builder {
            locate: &|_| None,
            players: self.equipment.players,
            default_site: self.default_site,
            prepared: true,
            listed: false,
            traces: true,
            equipment: &self.equipment,
            proposals: &proposals,
            probes: &probes,
        };
        let rule = T::build(arg, &b)?;
        let unread = arg.calls().flat_map(Call::unread).next();
        unread.map_or(Ok(rule), |(call, name)| Err(b.unread(call, name)))
    }

    fn regions_change(&self) -> bool {
        self.regions.iter().any(|region| region.changes())
    }

    /// Whether a region with a name can change during play.
    pub fn region_changes(&self, name: &str) -> bool {
        self.regions.iter().any(|region| *region.name == *name && region.changes())
    }

    /// The sites of every named region for which a test of its name and owner holds, with the owner.
    /// With `changing`, only of those that can change during play, and otherwise only of the rest.
    pub fn region_sites(
        &self,
        wanted: impl Fn(&str, i32) -> bool,
        changing: bool,
        play: &Play,
        budget: &Budget,
    ) -> Vec<(i32, Region)> {
        let regions = self.regions.iter();
        let regions = regions.filter(|r| r.changes() == changing && wanted(&r.name, r.owner));
        self.look_at(play, budget, |ctx| {
            regions.map(|region| (region.owner, region.now(ctx))).collect()
        })
    }

    /// Whether an opponent could move to the piece on a site, as `(is Threatened ...)` has it.
    pub fn threatens(&self, play: &Play, kind: SiteType, site: i32, budget: &Budget) -> bool {
        let what = play.state.what(kind, site);
        self.look_at(play, budget, |ctx| is_attacked(what, kind, site, ctx))
    }

    /// The pieces of the line, chain, ring or pattern that ended a game, if its rules ask for one.
    pub fn deciding_pieces(&self, play: &Play, budget: &Budget) -> Vec<Place> {
        if play.standing.outcome.is_none() {
            return vec![];
        }
        let ends = [&self.phase_of(play.state.turn.mover as i32, play).end, &self.end];
        self.look_at(play, budget, |ctx| {
            let mut found = ends.into_iter().flatten().map(|end| end.deciding(ctx));
            found.find(|sites| !sites.is_empty()).unwrap_or_default()
        })
    }

    /// Lets rules look at a copy of a position.
    fn look_at<T>(
        &self,
        play: &Play,
        budget: &Budget,
        look: impl FnOnce(&mut Context<'_>) -> T,
    ) -> T {
        let (mut play, vars) = (play.clone(), Vars::default());
        let mut chance = NoChance;
        look(&mut Context { game: self, play: &mut play, chance: &mut chance, budget, vars })
    }
}

/// The words of `(sites ...)` that only ask about the board.
const BOARD_SITES: &[&str] = &[
    "",
    "Angled",
    "Around",
    "Axial",
    "Board",
    "Bottom",
    "Cell",
    "Centre",
    "Column",
    "ConcaveCorners",
    "ConvexCorners",
    "Corners",
    "Direction",
    "Distance",
    "Edge",
    "Hand",
    "Horizontal",
    "Incident",
    "Inner",
    "Layer",
    "Left",
    "Major",
    "Minor",
    "Outer",
    "Perimeter",
    "Phase",
    "Right",
    "Row",
    "Side",
    "Slash",
    "Slosh",
    "Top",
    "Track",
    "Vertical",
];
/// Other rules that only ask about the board, or that work with what other rules give them.
const BOARD_RULES: &[&str] = &[
    "functions.booleans.math.",
    "functions.intArray.math.",
    "functions.ints.board.CentrePoint",
    "functions.ints.board.Column",
    "functions.ints.board.Coord",
    "functions.ints.board.HandSite",
    "functions.ints.board.Id",
    "functions.ints.board.Layer",
    "functions.ints.board.MapEntry",
    "functions.ints.board.RegionSite",
    "functions.ints.board.Row",
    "functions.ints.iterator.",
    "functions.ints.math.",
    "functions.region.foreach.",
    "functions.region.math.",
];

/// Whether a rule, without those inside it, gives the same all game. A rule that this does not know
/// may change.
fn asks_the_board(rule: &Call) -> bool {
    let turns = |arg: &Arg| match arg {
        Arg::Word(word) => Role::from_name(word.name).is_some_and(|role| {
            !matches!(role, Role::Number(_) | Role::Neutral | Role::Shared | Role::All | Role::Each)
        }),
        _ => false,
    };
    let known = match rule.path() {
        "functions.region.sites.Sites" => BOARD_SITES.contains(&rule.word()),
        path => BOARD_RULES.iter().any(|&start| path.starts_with(start)),
    };
    known && !rule.args.iter().any(turns)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::equipment::Equipment;
    use crate::language::{match_game, match_metadata};

    fn compiled(text: &str) -> Game {
        let budget = Budget::unlimited();
        let call = match_game(text, &budget).unwrap();
        let equipment = Equipment::build(&call, &budget).unwrap().into();
        Game::compile(&call, equipment, &|_| None, &mut NoChance, &budget).unwrap()
    }

    /// The rule of `(region Colour ...)` settings, one for each set of sites.
    fn shown(game: &Game, sites: &[&str]) -> Vec<Shown> {
        let settings = sites.iter().map(|sites| format!("(region Colour {sites} (colour Red))"));
        let text = format!("(metadata (graphics {{{}}}))", settings.collect::<String>());
        let metadata = match_metadata(&text, &Budget::unlimited()).unwrap().unwrap();
        let mut found = vec![];
        metadata.visit(&mut |call| {
            let rule = call.arg("regionFunction").call();
            found.extend(rule.map(|rule| game.shown_sites(rule).unwrap()));
        });
        found
    }

    const MARKING: &str = r#"(game "Marking" (players 2)
        (equipment {
            (board (square 3)) (piece "Disc" Each)
            (regions "Home" P1 (sites Bottom)) (regions "Free" (sites Empty))
        })
        (rules
            (play (move Add (to (sites Empty)) (then (remember Value "Used" (last To)))))
            (end (if (is Full) (result Mover Win)))))"#;

    #[test]
    fn only_rules_about_the_board_stay_the_same() {
        let fixed = compiled(&MARKING.replace(r#""Free" (sites Empty)"#, r#""Free" (sites Top)"#));
        let rules = [
            "(sites Corners)",
            "(expand (sites Centre) Orthogonal)",
            "(difference (sites Board) (sites {(centrePoint)}))",
            r#"(union (sites P1 "Home") (sites Around 4))"#,
            "(forEach (sites Board) if:(= (row of:(site)) 1))",
            r#"(sites (values Remembered "Used"))"#,
            "(sites Mover)",
            "(sites Occupied by:P1)",
            "(forEach (sites Board) if:(is Empty (site)))",
        ];
        let changes: Vec<bool> = shown(&fixed, &rules).iter().map(Shown::changes).collect();
        assert_eq!(changes, [false, false, false, false, false, true, true, true, true]);
        let free =
            shown(&compiled(MARKING), &[r#"(union (sites "Home") (sites "Free"))"#, "(sites P1)"]);
        assert!(free.iter().all(Shown::changes), "one of the regions changes");
    }

    #[test]
    fn a_setting_can_ask_for_what_was_remembered() {
        let game = compiled(MARKING);
        let rule = &shown(&game, &[r#"(sites (values Remembered "Used"))"#])[0];
        let budget = Budget::unlimited();
        let mut trial = game.start(&mut NoChance, &budget).unwrap();
        assert!(rule.sites(&game, trial.play(), &budget).is_empty());
        game.apply(&mut trial, 5, &mut NoChance, &budget).unwrap();
        assert_eq!(rule.sites(&game, trial.play(), &budget).iter().collect::<Vec<_>>(), [5]);
    }

    /// The deciding pieces after the moves with these numbers.
    fn after(game: &Game, moves: &[usize]) -> Vec<Place> {
        let budget = Budget::unlimited();
        let mut trial = game.start(&mut NoChance, &budget).unwrap();
        for &number in moves {
            game.apply(&mut trial, number, &mut NoChance, &budget).unwrap();
        }
        game.deciding_pieces(trial.play(), &budget)
    }

    /// Adds discs until a rule ends the game.
    fn adding(board: &str, end: &str) -> Game {
        compiled(&format!(
            r#"(game "Adding" (players 2)
            (equipment {{(board {board}) (piece "Disc" Each)
                (regions P1 {{(sites Bottom) (sites Top)}}) (regions P2 {{(sites Left) (sites Right)}})}})
            (rules (play (move Add (to (sites Empty)))) (end (if {end} (result Mover Win)))))"#
        ))
    }

    #[test]
    fn the_line_that_ended_a_game_is_known() {
        let game = adding("(square 3)", "(and (is Line 3) (= 1 1))");
        // The first player takes 8, 0, 1 and 2, and the second one 3, 4 and 6.
        assert_eq!(after(&game, &[8, 3, 0, 3]), [], "nobody has won yet");
        let numbers = |places: Vec<Place>| places.into_iter().map(|place| place.site);
        let line = after(&game, &[8, 3, 0, 2, 0, 2, 0]);
        assert_eq!(numbers(line).collect::<Vec<_>>(), [0, 1, 2]);
        // Without the last piece on 2, there is a line of empty sites from 2 to 8.
        let line = after(&game, &[0, 2, 0, 1, 0]);
        assert_eq!(numbers(line).collect::<Vec<_>>(), [0, 1, 2]);
    }

    #[test]
    fn a_line_of_stacks_names_the_levels_of_its_pieces() {
        let game = compiled(
            r#"(game "Rack" (players 2) (equipment {(board (rectangle 1 3)) (piece "Disc" Each)})
            (rules (play (move Add (to (sites Board)) stack:True))
                (end (if (is Line 3 byLevel:True) (result Mover Win)))))"#,
        );
        // The first player has the lowest pieces on 0 and 1, and the second one those on them.
        let line = after(&game, &[0, 0, 1, 1, 0, 2, 0, 1, 1, 2]);
        let levels = |place: Place| (place.site, place.level);
        assert_eq!(line.into_iter().map(levels).collect::<Vec<_>>(), [(0, 1), (1, 1), (2, 1)]);
    }

    #[test]
    fn a_chain_that_ended_a_game_has_no_piece_too_many() {
        let game = adding("(square 3)", "(is Connected Mover)");
        // The first player takes 0, 1, 4 and 7, and the second one 3, 5 and 8.
        let chain = after(&game, &[0, 2, 0, 2, 1, 3, 2]);
        assert_eq!(chain.len(), 3, "{chain:?}");
        assert!(
            [4, 7].iter().all(|&site| chain.contains(&Place::new(SiteType::Cell, site))),
            "{chain:?}"
        );
    }

    #[test]
    fn a_piece_that_may_not_move_still_gives_check() {
        // The black rook on 8 has to stay between its king on 12 and the white rook on 0.
        let text = |king: i32| {
            format!(
                r#"(game "Pinned" (players 2)
                (equipment {{(board (square 4))
                    (piece "King" Each (move Step (to if:(not (is Friend (who at:(to)))) (apply (remove (to))))))
                    (piece "Rook" Each (move Slide Orthogonal (to if:(is Enemy (who at:(to))) (apply (remove (to))))))}})
                (rules
                    (start {{(place "King1" {king}) (place "Rook1" 0) (place "King2" 12) (place "Rook2" 8)}})
                    (play (do (forEach Piece) ifAfterwards:(not (is Threatened (id "King" Mover)))))
                    (end (if (no Moves Next) (result Mover Win)))))"#
            )
        };
        let budget = Budget::unlimited();
        for (king, expected) in [(11, true), (10, true), (15, false), (7, false)] {
            let game = compiled(&text(king));
            let trial = game.start(&mut NoChance, &budget).unwrap();
            let checked = game.threatens(trial.play(), SiteType::Cell, king, &budget);
            assert_eq!(checked, expected, "a king on {king}");
        }
    }
}
