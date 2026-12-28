//! Turns matched game text into a game.

use std::cell::RefCell;
use std::sync::Arc;

use super::flags::first_that_asks_pieces;
use super::{Carried, Flags, Game, History, Meta, storage};
use crate::budget::Budget;
use crate::chance::Chance;
use crate::direction::Direction;
use crate::equipment::{Component, ContainerKind, Equipment};
use crate::error::{Error, Location, Stage};
use crate::language::{Arg, Call};
use crate::play::{DiceSet, Play};
use crate::rules::{
    Args, Build, Builder, Context, Hints, Map, Mode, Moves, NamedRegion, Needs, Phase, Probes,
    Repetition, Start, Vars, leaves_traces,
};
use crate::state::{Layout, State};
use crate::text::Span;

/// The most turns that each player gets.
const TURN_LIMIT: i32 = 1250;
/// The most moves that a game takes.
const MOVE_LIMIT: i32 = 10_000;

impl Game {
    /// Builds the game that a [`Call`] to `game.Game` describes, with its equipment.
    ///
    /// `locate` finds a place in the author's files, for messages about problems. A few games draw a
    /// random map once and for all, which is what `chance` is for.
    pub fn compile(
        call: &Call,
        equipment: Arc<Equipment>,
        locate: &dyn Fn(Span) -> Option<Location>,
        chance: &mut dyn Chance,
        budget: &Budget,
    ) -> Result<Self, Error> {
        let players = equipment.players;
        let proposals = RefCell::default();
        let probes = Probes::default();
        let b = Builder {
            locate,
            players,
            default_site: equipment.default_site(),
            prepared: true,
            listed: false,
            traces: call.peek("equipment").call().is_some_and(|all| leaves_traces(all, false)),
            equipment: &equipment,
            proposals: &proposals,
            probes: &probes,
        };
        let args = b.args(call);
        args.pass_over(&["name"]);
        let rules = args.call("rules")?;
        let written = args.or("mode", ModeOf(Mode::Alternating))?.0;
        let mode = match players {
            0 => Mode::Simulation,
            1 => Mode::Alternating,
            _ => written,
        };
        // Votes and proposals are numbered as they are built, so this follows Java's order.
        let end = rules.get("end")?;
        let phases = Phase::all(rules)?;
        let start: Option<Start> = rules.get("start")?;
        let start = start.unwrap_or_default();
        let flags = Flags::of_game(call).with_tracks(&equipment.board.tracks);
        let dice = dice(&equipment);
        let boards = call.arg("equipment").call().map(|equipment| equipment.arg("items").calls());
        let board = boards.and_then(|mut items| items.find(|item| item.path().contains(".board.")));
        let mut features = storage::features(&equipment, &phases, mode, &dice, flags);
        let values = storage::values(board, &b)?;
        features.flags.large_stack = storage::large_stack(board);
        let items = match call.arg("equipment") {
            Arg::Call(equipment) => equipment.arg("items"),
            _ => &Arg::Missing,
        };
        let mut game = Self {
            layout: Layout::new(features.clone())?.into(),
            mode,
            default_site: equipment.default_site(),
            dice,
            piece_moves: piece_moves(&equipment, &b)?,
            phases,
            start,
            end,
            meta: meta(rules, &b)?,
            history: history(flags),
            random: flags.has(Flags::STOCHASTIC),
            pass_ends: !flags.has(Flags::NOT_ALL_PASS) && mode != Mode::Simulation,
            turn_limit: TURN_LIMIT,
            move_limit: MOVE_LIMIT,
            flags,
            states: Carried::state(call, &equipment.components),
            values: Carried::value(call, &equipment.components),
            facing: facing(call),
            regions: NamedRegion::all(items, &b)?,
            hints: Hints::read(&equipment.hints, &b)?,
            maps: Map::all(items, &b)?,
            step_relation: flags.step_relation(),
            equipment: equipment.clone(),
            #[cfg(feature = "watch")]
            probes: probes.take(),
        };
        if let Some((call, name)) = call.unread().first() {
            return Err(b.unread(call, name));
        }
        if !values.is_empty() {
            features.ranges = storage::ranges(&values, &b, &game, chance, budget)?;
            game.layout = Layout::new(features.clone())?.into();
        }
        let needs = game.settle(chance, budget)?;
        game.flags |= needs.flags;
        storage::make_room(&mut features, needs, &game.equipment);
        game.layout = Layout::new(features)?.into();
        Ok(game)
    }

    /// Works out the maps and named regions, which stay the same from now on, and then what the
    /// setup needs.
    fn settle(&mut self, chance: &mut dyn Chance, budget: &Budget) -> Result<Needs, Error> {
        let mut regions = std::mem::take(&mut self.regions);
        regions.iter_mut().for_each(|region| region.fill_lists(self, budget));
        self.regions = regions;
        let mut play = Play::new(State::new(self.layout.clone()));
        let mut maps = std::mem::take(&mut self.maps);
        let vars = Vars::default();
        let mut ctx = Context { game: self, play: &mut play, chance, budget, vars };
        maps.iter_mut().for_each(|map| map.fill(&mut ctx));
        self.maps = maps;
        let mut ctx =
            Context { game: self, play: &mut play, chance, budget, vars: Vars::default() };
        ctx.game.regions.iter().for_each(|region| region.settle(&mut ctx));
        let needs = self.start.needs(&mut ctx);
        budget.check(Stage::Building)?;
        Ok(needs)
    }
}

/// The side that each player looks from.
fn facing(game: &Call) -> Vec<Option<Direction>> {
    let players = match game.arg("players") {
        Arg::Call(players) => players.arg("players"),
        _ => &Arg::Missing,
    };
    let side = |player: &Call| match player.arg("dirn") {
        Arg::Word(word) => Direction::from_name(word.name),
        _ => None,
    };
    std::iter::once(None).chain(players.calls().map(side)).collect()
}

/// `(mode ...)`, which holds one word.
pub(crate) struct ModeOf(pub(crate) Mode);

impl Build for ModeOf {
    fn build(arg: &Arg, b: &Builder<'_>) -> Result<Self, Error> {
        let call = arg.call().ok_or_else(|| b.unexpected(arg, "(mode ...)"))?;
        b.args(call).get("mode").map(Self)
    }
}

/// `(play ...)`, which holds one rule.
pub(crate) struct PlayRule(pub(crate) Moves);

impl Build for PlayRule {
    fn build(arg: &Arg, b: &Builder<'_>) -> Result<Self, Error> {
        let call = arg.call().ok_or_else(|| b.unexpected(arg, "(play ...)"))?;
        b.args(call).get("moves").map(Self)
    }
}

/// The rules that apply to every move.
pub(super) fn meta(rules: Args<'_>, b: &Builder<'_>) -> Result<Meta, Error> {
    let mut meta = Meta::default();
    if !rules.has("meta") {
        return Ok(meta);
    }
    let list = rules.call("meta")?;
    for rule in list.calls("rule", "rules")? {
        match (rule.path(), rule.word()) {
            ("rules.meta.Swap", _) => meta.swap = true,
            // The flags of the game say whether passing ends it.
            ("rules.meta.PassEnd", _) => b.args(rule).pass_over(&["type"]),
            // These have only one type.
            ("rules.meta.Pin", _) => {
                b.args(rule).pass_over(&["type"]);
                meta.pin = true;
            }
            ("rules.meta.NoStackOn", _) => {
                b.args(rule).pass_over(&["type"]);
                meta.no_stack_on = true;
            }
            ("rules.meta.Automove", _) => meta.automove = true,
            ("rules.meta.Gravity", _) => {
                b.args(rule).pass_over(&["type"]);
                meta.gravity = true;
            }
            ("rules.meta.no.No", "Repeat") => {
                let usual = Repetition::Positional;
                meta.no_repeat = Some(b.args(rule).or("repetitionType", usual)?);
            }
            _ => return Err(b.unsupported(rule)),
        }
    }
    Ok(meta)
}

/// The rules that components have for their own moves. One of them cannot ask for the moves of all
/// pieces, which has no end. Java's stack overflows then.
fn piece_moves(equipment: &Equipment, b: &Builder<'_>) -> Result<Vec<Option<Moves>>, Error> {
    let rule = |component: &Component| -> Result<Option<Moves>, Error> {
        let Some(call) = &component.moves else { return Ok(None) };
        match first_that_asks_pieces(call) {
            Some(circle) => {
                Err(b.invalid(circle, "The rule of a piece cannot ask every piece for its moves"))
            }
            None => Moves::from_call(call, b).map(Some),
        }
    };
    equipment.components.iter().map(rule).collect()
}

fn dice(equipment: &Equipment) -> DiceSet {
    let hands = equipment.containers.iter().enumerate();
    let hands = hands.filter_map(|(index, container)| match container.kind {
        ContainerKind::Dice { faces } => Some((index, faces)),
        _ => None,
    });
    let (containers, sides) = hands.unzip();
    let faces = equipment.components.iter().map(|component| component.faces().to_vec()).collect();
    DiceSet { containers, sides, faces }
}

fn history(flags: Flags) -> History {
    History {
        positional: flags.has(Flags::REPEAT_POSITIONAL),
        situational: flags.has(Flags::REPEAT_SITUATIONAL),
        positional_in_turn: flags.has(Flags::REPEAT_POSITIONAL_IN_TURN),
        situational_in_turn: flags.has(Flags::REPEAT_SITUATIONAL_IN_TURN),
        cycles: flags.has(Flags::CYCLE_DETECTION),
    }
}
