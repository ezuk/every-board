//! One game played on from the position: first by what the tree knows, then at random.

use ludii_core::game::{Flags, Game, Match, MatchTrial};
use ludii_core::play::Effect;
use ludii_core::rules::Mode;

use crate::ply::Plies;
use crate::root::Root;
use crate::tree::{Choice, Pick, Tree, random};
use crate::{moves, worth};

/// How many moves a game is played on before it is cut off.
const LONGEST: u32 = 300;
/// The work after which it is cut off too, so that huge games still get many tries.
const COSTLIEST: u64 = 1 << 22;

/// Whether a game is a puzzle whose moves can be found once and then played.
pub(crate) fn is_puzzle(game: &Game) -> bool {
    game.layout.features().players == 1 && !game.random && !game.flags.has(Flags::HIDDEN)
}

#[derive(Clone, Debug)]
pub(crate) struct Walk {
    world: MatchTrial,
    /// The moves that the first player can choose from, as numbers in the list of the world.
    first: Vec<usize>,
    /// Where the tree is followed. None once the walk has left it.
    node: Option<u32>,
    path: Vec<Choice>,
    /// The choice that led to `node`.
    last: Option<Choice>,
    plies: u32,
    spent: u64,
    /// The moves made so far, kept for puzzles.
    line: Vec<usize>,
}

/// The moves to make at one point, and the choices of the tree behind them.
struct Decision {
    choices: Vec<usize>,
    /// Each with whether it is new. That of the searching seat comes first.
    picked: Vec<(Choice, bool)>,
}

/// What became of one step.
pub(crate) enum Step {
    On,
    Done,
    /// The walk has nothing to tell.
    Dropped,
}

impl Walk {
    /// Starts from the position, with whatever the player cannot see made up afresh. None if no
    /// real move can be made in what was made up.
    pub(crate) fn new(plies: &mut Plies<'_>, root: &Root<'_>) -> Option<Self> {
        let (world, both) = root.imagine(plies)?;
        let first: Vec<usize> = both.into_iter().map(|[there, _]| there).collect();
        let node = Some(0);
        (!first.is_empty()).then_some(Self {
            world,
            first,
            node,
            path: vec![],
            last: None,
            plies: 0,
            spent: 0,
            line: vec![],
        })
    }

    pub(crate) fn step(&mut self, plies: &mut Plies<'_>, tree: &mut Tree, seat: i32) -> Step {
        let ended = self.world.is_over() || self.world.legal().is_empty();
        if ended || self.plies >= LONGEST || self.spent >= COSTLIEST {
            return Step::Done;
        }
        let Some(Decision { choices, picked }) = self.choose(plies, tree, seat) else {
            // Every move here is closed, so the choice that led here is too.
            tree.close(self.last);
            return Step::Dropped;
        };
        let ours = picked.iter().copied().find(|&(choice, _)| Some(choice.node) == self.node);
        let before = plies.spent();
        if !plies.make(&mut self.world, &choices) {
            if plies.is_cancelled() {
                return Step::On;
            }
            if plies.has_given_up() {
                // The game is cut off here, and the choice counts for what the position is worth.
                self.path.extend(picked.iter().map(|&(choice, _)| choice));
                return Step::Done;
            }
            // The rules cannot carry this out, so there is no use in trying it again.
            return ours.map_or(Step::Done, |(choice, _)| {
                tree.close(Some(choice));
                Step::Dropped
            });
        }
        self.spent += plies.spent() - before;
        self.plies += 1;
        if is_puzzle(plies.game.game(&self.world)) {
            self.line.extend(choices.first());
        }
        self.path.extend(picked.iter().map(|&(choice, _)| choice));
        // The tree grows by one node for each game, behind a move that was tried before.
        self.last = ours.map(|(choice, _)| choice);
        self.node = match ours {
            Some((choice, false)) => tree.follow(choice),
            _ => None,
        };
        Step::On
    }

    /// Chooses what to do now, for one player or for all who move at once.
    fn choose(&self, plies: &mut Plies<'_>, tree: &mut Tree, seat: i32) -> Option<Decision> {
        let legal = self.world.legal();
        let game = plies.game.game(&self.world);
        let goes_on = legal.len() == 1
            && legal[0].actions.iter().any(|a| matches!(a.effect, Effect::NextInstance));
        let together = game.mode == Mode::Simultaneous && !goes_on;
        let all = if self.plies == 0 { self.first.clone() } else { (0..legal.len()).collect() };
        let choosers: Vec<(i32, Vec<usize>)> = if together {
            let active = self.world.play().standing.active_players();
            let of = |mover| all.iter().copied().filter(|&at| legal[at].mover == mover).collect();
            active.map(|mover| (self.world.seat_of(mover), of(mover))).collect()
        } else {
            vec![(worth::mover(&self.world), all)]
        };
        let ids = self.node.map(|_| moves::ids(plies.game, &self.world));
        let (mut choices, mut picked) = (vec![], vec![]);
        for (mover, theirs) in choosers.into_iter().filter(|(_, theirs)| !theirs.is_empty()) {
            let (Some(node), Some(ids)) = (self.node, &ids) else {
                choices.push(theirs[random(theirs.len(), plies.chance)]);
                continue;
            };
            plies.charge(theirs.len() as u64);
            let offered: Vec<u64> = theirs.iter().map(|&at| ids[at]).collect();
            match tree.pick(node, &offered, mover, plies.chance) {
                Pick::Take { at, choice, new } => {
                    choices.push(theirs[at]);
                    if let Some(choice) = choice {
                        if mover == seat {
                            picked.insert(0, (choice, new));
                        } else {
                            picked.push((choice, new));
                        }
                    }
                }
                Pick::Closed => return None,
            }
        }
        Some(Decision { choices, picked })
    }

    /// Tells the tree how the game went. In a puzzle, gives the moves if they solve it.
    pub(crate) fn finish(self, game: &Match, tree: &mut Tree) -> Option<Vec<usize>> {
        let worth = worth::of(game, &self.world);
        // A win that comes sooner is a little better, and so is a loss that comes later.
        let patience = 1.0 - 0.0005 * f64::from(self.plies.min(LONGEST));
        let worth: Vec<f64> = worth.iter().map(|w| 0.5 + (w - 0.5) * patience).collect();
        self.path.iter().for_each(|&choice| tree.credit(choice, &worth));
        if !is_puzzle(game.game(&self.world)) {
            return None;
        }
        if worth::is_won(&self.world, 1) {
            return Some(self.line);
        }
        // A dead end that the tree reaches needs no second visit.
        if self.world.is_over() && self.path.len() == self.plies as usize {
            tree.close(self.path.last().copied());
        }
        None
    }
}
