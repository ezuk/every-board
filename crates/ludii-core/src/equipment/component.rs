//! Pieces, dice, cards, tiles and dominoes.

use crate::board::{Relation, Topology};
use crate::budget::Budget;
use crate::direction::{Direction, Facing};
use crate::language::Call;
use crate::rules::Role;
use crate::site::SiteType;

/// One turn of a large piece's outline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turn {
    /// Step ahead.
    F,
    /// Turn left.
    L,
    /// Turn right.
    R,
}

/// A line drawn across a tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TilePath {
    /// The side it starts on.
    pub from: i32,
    /// Which place on that side.
    pub from_slot: i32,
    /// The side it ends on.
    pub to: i32,
    /// Which place on that side.
    pub to_slot: i32,
    /// Its colour number.
    pub colour: i32,
}

/// What a card is worth and where it belongs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Card {
    /// Its rank.
    pub rank: i32,
    /// Its rank among trumps.
    pub trump_rank: i32,
    /// Its value among trumps.
    pub trump_value: i32,
    /// Its suit, counted from 1.
    pub suit: i32,
    /// Its face, such as `Ace`.
    pub face: &'static str,
}

/// What kind of thing a component is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum ComponentKind {
    /// A piece.
    #[default]
    Piece,
    /// A die, with the numbers on its faces.
    Die {
        /// The numbers, one for each face.
        faces: Vec<i32>,
        /// How many faces it is said to have.
        count: i32,
    },
    /// A playing card.
    Card(Card),
    /// A tile.
    Tile {
        /// How many sides its shape has.
        sides: i32,
        /// How many places each side has.
        slots_per_side: Option<i32>,
        /// The places on each side, when sides differ.
        slots: Option<Vec<i32>>,
        /// The lines drawn on it.
        paths: Option<Vec<TilePath>>,
    },
    /// A domino, with the number on each half.
    Domino(i32, i32),
}

/// One kind of thing that can be put on a site.
#[derive(Clone, Debug, Default)]
pub struct Component {
    /// Its name with the number of its owner, such as `Pawn1`.
    pub name: String,
    /// The name without that number. Dice and cards have none.
    pub short_name: Option<String>,
    /// What it is.
    pub kind: ComponentKind,
    /// The player who owns it, 0 for nobody, or one more than the number of players for everyone.
    pub owner: i32,
    /// The role it was given, such as `P1` or `Shared`.
    pub role: Role,
    /// The way it faces, if that was said.
    pub facing: Option<Facing>,
    /// What it is worth, or -1.
    pub value: i32,
    /// The largest local state, or -1.
    pub max_state: i32,
    /// The largest count on a site, or -1.
    pub max_count: i32,
    /// The largest value, or -1.
    pub max_value: i32,
    /// The outlines of a large piece, one for each shape it can take.
    pub walks: Option<Vec<Vec<Turn>>>,
    /// The bias of a die or card, if given.
    pub bias: Option<Vec<i32>>,
    /// The two states it changes between when it is flipped.
    pub flips: Option<(i32, i32)>,
    /// The rule for its moves, if it has one of its own.
    pub moves: Option<Call>,
}

impl Component {
    /// Whether it covers more than one site.
    pub fn is_large(&self) -> bool {
        self.walks.is_some()
    }

    /// The cells that a large piece covers when its root is on `start` in local state `state`.
    ///
    /// The state picks the starting direction and then the outline. Empty if the outline leaves the
    /// board or the budget runs out.
    pub fn covers(&self, topology: &Topology, start: i32, state: i32, budget: &Budget) -> Vec<i32> {
        let cells = topology.cells.len();
        let ways = topology.directions(SiteType::Cell, Relation::Orthogonal);
        let Some(walks) = &self.walks else { return vec![] };
        if ways.is_empty() || usize::try_from(start).is_ok_and(|start| start >= cells) {
            return vec![];
        }
        let state = usize::try_from(state).unwrap_or(0);
        let mut covered = vec![start];
        let Some(walk) = walks.get(state / ways.len()) else { return covered };
        let (mut site, mut way) = (start, ways[state % ways.len()]);
        for &turn in walk {
            if !budget.spend(1) {
                return vec![];
            }
            let turned = |way: Facing| match turn {
                Turn::L => way.left(),
                _ => way.right(),
            };
            if turn == Turn::F {
                let direction: Direction = way.direction();
                let ahead = topology.step(SiteType::Cell, site, SiteType::Cell, direction).last();
                let Some(ahead) = ahead else { return vec![] };
                if !covered.contains(&ahead) {
                    covered.push(ahead);
                }
                site = ahead;
            } else {
                way = turned(way);
                // No family of directions has more members than this.
                for _ in 0..18 {
                    if ways.contains(&way) {
                        break;
                    }
                    way = turned(way);
                }
            }
        }
        covered
    }
}
