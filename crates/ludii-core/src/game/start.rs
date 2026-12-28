//! Setting up a game.

use std::sync::Arc;

use super::{Game, Trial};
use crate::budget::Budget;
use crate::chance::Chance;
use crate::equipment::ContainerKind;
use crate::error::Error;
use crate::play::{Effect, Place, Play, StartNumbers, Tally};
use crate::region::Region;
use crate::rules::{Context, Vars};
use crate::site::{OFF, SiteType};
use crate::state::State;

impl Game {
    /// Sets the game up and works out the first legal moves.
    pub fn start(&self, chance: &mut dyn Chance, budget: &Budget) -> Result<Trial, Error> {
        self.start_in(None, chance, budget)
    }

    /// Does the same for a round of a match.
    pub(super) fn start_in(
        &self,
        tally: Option<Tally>,
        chance: &mut dyn Chance,
        budget: &Budget,
    ) -> Result<Trial, Error> {
        budget.letting_go(|| {
            let mut play = Play::new(State::new(self.layout.clone()));
            play.tally = tally.map(Arc::new);
            let vars = Vars::default();
            let mut ctx = Context { game: self, play: &mut play, chance, budget, vars };
            ctx.put_dice_out();
            self.start.apply(&mut ctx);
            ctx.note_starting_faces();
            ctx.note_starting_sites();
            ctx.note_starting_numbers();
            ctx.note_variables();
            let vars = ctx.vars;
            play.record_position(self.history.at_start());
            self.find_moves(play, vars, chance, budget)
        })
    }
}

impl Context<'_> {
    /// Puts the dice where they belong. Java begins with the first die again for every hand.
    fn put_dice_out(&mut self) {
        let game = self.game;
        for &hand in &game.dice.containers {
            let container = &game.equipment.containers[hand];
            for number in 0..container.sites {
                let name = format!("Die{}", number + 1);
                let die = game.equipment.components_where(|component| component.name == name);
                let Some(&what) = die.first() else { continue };
                let site = (container.first_site + number) as i32;
                let at = Place::new(SiteType::Cell, site);
                self.set_up(Effect::Add {
                    at,
                    what,
                    count: 1,
                    state: OFF,
                    rotation: OFF,
                    value: OFF,
                    stack: false,
                });
            }
        }
    }

    /// Records what the dice show before the first throw.
    fn note_starting_faces(&mut self) {
        let game = self.game;
        for (hand, &index) in game.dice.containers.iter().enumerate() {
            let container = &game.equipment.containers[index];
            if !matches!(container.kind, ContainerKind::Dice { .. }) {
                continue;
            }
            for die in 0..container.sites {
                let site = (container.first_site + die) as i32;
                let face = self.play.face(site, &game.dice).unwrap_or(0);
                if let Some(shown) =
                    self.play.state.dice.current.get_mut(hand).and_then(|dice| dice.get_mut(die))
                {
                    *shown = face;
                }
            }
        }
        self.play.add_up_dice(&game.dice);
    }

    /// Records where each component stands before the first move.
    fn note_starting_sites(&mut self) {
        let kind = self.game.default_site;
        let mut sites = vec![Region::new(); self.game.equipment.components.len()];
        for site in 0..self.board().elements(kind).len() as i32 {
            let what = usize::try_from(self.play.state.what(kind, site)).ok();
            if let Some(of) = what.and_then(|what| sites.get_mut(what)) {
                of.insert(site);
            }
        }
        self.play.start_sites = sites.into();
    }

    /// Records the local states and values that each component starts with, on and beside the board.
    fn note_starting_numbers(&mut self) {
        let equipment = &self.game.equipment;
        let state = &self.play.state;
        let mut numbers = vec![StartNumbers::default(); equipment.components.len()];
        let on_board = SiteType::ALL.into_iter().flat_map(|kind| {
            let sites = 0..self.board().elements(kind).len() as i32;
            sites.map(move |site| (kind, site))
        });
        let beside = equipment.containers.iter().skip(1).flat_map(|container| container.numbers());
        for (kind, site) in on_board.chain(beside.map(|site| (SiteType::Cell, site))) {
            for level in 0..state.stack_size(kind, site).max(1) {
                let what = usize::try_from(state.what_at(kind, site, level)).unwrap_or(0);
                if let Some(numbers) = numbers.get_mut(what).filter(|_| what > 0) {
                    numbers.states.insert(state.state_at(kind, site, level).max(0));
                    numbers.values.insert(state.value_at(kind, site, level).max(0));
                }
            }
        }
        self.play.start_numbers = numbers.into();
    }

    /// Records what the constraints of a puzzle are about. That can depend on the setup.
    fn note_variables(&mut self) {
        if let Some(puzzle) = self.game.puzzle() {
            self.play.variables = puzzle.variables(self).into();
        }
    }
}
