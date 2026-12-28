//! What has been learnt about the moves near the position.
//!
//! A node stands for a line of choices, not for a position: with dice and hidden pieces the same line
//! leads to different positions, and each time only the moves that are legal then are looked at.

use ludii_core::chance::Chance;
use ludii_core::maths;

/// The most moves and lines that are remembered, which keeps the tree below about 60 MB. The search
/// goes on inside it.
const MOST_ARMS: usize = 500_000;
const MOST_NODES: usize = 200_000;
/// How much the search prefers moves that it has seldom tried.
const EXPLORE: f64 = 0.7;
/// How many moves are tried at a node before any is tried again, and how fast more are let in.
const FIRST_WIDTH: usize = 16;
const WIDENING: usize = 4;

#[derive(Clone, Debug, Default)]
pub(crate) struct Node {
    visits: u32,
    /// Sorted by the number of the move.
    arms: Vec<Arm>,
}

#[derive(Clone, Copy, Debug)]
struct Arm {
    id: u64,
    total: f64,
    visits: u32,
    /// How often it could have been chosen.
    offered: u32,
    /// The node that follows, or 0 while there is none.
    child: u32,
    mover: u8,
    /// Nothing more can be found behind it.
    closed: bool,
}

/// A choice of the search: a node and one of its moves.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Choice {
    pub(crate) node: u32,
    id: u64,
}

/// What a node has to say about the next move.
pub(crate) enum Pick {
    /// This one of the moves offered, which has been tried before or not.
    Take { at: usize, choice: Option<Choice>, new: bool },
    /// Every one of them is closed.
    Closed,
}

#[derive(Clone, Debug)]
pub(crate) struct Tree {
    nodes: Vec<Node>,
    arms: usize,
    exhausted: bool,
}

impl Default for Tree {
    fn default() -> Self {
        Self { nodes: vec![Node::default()], arms: 0, exhausted: false }
    }
}

impl Node {
    fn find(&self, id: u64) -> Result<usize, usize> {
        self.arms.binary_search_by_key(&id, |arm| arm.id)
    }
}

impl Tree {
    /// Chooses among some moves of one seat, given by their numbers.
    pub(crate) fn pick(
        &mut self,
        node: u32,
        ids: &[u64],
        mover: i32,
        chance: &mut dyn Chance,
    ) -> Pick {
        let full = self.arms >= MOST_ARMS;
        let Some(here) = self.nodes.get_mut(node as usize) else {
            return Pick::Take { at: random(ids.len(), chance), choice: None, new: true };
        };
        let (mut known, mut unknown) = (vec![], vec![]);
        for (at, &id) in ids.iter().enumerate() {
            match here.find(id) {
                Ok(arm) => {
                    here.arms[arm].offered = here.arms[arm].offered.saturating_add(1);
                    known.push((at, arm));
                }
                Err(_) => unknown.push(at),
            }
        }
        let open = known.iter().filter(|&&(_, arm)| !here.arms[arm].closed).count();
        let width = FIRST_WIDTH.max(WIDENING * (here.visits as usize).isqrt());
        if !unknown.is_empty() && open < width && !full {
            let at = unknown[random(unknown.len(), chance)];
            let id = ids[at];
            if let Err(place) = here.find(id) {
                let mover = u8::try_from(mover).unwrap_or(0);
                let arm =
                    Arm { id, total: 0.0, visits: 0, offered: 1, child: 0, mover, closed: false };
                here.arms.insert(place, arm);
                self.arms += 1;
            }
            return Pick::Take { at, choice: Some(Choice { node, id }), new: true };
        }
        let score = |arm: &Arm| {
            if arm.visits == 0 {
                return f64::INFINITY;
            }
            let visits = f64::from(arm.visits);
            // The square root is exact on every platform.
            let doubt = (maths::ln(f64::from(arm.offered.max(1))) / visits).sqrt();
            arm.total / visits + EXPLORE * doubt
        };
        let mut best: Option<(usize, f64)> = None;
        for &(at, arm) in &known {
            let arm = &here.arms[arm];
            let value = score(arm);
            if !arm.closed && best.is_none_or(|(_, most)| value > most) {
                best = Some((at, value));
            }
        }
        match best {
            Some((at, _)) => {
                Pick::Take { at, choice: Some(Choice { node, id: ids[at] }), new: false }
            }
            // Without room for more, any move will do.
            None if !unknown.is_empty() => {
                let at = unknown[random(unknown.len(), chance)];
                Pick::Take { at, choice: None, new: true }
            }
            None => Pick::Closed,
        }
    }

    /// The node behind a choice, which is made if there is room.
    pub(crate) fn follow(&mut self, choice: Choice) -> Option<u32> {
        let room = self.nodes.len() < MOST_NODES;
        let next = u32::try_from(self.nodes.len()).ok()?;
        let node = self.nodes.get_mut(choice.node as usize)?;
        let arm = node.find(choice.id).ok()?;
        match node.arms[arm].child {
            0 if room => {
                node.arms[arm].child = next;
                self.nodes.push(Node::default());
                Some(next)
            }
            0 => None,
            child => Some(child),
        }
    }

    /// Records what one game brought to the seat that made a choice.
    pub(crate) fn credit(&mut self, choice: Choice, worth: &[f64]) {
        let Some(node) = self.nodes.get_mut(choice.node as usize) else { return };
        node.visits = node.visits.saturating_add(1);
        if let Ok(arm) = node.find(choice.id) {
            let arm = &mut node.arms[arm];
            arm.visits = arm.visits.saturating_add(1);
            arm.total += worth.get(usize::from(arm.mover)).copied().unwrap_or(0.0);
        }
    }

    /// Records that nothing can be found behind a choice, or anywhere if there is none.
    pub(crate) fn close(&mut self, choice: Option<Choice>) {
        let Some(choice) = choice else {
            self.exhausted = true;
            return;
        };
        if let Some(node) = self.nodes.get_mut(choice.node as usize)
            && let Ok(arm) = node.find(choice.id)
        {
            node.arms[arm].closed = true;
        }
    }

    /// Whether every line has been followed to its end.
    pub(crate) fn is_exhausted(&self) -> bool {
        self.exhausted
    }

    /// For each move of the position: how often it was tried, and how well it did.
    pub(crate) fn root_stats(&self, ids: &[u64]) -> Vec<(u32, f64)> {
        let root = &self.nodes[0];
        let stats = |&id: &u64| match root.find(id) {
            Ok(arm) if root.arms[arm].visits > 0 => {
                let arm = &root.arms[arm];
                (arm.visits, arm.total / f64::from(arm.visits))
            }
            _ => (0, 0.0),
        };
        ids.iter().map(stats).collect()
    }

    #[cfg(test)]
    pub(crate) fn size(&self) -> (usize, usize) {
        (self.nodes.len(), self.arms)
    }
}

/// A number below `bound`.
pub(crate) fn random(bound: usize, chance: &mut dyn Chance) -> usize {
    chance.below(u32::try_from(bound).unwrap_or(u32::MAX).max(1)) as usize
}
