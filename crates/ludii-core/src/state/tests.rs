//! Tests of cases that the comparison with Java cannot cover: hostile input, limits and copies.

use std::sync::Arc;

use super::*;

/// A board of `cells` cells and a hand of three for each of two players, with four components.
fn features(cells: usize, change: impl FnOnce(&mut Features)) -> Features {
    let hand = |first_site| ContainerShape { sites: 3, first_site, hand: true };
    let mut features = Features {
        players: 2,
        containers: vec![
            ContainerShape { sites: cells, first_site: 0, hand: false },
            hand(cells),
            hand(cells + 3),
        ],
        cells,
        total_default_sites: cells + 6,
        owners: vec![0, 1, 2, 1, 2],
        flags: Flags { cell: true, ..Flags::default() },
        max_count: 1,
        ..Features::default()
    };
    change(&mut features);
    features
}

fn state(cells: usize, change: impl FnOnce(&mut Features)) -> State {
    State::new(Arc::new(Layout::new(features(cells, change)).unwrap()))
}

const PIECE: Change = Change { what: 1, who: 1, count: 1, ..Change::KEEP };

#[test]
fn copies_do_not_affect_each_other() {
    let mut first = state(9, |_| {});
    first.container_mut(0).unwrap().set_site(SiteType::Cell, 4, PIECE);
    let mut second = first.clone();
    second.container_mut(0).unwrap().set_site(SiteType::Cell, 4, Change::CLEAR);
    second.owned.add(1, 1, Location { site: 4, level: 0, kind: SiteType::Cell });
    assert_eq!((first.what(None, 4), second.what(None, 4)), (1, 0));
    assert!(first.owned.sites(1).is_empty());
    assert_ne!(first.positional_key(), second.positional_key());
    assert_eq!(second.positional_key(), state(9, |_| {}).positional_key());
}

/// Java throws at every write to a field that may hold more than 65,535.
#[test]
fn large_counts_and_values_are_kept() {
    let mut state = state(9, |f| {
        f.flags.piece_value = true;
        (f.max_count, f.max_value) = (90_000, 100_000);
    });
    let board = state.container_mut(0).unwrap();
    board.set_site(SiteType::Cell, 4, Change { count: 80_000, value: 99_999, ..PIECE });
    assert_eq!((board.count(None, 4), board.value(None, 4)), (80_000, 99_999));
    board.set_count(4, 200_000);
    board.set_value(4, i32::MAX);
    assert_eq!((board.count(None, 4), board.value(None, 4)), (90_000, 100_000));
}

#[test]
fn nobody_moves_in_a_simulation() {
    let turn = |simulation| state(9, |f| f.flags.simulation = simulation).turn;
    assert_eq!((turn(false).mover, turn(false).next), (1, 2));
    assert_eq!((turn(true).mover, turn(true).next), (0, 0));
}

#[test]
fn only_the_board_of_a_boardless_game_opens_up() {
    let mut state = state(3, |f| {
        f.flags.boardless = true;
        f.adjacent = vec![vec![1], vec![0, 2], vec![1]];
        f.centre = Some(1);
    });
    let playable = |state: &State| {
        let on_board = (0..3).map(|site| state.container(0).unwrap().is_playable(site));
        (on_board.collect::<Vec<_>>(), state.container(1).unwrap().is_playable(3))
    };
    assert_eq!(playable(&state), (vec![false, true, false], false));
    state.container_mut(0).unwrap().set_site(SiteType::Cell, 1, PIECE);
    state.container_mut(1).unwrap().set_site(SiteType::Cell, 3, PIECE);
    assert_eq!(playable(&state), (vec![true, false, true], false));
}

/// Java never shows these secrets reliably, so there is no Java result to compare with.
#[test]
fn large_stacks_keep_secrets() {
    for card in [false, true] {
        let mut state = state(9, |f| {
            f.flags.hidden = true;
            (f.flags.large_stack, f.flags.card) = (!card, card);
        });
        let board = state.container_mut(0).unwrap();
        board.add(SiteType::Cell, 4, 1, 1);
        board.set_hidden(SiteType::Cell, 4, 0, 2, Secret::All, true);
        board.set_hidden(SiteType::Cell, 4, 1, 2, Secret::All, true);
        let copy = state.clone();
        let hidden = |level, player, secret| {
            copy.container(0).unwrap().is_hidden(SiteType::Cell, 4, level, player, secret)
        };
        assert!(hidden(0, 2, Secret::All));
        assert!(!hidden(0, 1, Secret::All) && !hidden(0, 2, Secret::Who));
        assert!(!hidden(1, 2, Secret::All), "there is no piece at level 1");
    }
}

/// Java gives such a puzzle no variables and then fails.
#[test]
fn a_puzzle_with_many_vertex_values_has_room_for_them() {
    let mut state = state(0, |f| {
        f.containers.truncate(1);
        f.vertices = 4;
        (f.flags.cell, f.flags.vertex, f.flags.puzzle) = (false, true, true);
        f.ranges.vertex = (0, 70);
    });
    let board = state.container_mut(0).unwrap();
    assert_eq!(board.values(SiteType::Vertex, 3).collect::<Vec<_>>(), (0..=70).collect::<Vec<_>>());
    board.toggle(SiteType::Vertex, 3, 66);
    assert!(!board.allows(SiteType::Vertex, 3, 66) && board.allows(SiteType::Vertex, 3, 67));
    board.decide(SiteType::Vertex, 3, 70);
    assert!(board.is_resolved(SiteType::Vertex, 3));
    assert_eq!(board.what(SiteType::Vertex, 3), 70);
    assert_eq!(board.what(SiteType::Vertex, 2), 0);
}

#[test]
fn games_beyond_the_limits_are_refused() {
    let refused = |change: &dyn Fn(&mut Features)| Layout::new(features(9, change)).is_err();
    assert!(!refused(&|_| {}));
    assert!(refused(&|f| f.players = MAX_PLAYERS + 1));
    assert!(refused(&|f| f.owners = vec![0; MAX_COMPONENTS + 1]));
    assert!(refused(&|f| f.max_local_states = 70_000));
    assert!(refused(&|f| f.edges = MAX_SITES + 1));
    assert!(refused(&|f| f.containers[1].sites = usize::MAX));
    assert!(refused(&|f| f.containers = vec![f.containers[0]; 300]));
    let shape = ContainerShape { sites: MAX_SITES / 2, first_site: 0, hand: true };
    assert!(refused(&|f| f.containers = vec![shape; 3]));
    assert!(refused(&|f| f.dice_hands = vec![usize::MAX; 2]));
    assert!(refused(&|f| f.tracks = vec![vec![0; MAX_SITES + 1]]));
    let puzzle = |cells, range| {
        move |f: &mut Features| {
            (f.flags.puzzle, f.cells, f.ranges.cell) = (true, cells, range);
        }
    };
    assert!(!refused(&puzzle(81, (1, 9))));
    assert!(refused(&puzzle(81, (i32::MIN, i32::MAX))));
    assert!(refused(&puzzle(MAX_SITES, (0, 4000))));
    assert!(refused(&|f| {
        puzzle(9, (0, 4000))(f);
        f.containers[1].sites = MAX_SITES / 2;
    }));
    assert!(refused(&|f| {
        (f.flags.vertex, f.flags.graph, f.vertices) = (true, true, MAX_SITES);
        f.containers = vec![f.containers[1]; 200];
    }));
}

/// Numbers from a seed, for hostile input that is the same every time.
struct Chance(u64);

impl Chance {
    fn below(&mut self, end: usize) -> usize {
        self.0 = self.0.wrapping_mul(0x5851_f42d_4c95_7f2d).wrapping_add(0x1405_7b7e_f767_814f);
        (self.0 >> 33) as usize % end.max(1)
    }

    fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.below(items.len())]
    }

    fn yes(&mut self) -> bool {
        self.below(2) == 0
    }

    /// Mostly small numbers, sometimes extreme ones.
    fn number(&mut self) -> i32 {
        match self.below(4) {
            0 => self.pick(&[i32::MIN, -65_536, -2, -1, 31, 32, 63, 64, 1024, 65_536, i32::MAX]),
            _ => self.below(12) as i32,
        }
    }

    fn size(&mut self) -> usize {
        match self.below(6) {
            0 => self.pick(&[16, 17, 31, 32, 63, 64, 1024, 65_536, usize::MAX]),
            _ => self.below(8),
        }
    }

    fn count(&mut self) -> u32 {
        self.pick(&[0, 1, 2, 31, 1024, 65_535, 65_536, u32::MAX])
    }

    fn numbers(&mut self) -> Vec<i32> {
        (0..self.below(6)).map(|_| self.number()).collect()
    }

    fn features(&mut self) -> Features {
        let shape = |c: &mut Self| {
            let sites = if c.below(30) == 0 { c.size() } else { c.below(9) };
            ContainerShape { sites, first_site: c.below(20), hand: c.yes() }
        };
        let range = |c: &mut Self| (c.number(), c.number());
        let flags = Flags {
            cell: self.yes(),
            vertex: self.yes(),
            edge: self.yes(),
            graph: self.yes(),
            stacking: self.yes(),
            card: self.below(8) == 0,
            large_stack: self.below(4) == 0,
            count: self.yes(),
            local_state: self.yes(),
            rotation: self.yes(),
            piece_value: self.yes(),
            hidden: self.yes(),
            boardless: self.yes(),
            puzzle: self.below(4) == 0,
            pending: self.yes(),
            bet: self.yes(),
            visited: self.yes(),
            sequence_capture: self.yes(),
            vote: self.yes(),
            value_map: self.yes(),
            team: self.yes(),
            remembering: self.yes(),
            scores: self.yes(),
            simulation: self.yes(),
        };
        Features {
            players: self.below(18),
            containers: (0..self.below(4)).map(|_| shape(self)).collect(),
            cells: self.below(9),
            vertices: self.below(9),
            edges: self.below(9),
            total_default_sites: self.below(30),
            owners: (0..self.below(40)).map(|_| self.pick(&[0, 1, 2, 3, 17, 255])).collect(),
            flags,
            max_count: self.count(),
            max_local_states: self.pick(&[0, 1, 2, 31, 1024, 65_533]),
            max_rotations: self.pick(&[0, 1, 8, 65_533]),
            max_value: self.count(),
            adjacent: (0..self.below(12))
                .map(|_| vec![self.size(), self.below(9), self.below(9)])
                .collect(),
            centre: self.yes().then(|| self.size()),
            tracks: (0..self.below(3)).map(|_| self.numbers()).collect(),
            dice_hands: (0..self.below(3)).map(|_| self.below(4)).collect(),
            phases: (0..self.below(5)).map(|_| self.size()).collect(),
            ranges: Ranges { cell: range(self), vertex: range(self), edge: range(self) },
            large: LargePieces::default(),
        }
    }

    fn change(&mut self) -> Change {
        Change {
            who: self.number(),
            what: self.number(),
            count: self.number(),
            state: self.number(),
            rotation: self.number(),
            value: self.number(),
        }
    }

    fn piece(&mut self) -> Piece {
        let Change { who, what, state, rotation, value, .. } = self.change();
        Piece { what, who, state, rotation, value }
    }

    fn kind(&mut self) -> Option<SiteType> {
        self.pick(&[None, Some(SiteType::Cell), Some(SiteType::Vertex), Some(SiteType::Edge)])
    }

    fn change_container(&mut self, state: &mut State) {
        let (kind, site, level) = (self.kind(), self.number(), self.size());
        let index = state.container_index(kind, site);
        let Some(c) = state.container_mut(if self.yes() { index } else { self.size() }) else {
            return;
        };
        let real = kind.unwrap_or(SiteType::Cell);
        match self.below(20) {
            0 => c.set_level(site, level, self.change()),
            1 => c.set_count(site, self.number()),
            2 => c.set_value(site, self.number()),
            3 => c.set_empty(kind, site, self.yes()),
            4 => c.set_playable(site, self.yes()),
            5 => c.add(kind, site, self.number(), self.number()),
            6..9 => c.add_piece(kind, site, self.piece()),
            9 => c.insert(kind, site, level, self.piece()),
            10 => drop(c.remove(kind, site)),
            11 => drop(c.remove_at(kind, site, level)),
            12 => drop(c.remove_shifting(site, level)),
            13 => c.remove_stack(kind, site),
            14 => {
                let secret = self.pick(&Secret::ALL);
                c.set_hidden(kind, site, level, self.size(), secret, self.yes());
            }
            15 => c.decide(real, site, self.number()),
            16 => c.toggle(real, site, self.number()),
            17 => c.reset_variable(real, site, self.number()),
            _ => c.set_site(kind, site, self.change()),
        }
    }

    fn change_rest(&mut self, state: &mut State) {
        let (player, value) = (self.size(), self.number());
        let (kind, site, level) = (self.kind(), self.number(), self.number());
        match self.below(18) {
            0 => state.owned.remove(player, value, site, kind),
            1 => state.owned.remove_at(player, value, site, level, kind),
            2 => state.owned.remove_at_quietly(player, value, site, level, kind),
            3 => state.tracks.add(self.below(3), site, value, self.size()),
            4 => state.players.swap_order(player, self.size()),
            5 => state.players.set_team(player, self.size()),
            6 => state.players.set_triggered(player, self.yes()),
            7 => state.players.set_amount(player, value),
            8 => state.players.set_phase(player, self.size()),
            9 => state.pending.set(value),
            10 => state.pending.clear(),
            11 => state.set_temp(value),
            12 => state.turn.count_pass(self.yes()),
            13 => state.players.set_value(player, value),
            14..17 => self.change_memory(&mut state.memory),
            _ => {
                let kind = kind.unwrap_or(SiteType::Cell);
                state.owned.add(player, value, Location { site, level, kind });
            }
        }
    }

    fn change_memory(&mut self, memory: &mut Memory) {
        let (name, value) = (self.pick(&["", "a", "b", "\u{1f600}"]), self.number());
        let list = self.yes().then_some(name);
        match self.below(8) {
            0 => memory.forget(list, value),
            1 => memory.set_named_value(name, value),
            2 => memory.add_note(self.count(), self.size(), name),
            3 => memory.set_visited(value, self.yes()),
            4 => memory.clear_visited(),
            5 => memory.add_to_remove(value),
            6 => memory.keep(value),
            _ => memory.remember(list, value),
        }
    }

    fn ask(&mut self, state: &State) -> u64 {
        let (kind, site, level) = (self.kind(), self.number(), self.size());
        let mut seen = state.what(kind, site) as u64 ^ state.value_at(kind, site, level) as u64;
        seen ^= state.count(kind, site) as u64 ^ state.stack_size(kind, site) as u64;
        seen ^= u64::from(state.is_empty(kind, site));
        for c in state.container(self.below(4)).into_iter() {
            let secret = self.pick(&Secret::ALL);
            seen ^= u64::from(c.is_hidden(kind, site, level, self.size(), secret));
            seen ^= u64::from(c.is_playable(site)) + c.empty_sites(kind).count() as u64;
            seen ^= c.values(kind.unwrap_or(SiteType::Edge), site).count() as u64;
        }
        let memory = &state.memory;
        seen ^= memory.names().len() as u64 ^ memory.named("a").len() as u64;
        seen ^= u64::from(memory.is_visited(site)) ^ memory.to_remove().len() as u64;
        let player = self.size();
        seen ^= state.owned.sites(player).len() as u64;
        seen ^= state.owned.levels(player, self.number(), site).len() as u64;
        seen ^= state.tracks.positions_after(self.below(3), site, level).len() as u64;
        seen ^ state.players.current_order(player) as u64
            ^ state.situational_key(self.below(8) as u32, &self.numbers())
    }
}

#[test]
fn hostile_input_never_panics() {
    let mut accepted = 0;
    for seed in 0..3000 {
        let mut chance = Chance(seed);
        let Ok(layout) = Layout::new(chance.features()) else { continue };
        accepted += 1;
        let mut state = State::new(Arc::new(layout));
        let mut saved = state.clone();
        for step in 0..120 {
            if chance.yes() {
                chance.change_container(&mut state);
            } else {
                chance.change_rest(&mut state);
            }
            chance.ask(&state);
            if step % 40 == 39 {
                std::mem::swap(&mut state, &mut saved);
                saved = state.clone();
            }
        }
    }
    assert!(accepted > 2000, "only {accepted} layouts were accepted");
}
