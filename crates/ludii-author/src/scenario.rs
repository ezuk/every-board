//! Tries what an author wrote down about a game: positions, moves, and what must be true then.
//!
//! A file of scenarios is plain text with one instruction on each line. `docs/AUTHOR-TOOL.md`
//! describes them all.
//!
//! ```text
//! scenario A rook is stopped by its own pieces
//!   clear
//!   put Rook1 on D4
//!   put Pawn1 on D6
//!   turn P1
//!   expect moves from D4: A4 B4 C4 E4 F4 G4 H4 D1 D2 D3 D5
//! ```
//!
//! A position is set by the same changes that moves are made of, on a game that has been set up in the
//! usual way. The engine then works out the moves as it does after any move.

use std::collections::BTreeSet;
use std::fmt::{self, Write};

use ludii_app::load::Loaded;
use ludii_core::budget::{Budget, CancelFlag};
use ludii_core::game::Flags;
use ludii_core::play::{Effect, Move, Place, Play};
use ludii_core::site::OFF;
use ludii_core::state::Secret;
use ludii_core::text::{Menu, Selection};
use serde::Serialize;

use crate::names::{Names, ends};
use crate::playing::{Playing, dice};
use crate::position::{self, answers, is_puzzle, items};
use crate::puzzle;

/// The work that one scenario may take.
const WORK: u64 = 2_000_000_000;
/// How often dice are thrown again until they show what the author wants.
const THROWS: u64 = 4_000;

/// Something to try, and what is expected of it.
#[derive(Clone, Debug)]
pub struct Scenario {
    /// What it is about.
    pub title: String,
    /// Its line in the file.
    pub line: u32,
    /// The options that it is about, as `Heading/Item`.
    pub options: Vec<String>,
    /// The ruleset that it is about.
    pub ruleset: Option<String>,
    steps: Vec<(u32, String)>,
}

/// How a scenario went.
#[derive(Clone, Debug, Serialize)]
pub struct Outcome {
    /// What it is about.
    pub title: String,
    /// Its line in the file.
    pub line: u32,
    /// How many things were expected.
    pub expected: usize,
    /// What was different.
    pub failures: Vec<Failure>,
}

/// Something that is not as the author expects.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Failure {
    /// The line in the file of scenarios.
    pub line: u32,
    /// What the line says.
    pub text: String,
    /// What is different.
    pub message: String,
    /// The position at that moment.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub position: String,
}

/// Splits a file into scenarios. The error is a line and what is wrong with it.
pub fn parse(text: &str) -> Result<Vec<Scenario>, (u32, String)> {
    let mut scenarios: Vec<Scenario> = vec![];
    for (number, line) in (1u32..).zip(text.lines()) {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (word, rest) = split_word(line);
        if word == "scenario" {
            let (options, steps) = (vec![], vec![]);
            let title = rest.trim_matches('"').to_owned();
            scenarios.push(Scenario { title, line: number, options, ruleset: None, steps });
            continue;
        }
        let Some(scenario) = scenarios.last_mut() else {
            let message = "the first line has to be 'scenario' and what it is about".to_owned();
            return Err((number, message));
        };
        match word {
            "option" => scenario.options.push(rest.trim_matches('"').to_owned()),
            "ruleset" => scenario.ruleset = Some(rest.trim_matches('"').to_owned()),
            _ => scenario.steps.push((number, line.to_owned())),
        }
    }
    if scenarios.is_empty() {
        return Err((1, "there is no scenario in this file".to_owned()));
    }
    Ok(scenarios)
}

/// The choices that go with some options and a ruleset, by name.
pub fn selection(
    menu: &Menu,
    options: &[String],
    ruleset: Option<&str>,
) -> Result<Selection, String> {
    let mut selection = Selection::default();
    let items = || menu.options.iter().flat_map(|group| &group.items);
    for wanted in options {
        let same = |item: &&ludii_core::text::OptionItem| {
            item.id.eq_ignore_ascii_case(wanted) || item.label.eq_ignore_ascii_case(wanted)
        };
        let found = items().find(same).ok_or_else(|| {
            let known: Vec<_> = items().map(|item| item.id.as_str()).collect();
            match known.as_slice() {
                [] => "this game has no options".to_owned(),
                known => format!("no option is called {wanted}. There are {}", known.join(", ")),
            }
        })?;
        selection.options.push(found.id.clone());
    }
    if let Some(wanted) = ruleset {
        let same = |name: &str| {
            let short = name.split_once('/').map_or(name, |(_, short)| short);
            name.eq_ignore_ascii_case(wanted) || short.eq_ignore_ascii_case(wanted)
        };
        let found = menu.rulesets.iter().position(|ruleset| same(&ruleset.name));
        selection.ruleset = Some(found.ok_or_else(|| {
            let known: Vec<_> = menu.rulesets.iter().map(|r| r.name.as_str()).collect();
            match &known[..] {
                [] => "this game has no rulesets".to_owned(),
                known => format!("no ruleset is called {wanted}. There are {}", known.join(", ")),
            }
        })?);
    }
    Ok(selection)
}

/// Goes to a position with the steps of a scenario, which `;` keeps apart.
pub fn arrive<'a>(loaded: &'a Loaded, steps: &str, budget: &Budget) -> Result<Playing<'a>, String> {
    let mut stage = Stage::new(loaded, budget)?;
    for step in split_outside_quotes(steps, ';').into_iter().filter(|step| !step.is_empty()) {
        stage.step(step).map_err(|message| format!("{step}: {message}"))?;
    }
    stage.settle(0)?;
    Ok(stage.now)
}

/// The instructions that set the pieces, the scores, the phases and the turn as they are now.
pub fn setup(now: &Playing<'_>) -> Vec<String> {
    let (game, names, play) = (now.game(), now.names(), now.trial.play());
    if is_puzzle(game) {
        // The answers that the puzzle gives are there from the start.
        let given = now.loaded.game.start(&mut dice(1), &Budget::new(WORK, CancelFlag::new()));
        let given = given.map(|start| answers(game, start.play())).unwrap_or_default();
        let own = answers(game, play).into_iter().filter(|answer| !given.contains(answer));
        let own: Vec<String> =
            own.map(|(at, value)| format!("{}={value}", names.place(at))).collect();
        return if own.is_empty() { vec![] } else { vec![format!("answer {}", own.join(" "))] };
    }
    let mut steps = vec!["clear".to_owned()];
    for item in position::items(game, play).iter().filter(|item| !item.is_die) {
        let place = names.place(Place::new(item.at.kind, item.at.site));
        let mut step = format!("put {} on {place}", names.piece(item.what));
        if item.count > 1 {
            let _ = write!(step, " x{}", item.count);
        }
        let more = [("state", item.state), ("value", item.value), ("turned", item.rotation)];
        for (word, number) in more.into_iter().filter(|(_, number)| *number > 0) {
            let _ = write!(step, " {word} {number}");
        }
        steps.push(step);
    }
    for player in 1..=game.equipment.players {
        let index = usize::try_from(player).unwrap_or(0);
        if game.flags.has(Flags::SCORE) {
            let score = play.standing.scores.get(index).copied().unwrap_or(0);
            steps.push(format!("score P{player} {score}"));
        }
        let phase = game.phases.get(play.state.players.phase(index));
        if let Some(phase) = phase.filter(|_| game.phases.len() > 1) {
            steps.push(format!("phase P{player} {}", phase.name));
        }
    }
    if game.equipment.players > 0 {
        steps.push(format!("turn P{}", play.state.turn.mover));
    }
    steps
}

/// Plays a scenario with a game that was loaded with its options.
pub fn run(scenario: &Scenario, loaded: &Loaded) -> Outcome {
    let budget = Budget::new(WORK, CancelFlag::new());
    let mut outcome = Outcome {
        title: scenario.title.clone(),
        line: scenario.line,
        expected: 0,
        failures: vec![],
    };
    let mut fail = |line: u32, text: &str, message: String, position: String| {
        outcome.failures.push(Failure { line, text: text.to_owned(), message, position });
    };
    let mut stage = match Stage::new(loaded, &budget) {
        Ok(stage) => stage,
        Err(message) => {
            fail(scenario.line, &scenario.title, message, String::new());
            return outcome;
        }
    };
    let mut expected = 0;
    for (line, text) in &scenario.steps {
        let is_expectation = split_word(text).0 == "expect";
        expected += usize::from(is_expectation);
        if let Err(message) = stage.step(text) {
            let position = position::in_words(stage.now.names(), stage.now.trial.play());
            fail(*line, text, message, position);
            // What comes after a step that could not be made says nothing.
            if !is_expectation {
                break;
            }
        }
    }
    outcome.expected = expected;
    outcome
}

/// A scenario while it is being played.
struct Stage<'a, 'b> {
    now: Playing<'a>,
    /// How the present position came about, to throw the dice again.
    last: Last<'a>,
    /// A position that is being put together.
    draft: Option<Play>,
    budget: &'b Budget,
}

/// What led to a position.
enum Last<'a> {
    /// The setup of the game.
    Start,
    /// Moves made in the position before.
    Made(Box<Playing<'a>>, Vec<usize>),
    /// The author's own position.
    Set(Box<Play>),
}

type Step<T = ()> = Result<T, String>;

impl<'a, 'b> Stage<'a, 'b> {
    fn new(loaded: &'a Loaded, budget: &'b Budget) -> Step<Self> {
        let now = Playing::start(loaded, dice(1), budget).map_err(|e| e.to_string())?;
        Ok(Self { now, last: Last::Start, draft: None, budget })
    }

    /// Follows one line of a scenario.
    fn step(&mut self, line: &str) -> Step {
        let (word, rest) = split_word(line);
        match word {
            "clear" => self.clear(rest),
            "put" => self.put(rest),
            "turn" | "score" | "phase" | "counter" | "value" | "money" | "pot" | "variable" => {
                self.set(word, rest)
            }
            _ => {
                self.settle(0)?;
                match word {
                    "play" => {
                        split_outside_quotes(rest, ',').into_iter().try_for_each(|m| self.play(m))
                    }
                    "answer" => rest.split_whitespace().try_for_each(|one| self.answer(one)),
                    "throw" => self.throw(rest),
                    "expect" => self.expect(rest),
                    _ => Err(format!(
                        "'{word}' is not an instruction. There are scenario, option, ruleset, \
                         clear, put, turn, score, phase, counter, value, money, pot, variable, \
                         play, answer, throw and expect"
                    )),
                }
            }
        }
    }

    /// The position that is being put together, which starts as the present one.
    fn draft(&mut self) -> &mut Play {
        let play = self.now.trial.play();
        self.draft.get_or_insert_with(|| play.clone())
    }

    fn change(&mut self, effect: &Effect) {
        let dice = self.now.game().dice.clone();
        self.draft().change(effect, &dice);
    }

    /// Works out what can be done in a position that has been put together.
    fn settle(&mut self, seed: u64) -> Step {
        let Some(play) = self.draft.take() else { return Ok(()) };
        self.last = Last::Set(Box::new(play.clone()));
        self.enter(play, seed)
    }

    fn enter(&mut self, play: Play, seed: u64) -> Step {
        if self.now.trial.is_over() {
            return Err("the game is over, so no other position can be set".to_owned());
        }
        self.now.dice = dice(seed.wrapping_add(1));
        let game = &self.now.loaded.game;
        game.imagine(&mut self.now.trial, play, &mut self.now.dice, self.budget)
            .map_err(|e| e.to_string())
    }

    /// `clear` or `clear D4 E5`: takes pieces away.
    fn clear(&mut self, places: &str) -> Step {
        let names = self.now.names();
        let mut only = vec![];
        for name in places.split_whitespace() {
            only.extend(names.find_end(name)?);
        }
        let game = self.now.game();
        // Each round takes one piece from every place, until none is left.
        loop {
            let play = self.draft();
            let mut top: Vec<Place> = vec![];
            for item in items(game, play).iter().filter(|item| !item.is_die) {
                let at = Place::new(item.at.kind, item.at.site);
                if (only.is_empty() || only.contains(&at)) && !top.contains(&at) {
                    top.push(at);
                }
            }
            if top.is_empty() {
                return Ok(());
            }
            if !self.budget.spend(top.len() as u32) {
                return Err("this takes too much work".to_owned());
            }
            let before = items(game, self.draft()).len();
            top.iter().for_each(|&at| self.change(&Effect::Remove(at)));
            if items(game, self.draft()).len() >= before {
                return Err("some pieces cannot be taken away".to_owned());
            }
        }
    }

    /// `put Rook1 on D4 E5`, with `x3`, `state 1`, `value 2` or `turned 1` at the end.
    fn put(&mut self, rest: &str) -> Step {
        let names = self.now.names();
        let form = "write it as in 'put Rook1 on D4 E5'";
        let (piece, places) = rest.split_once(" on ").ok_or(form)?;
        let what = names.find_piece(piece.trim())?;
        let (mut count, mut state, mut value, mut rotation) = (1, OFF, OFF, OFF);
        let mut at: Vec<Place> = vec![];
        let mut words = places.split_whitespace();
        while let Some(word) = words.next() {
            let mut number = |what: &str| {
                let number = words.next().and_then(|number| number.parse::<i32>().ok());
                number.ok_or_else(|| format!("'{what}' needs a number after it"))
            };
            match word {
                "state" => state = number("state")?,
                "value" => value = number("value")?,
                "turned" => rotation = number("turned")?,
                word => match word.strip_prefix('x').and_then(|n| n.parse::<i32>().ok()) {
                    Some(number) => count = number,
                    None => at.push(names.find(word)?),
                },
            }
        }
        if at.is_empty() {
            return Err(form.to_owned());
        }
        let game = self.now.game();
        let stack = game.layout.is_stacking();
        for at in at {
            if !stack && !self.is_free(at) {
                return Err(format!(
                    "{} already has a piece. Take it away first with 'clear {0}'",
                    names.place(at)
                ));
            }
            // A stack has each of its pieces, and other places have a number of them.
            let (times, each) = if stack { (count.clamp(1, 1000), 1) } else { (1, count) };
            for _ in 0..times {
                self.change(&Effect::Add { at, what, count: each, state, rotation, value, stack });
            }
            if self.is_free(at) {
                return Err(format!("{} cannot be put on {}", piece.trim(), names.place(at)));
            }
        }
        Ok(())
    }

    fn is_free(&mut self, at: Place) -> bool {
        let state = &self.draft().state;
        let container = state.container(state.container_index(at.kind, at.site));
        container.is_some_and(|container| container.what(at.kind, at.site) == 0)
    }

    /// Everything about a position besides the pieces.
    fn set(&mut self, what: &str, rest: &str) -> Step {
        let names = self.now.names();
        if what == "turn" {
            let player = names.find_player(rest)?;
            let play = self.draft();
            let (next, before) =
                (play.standing.next_active(player), play.standing.previous_active(player));
            let number = |player: i32| usize::try_from(player).unwrap_or(0);
            let turn = &mut play.state.turn;
            (turn.mover, turn.next, turn.prev) = (number(player), number(next), number(before));
            return Ok(());
        }
        let (first, last) = rest.rsplit_once(' ').unwrap_or(("", rest));
        if what == "phase" {
            // The name of a phase can have several words, so the player comes first.
            let (player, phase) = split_word(rest);
            let player = names.find_player(player)?;
            let phases = &self.now.game().phases;
            let found = phases.iter().position(|p| p.name.eq_ignore_ascii_case(phase));
            let found = found.ok_or_else(|| {
                let known: Vec<&str> = phases.iter().map(|phase| &*phase.name).collect();
                format!("no phase is called {phase}. There are {}", known.join(", "))
            })?;
            self.draft().state.players.set_phase(usize::try_from(player).unwrap_or(0), found);
            return Ok(());
        }
        let number =
            last.parse::<i32>().map_err(|_| format!("'{what}' needs a number at its end"))?;
        let effect = match what {
            "counter" => Effect::SetCounter(number),
            "pot" => Effect::SetPot(number),
            "variable" => Effect::SetVar { name: first.trim_matches('"').into(), value: number },
            _ => {
                let player = names.find_player(first)?;
                match what {
                    "score" => Effect::SetScore { player, score: number, add: false },
                    "value" => Effect::SetPlayerValue { player, value: number },
                    _ => Effect::SetAmount { player, amount: number },
                }
            }
        };
        self.change(&effect);
        Ok(())
    }

    /// Makes one move, or with `+` between them the moves of all players who move together.
    fn play(&mut self, wanted: &str) -> Step {
        if self.now.trial.is_over() {
            return Err(format!("the game is over: {}", self.status()));
        }
        let parts = split_outside_quotes(wanted, '+');
        let choices = self.now.choices();
        if parts.len() != choices.len() {
            return Err(format!(
                "{} players choose a move at the same time here. Write their moves with + between \
                 them",
                choices.len()
            ));
        }
        let mut chosen = vec![];
        for (part, among) in parts.iter().zip(choices) {
            chosen.push(self.find_move(part, &among)?);
        }
        let before = Box::new(self.now.clone());
        self.now.make(&chosen, self.budget).map_err(|e| e.to_string())?;
        self.last = Last::Made(before, chosen);
        Ok(())
    }

    /// Gives an answer to a place of a puzzle, such as `A1=2`.
    fn answer(&mut self, wanted: &str) -> Step {
        let (at, value) = self.answer_in(wanted)?;
        let found = self.now.legal().iter().position(|m| gives(m, at, value));
        let found = found.ok_or_else(|| format!("the rules do not allow {wanted} here"))?;
        let before = Box::new(self.now.clone());
        self.now.make(&[found], self.budget).map_err(|e| e.to_string())?;
        self.last = Last::Made(before, vec![found]);
        Ok(())
    }

    /// The place and the value of an answer written as `A1=2`.
    fn answer_in(&self, wanted: &str) -> Step<(Place, i32)> {
        let (place, value) = wanted
            .split_once('=')
            .and_then(|(place, value)| Some((place, value.trim().parse::<i32>().ok()?)))
            .ok_or("an answer is written as A1=2")?;
        Ok((self.now.names().find(place.trim())?, value))
    }

    /// Finds the move that is meant among some of the legal ones.
    fn find_move(&self, wanted: &str, among: &[usize]) -> Step<usize> {
        let found = self.matching(wanted, among)?;
        match found.as_slice() {
            [] => {
                Err(format!("{wanted} is not a legal move here. {}", self.instead(wanted, among)))
            }
            [one] => Ok(*one),
            several => {
                let mut results = several.iter().map(|&at| self.result_of(at));
                let first = results.next().flatten();
                if first.is_some() && results.all(|other| other == first) {
                    return Ok(several[0]);
                }
                let words = several.iter().take(8).map(|&at| {
                    format!(
                        "{} \"{}\"",
                        self.now.names().route(&self.now.legal()[at]),
                        self.words(at)
                    )
                });
                Err(format!(
                    "{wanted} can mean {} different moves. Add words in quotes that only one of \
                     them has: {}",
                    several.len(),
                    words.collect::<Vec<_>>().join(", ")
                ))
            }
        }
    }

    /// The legal moves that a notation stands for.
    fn matching(&self, wanted: &str, among: &[usize]) -> Step<Vec<usize>> {
        let (route, words) = match wanted.split_once('"') {
            Some((route, words)) => (route.trim(), Some(words.trim_end().trim_end_matches('"'))),
            None => (wanted.trim(), None),
        };
        let names = self.now.names();
        let legal = self.now.legal();
        let is_meant: Box<dyn Fn(&Move) -> bool> = match route {
            answer if answer.contains('=') => {
                let (at, value) = self.answer_in(answer)?;
                Box::new(move |m| gives(m, at, value))
            }
            "" if words.is_some() => Box::new(|_| true),
            "" => return Err("there is no move here".to_owned()),
            "pass" => Box::new(Move::is_pass),
            "swap" => Box::new(Move::is_swap),
            route => match route.split_once('-') {
                Some((from, to)) => {
                    let (from, to) = (self.find_end(from)?, self.find_end(to)?);
                    Box::new(move |m| {
                        ends(m).is_some_and(|(a, b)| from.contains(&a) && to.contains(&b))
                    })
                }
                None => {
                    let to = self.find_end(route)?;
                    let is_beside = move |at| names.place(at).contains(':');
                    Box::new(move |m| {
                        ends(m).is_some_and(|(a, b)| to.contains(&b) && (a == b || is_beside(a)))
                    })
                }
            },
        };
        let mut found: Vec<usize> =
            among.iter().copied().filter(|&at| is_meant(&legal[at])).collect();
        if let Some(words) = words {
            let words = words.to_lowercase();
            found.retain(|&at| has_words(&self.words(at).to_lowercase(), &words));
            // The whole text means one move, even if others begin with it.
            let is_whole = |&at: &usize| self.words(at).to_lowercase() == words;
            if found.iter().any(is_whole) {
                found.retain(is_whole);
            }
        }
        Ok(found)
    }

    /// A place, or a whole hand. `hand` alone is that of the player to move.
    fn find_end(&self, name: &str) -> Step<Vec<Place>> {
        let names = self.now.names();
        if name.trim() == "hand" && names.beside("hand").is_empty() {
            let own = self.now.movers().first().map(|mover| names.beside(&format!("hand{mover}")));
            return own.filter(|own| !own.is_empty()).ok_or("nobody has a hand here".to_owned());
        }
        names.find_end(name.trim())
    }

    /// What a legal move does, with the piece that it is about.
    fn words(&self, at: usize) -> String {
        let (names, m) = (self.now.names(), &self.now.legal()[at]);
        words_of(&self.now, names, m, self.budget)
    }

    /// What a legal move leads to: the pieces and whose turn it is then.
    fn result_of(&self, at: usize) -> Option<(Vec<position::Item>, Vec<i32>)> {
        let mut next = self.now.clone();
        next.make(&[at], self.budget).ok()?;
        Some((items(next.game(), next.trial.play()), next.movers()))
    }

    /// What can be played when something else was wanted.
    fn instead(&self, wanted: &str, among: &[usize]) -> String {
        let names = self.now.names();
        let from = wanted.split_once('-').and_then(|(from, _)| self.find_end(from).ok());
        let routes = |test: &dyn Fn(&Move) -> bool| {
            let legal = among.iter().map(|&at| &self.now.legal()[at]).filter(|m| test(m));
            let routes: BTreeSet<String> = legal.map(|m| names.route(m)).collect();
            routes.into_iter().collect::<Vec<_>>()
        };
        let starts_there =
            |m: &Move| ends(m).is_some_and(|(a, _)| from.as_ref().is_some_and(|f| f.contains(&a)));
        let near = routes(&starts_there);
        let (what, routes) = if near.is_empty() {
            ("The legal moves are", routes(&|_| true))
        } else {
            ("From there it can go", near)
        };
        format!("{what} {}", shortened(&routes))
    }

    /// `throw 3 5`: throws the dice again until they show these numbers.
    fn throw(&mut self, rest: &str) -> Step {
        let numbers = rest.split_whitespace().map(|number| {
            number.parse::<i32>().map_err(|_| format!("'{number}' is not a number on a die"))
        });
        let mut wanted = numbers.collect::<Step<Vec<i32>>>()?;
        wanted.sort_unstable();
        for seed in 0..THROWS {
            let mut thrown = self.now.thrown();
            thrown.sort_unstable();
            if thrown == wanted {
                return Ok(());
            }
            if thrown.len() != wanted.len() && seed > 50 {
                return Err(format!(
                    "{} dice are thrown here, not {}: {thrown:?}",
                    thrown.len(),
                    wanted.len()
                ));
            }
            let luck = dice(seed.wrapping_mul(7919).wrapping_add(17));
            match &self.last {
                Last::Start => {
                    self.now = Playing::start(self.now.loaded, luck, self.budget)
                        .map_err(|e| e.to_string())?;
                }
                Last::Made(before, chosen) => {
                    let mut again = (**before).clone();
                    again.dice = luck;
                    again.make(chosen, self.budget).map_err(|e| e.to_string())?;
                    self.now = again;
                }
                Last::Set(play) => {
                    let play = (**play).clone();
                    self.enter(play, seed.wrapping_mul(7919))?;
                }
            }
        }
        Err(format!("the dice never showed {rest} in {THROWS} throws"))
    }

    fn status(&self) -> String {
        let trial = &self.now.trial;
        self.now.names().words.status(&self.now.movers(), trial.standing(), None)
    }

    /// The moves that can be made now by anyone.
    fn all(&self) -> Vec<usize> {
        (0..self.now.legal().len()).collect()
    }

    fn expect(&mut self, what: &str) -> Step {
        let names = self.now.names();
        let (word, rest) = split_word(what);
        match word {
            "legal" | "illegal" => {
                for wanted in split_outside_quotes(rest, ',') {
                    let found = self.matching(wanted, &self.all())?;
                    match (word, found.is_empty()) {
                        ("legal", true) => {
                            return Err(format!(
                                "{wanted} is not legal. {}",
                                self.instead(wanted, &self.all())
                            ));
                        }
                        ("illegal", false) => return Err(format!("{wanted} is legal")),
                        _ => {}
                    }
                }
                Ok(())
            }
            "moves" => self.expect_moves(rest),
            "turn" => {
                let player = names.find_player(rest)?;
                if self.now.movers().contains(&player) {
                    return Ok(());
                }
                Err(format!("it is not the turn of {}: {}", names.player(player), self.status()))
            }
            "winner" | "loser" => {
                let player = names.find_player(rest)?;
                let standing = self.now.trial.standing();
                let players = if word == "winner" { &standing.winners } else { &standing.losers };
                let ended_with =
                    |winner| standing.outcome.is_some_and(|outcome| outcome.winner == winner);
                // A game for one player is solved or lost, never drawn.
                let is_alone = standing.players() == 1;
                let is_so =
                    if word == "winner" { ended_with(player) } else { is_alone && ended_with(0) };
                if players.contains(&player) || is_so {
                    return Ok(());
                }
                Err(self.status())
            }
            "draw" => match self.now.trial.standing().outcome {
                Some(outcome) if outcome.winner == 0 => Ok(()),
                _ => Err(self.status()),
            },
            "over" if self.now.trial.is_over() => Ok(()),
            "over" => Err(format!("the game goes on: {}", self.status())),
            "going" if !self.now.trial.is_over() => Ok(()),
            "going" => Err(format!("the game is over: {}", self.status())),
            "score" => {
                let (player, score) = rest.rsplit_once(' ').ok_or("write 'expect score P1 10'")?;
                let score = score.parse::<i32>().map_err(|_| "a score is a number".to_owned())?;
                let player = names.find_player(player)?;
                let scores = &self.now.trial.standing().scores;
                let found = usize::try_from(player).ok().and_then(|p| scores.get(p)).copied();
                if found == Some(score) {
                    return Ok(());
                }
                Err(format!("{} has {}", names.player(player), found.unwrap_or(0)))
            }
            "phase" => {
                let (player, phase) = split_word(rest);
                let player = usize::try_from(names.find_player(player)?).unwrap_or(0);
                let now = self.now.trial.play().state.players.phase(player);
                let now = self.now.game().phases.get(now).map_or("", |phase| &phase.name);
                if now.eq_ignore_ascii_case(phase) { Ok(()) } else { Err(format!("it is {now}")) }
            }
            "hidden" | "shown" => self.expect_secret(word == "hidden", rest),
            "empty" => {
                for name in rest.split_whitespace() {
                    if let Some(piece) = self.piece_on(names.find(name)?) {
                        return Err(format!("{name} has {}", names.piece(piece)));
                    }
                }
                Ok(())
            }
            _ => self.expect_pieces(what),
        }
    }

    /// `hidden D4 E5 from P2`, if P2 may not know which pieces are there, or `shown D4 to P2`, if
    /// nothing about them is secret.
    fn expect_secret(&self, is_hidden: bool, rest: &str) -> Step {
        let names = self.now.names();
        let form = "write 'expect hidden D4 from P2' or 'expect shown D4 to P2'";
        let between = if is_hidden { " from " } else { " to " };
        let (places, player) = rest.split_once(between).ok_or(form)?;
        let player = usize::try_from(names.find_player(player)?).map_err(|_| form)?;
        let state = &self.now.trial.play().state;
        for name in places.split_whitespace() {
            let at = names.find(name)?;
            let container = state.container(state.container_index(at.kind, at.site)).ok_or(form)?;
            let is_stacking = self.now.game().layout.is_stacking();
            let height = if is_stacking { container.stack_size(at.kind, at.site) } else { 1 };
            let top = height.saturating_sub(1);
            let is_secret = |secret| container.is_hidden(at.kind, at.site, top, player, secret);
            let secrets: &[Secret] =
                if is_hidden { &[Secret::All, Secret::What] } else { &Secret::ALL };
            if secrets.iter().any(|&secret| is_secret(secret)) != is_hidden {
                let can = if is_hidden { "can see" } else { "may not see everything" };
                return Err(format!("P{player} {can} what is on {name}"));
            }
        }
        Ok(())
    }

    /// `moves: A1 B2`, `moves from D4: D5 D6`, `moves 20` or `moves from D4 3`.
    fn expect_moves(&self, rest: &str) -> Step {
        let names = self.now.names();
        // Places beside the board have a colon in their names too, but nothing after it is blank.
        let is_mark = |at: &usize| rest[at + 1..].chars().next().is_none_or(char::is_whitespace);
        let mark = rest.match_indices(':').map(|(at, _)| at).find(is_mark);
        let (about, listed) = match mark {
            Some(at) => (rest[..at].trim(), Some(rest[at + 1..].trim())),
            None => (rest.trim(), None),
        };
        let number = |count: &str| if count == "none" { Some(0) } else { count.parse().ok() };
        let (about, count) = match (listed, about.rsplit_once(' ')) {
            (Some(_), _) => (about, None),
            (None, Some((about, count))) => (about.trim(), number(count)),
            (None, None) => ("", number(about)),
        };
        let from = match about.strip_prefix("from") {
            Some(name) => Some(self.find_end(name)?),
            None if about.is_empty() => None,
            None => {
                return Err(format!(
                    "'{about}' is not understood after 'expect moves'. Write 'expect moves: A1-A2 \
                     B1-B2' for all moves, 'expect moves from D4: D5 D6' for those of one piece, \
                     or a number, as in 'expect moves 20'"
                ));
            }
        };
        let legal = self.now.legal().iter().filter(|m| match (&from, ends(m)) {
            (None, _) => true,
            (Some(from), Some((start, _))) => from.contains(&start),
            (Some(_), None) => false,
        });
        let name = |m: &Move| match (&from, ends(m)) {
            (Some(_), Some((_, to))) => names.place(to),
            _ => names.route(m),
        };
        let found: BTreeSet<String> = legal.map(name).collect();
        let Some(listed) = listed else {
            let count = count.ok_or("write 'expect moves: ...', or how many moves there are")?;
            if found.len() == count {
                return Ok(());
            }
            let all: Vec<String> = found.into_iter().collect();
            return Err(format!("there are {}: {}", all.len(), shortened(&all)));
        };
        let mut wanted = BTreeSet::new();
        for word in listed.split_whitespace().filter(|&word| word != "none") {
            // Names are read and written again, so that small letters do not matter.
            let place = |name: &str| self.find_end(name).map(|places| names.place(places[0]));
            wanted.insert(match (word, word.split_once('-')) {
                ("pass" | "swap", _) => word.to_owned(),
                (_, Some((from, to))) => format!("{}-{}", place(from)?, place(to)?),
                (_, None) => place(word)?,
            });
        }
        let list = |names: Vec<String>, what: &str| {
            (!names.is_empty()).then(|| format!("{what} {}", shortened(&names)))
        };
        let missing = list(wanted.difference(&found).cloned().collect(), "not possible:");
        let more = list(found.difference(&wanted).cloned().collect(), "also possible:");
        let wrong: Vec<String> = missing.into_iter().chain(more).collect();
        if wrong.is_empty() { Ok(()) } else { Err(wrong.join("; ")) }
    }

    /// `Rook1 on D4 E5`, `Rook1 only on D4 E5` or `Rook1 x2`.
    fn expect_pieces(&self, what: &str) -> Step {
        let names = self.now.names();
        let found = items(self.now.game(), self.now.trial.play());
        if let Some((piece, places)) = what.split_once(" on ") {
            let (piece, only) = match piece.strip_suffix(" only") {
                Some(piece) => (piece, true),
                None => (piece, false),
            };
            let piece = names.find_piece(piece)?;
            // `x5` at the end is how many there have to be on each place.
            let last = places.rsplit_once(' ').unwrap_or(("", places));
            let count = last.1.strip_prefix('x').and_then(|count| count.parse::<i32>().ok());
            let places = if count.is_some() { last.0 } else { places };
            let mut wanted = vec![];
            for name in places.split_whitespace() {
                let at = names.find(name)?;
                if !found.iter().any(|item| item.what == piece && is_at(item, at)) {
                    let there = self.piece_on(at).map_or("nothing".to_owned(), |p| names.piece(p));
                    return Err(format!("{name} has {there}"));
                }
                let there = found.iter().filter(|item| item.what == piece && is_at(item, at));
                let there = there.map(|item| item.count.max(1)).sum::<i32>();
                if count.is_some_and(|count| count != there) {
                    return Err(format!("{name} has {there}"));
                }
                wanted.push(at);
            }
            let others = found
                .iter()
                .filter(|item| item.what == piece && !wanted.iter().any(|&at| is_at(item, at)));
            let others: Vec<String> =
                others.map(|item| names.place(Place::new(item.at.kind, item.at.site))).collect();
            if only && !others.is_empty() {
                return Err(format!("also on {}", others.join(" ")));
            }
            return Ok(());
        }
        let form = "this is not something that can be expected. There are moves, legal, illegal, \
                    turn, winner, loser, draw, over, going, score, phase, empty, hidden, shown, \
                    'Rook1 on D4' and \
                    'Rook1 x2'";
        let (piece, count) = what.rsplit_once(" x").ok_or(form)?;
        let count = count.parse::<i32>().map_err(|_| form.to_owned())?;
        let piece = names.find_piece(piece)?;
        let there: i32 =
            found.iter().filter(|item| item.what == piece).map(|item| item.count.max(1)).sum();
        if there == count { Ok(()) } else { Err(format!("there are {there}")) }
    }

    /// The piece on a place, the highest one of a stack.
    fn piece_on(&self, at: Place) -> Option<i32> {
        let items = items(self.now.game(), self.now.trial.play());
        items.iter().rfind(|item| is_at(item, at)).map(|item| item.what)
    }
}

fn is_at(item: &position::Item, at: Place) -> bool {
    (item.at.kind, item.at.site) == (at.kind, at.site)
}

/// What a move does in words, starting with the piece that it is about.
pub fn words_of(now: &Playing<'_>, names: Names<'_>, m: &Move, budget: &Budget) -> String {
    let state = &now.trial.play().state;
    let piece = ends(m).and_then(|(from, _)| {
        let container = state.container(state.container_index(from.kind, from.site))?;
        Some(container.what(from.kind, from.site)).filter(|&what| what > 0)
    });
    let piece = piece.and_then(|what| names.components().get(usize::try_from(what).ok()?));
    let mut words: Vec<String> = piece.map(|piece| names.words.owned(piece)).into_iter().collect();
    words.push(names.words.choice(m));
    words.extend(squares_under(now, names, m, budget));
    if let Ok(done) = now.loaded.game.preview(&now.trial, m, &now.dice, budget) {
        words.extend(names.words.effects(&done));
    }
    words.join(", ")
}

/// Whether a move gives this answer to a place of a puzzle.
fn gives(m: &Move, at: Place, value: i32) -> bool {
    puzzle::answer(m).is_some_and(|(to, number, is_note)| {
        (to.kind, to.site, number, is_note) == (at.kind, at.site, value, false)
    })
}

/// Whether a text has these words in it, and not just the beginning of a longer one.
fn has_words(text: &str, words: &str) -> bool {
    let continues = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
    text.match_indices(words).any(|(at, _)| {
        !continues(text[..at].chars().next_back())
            && !continues(text[at + words.len()..].chars().next())
    })
}

/// Where a large piece comes to lie, if a move puts one down.
fn squares_under(now: &Playing<'_>, names: Names<'_>, m: &Move, budget: &Budget) -> Option<String> {
    let equipment = &now.game().equipment;
    m.actions.iter().filter(|action| action.decision).find_map(|action| {
        let Effect::Add { at, what, state, .. } = action.effect else { return None };
        let piece = equipment.components.get(usize::try_from(what).ok()?)?;
        let cells = || piece.covers(&equipment.board.topology, at.site, state, budget);
        piece.is_large().then(cells).and_then(|cells| names.words.covered(&cells))
    })
}

/// The first word of a line, and the rest.
fn split_word(line: &str) -> (&str, &str) {
    let end = line.find([' ', ':']).unwrap_or(line.len());
    // The colon of `moves: A1` belongs to what follows.
    (&line[..end], line[end..].trim())
}

/// Splits a text where a mark is, but not inside quotes.
fn split_outside_quotes(text: &str, mark: char) -> Vec<&str> {
    let mut quoted = false;
    let parts = text.split(move |letter: char| {
        quoted ^= letter == '"';
        letter == mark && !quoted
    });
    parts.map(str::trim).collect()
}

/// A list of names that is not too long to read.
fn shortened(names: &[String]) -> String {
    const MOST: usize = 40;
    match names.len() {
        0 => "nowhere".to_owned(),
        count if count > MOST => {
            format!("{} and {} more", names[..MOST].join(" "), count - MOST)
        }
        _ => names.join(" "),
    }
}

impl fmt::Display for Outcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.failures.is_empty() {
            let title = &self.title;
            let plural = if self.expected == 1 { "" } else { "s" };
            return writeln!(f, "ok      {title} ({} expectation{plural})", self.expected);
        }
        writeln!(f, "FAILED  {}", self.title)?;
        for failure in &self.failures {
            writeln!(f, "        line {}: {}", failure.line, failure.text)?;
            writeln!(f, "            {}", failure.message)?;
            if !failure.position.is_empty() {
                writeln!(f, "            position: {}", failure.position)?;
            }
        }
        Ok(())
    }
}
