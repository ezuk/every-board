//! Walks over the board: steps ahead with turns in between, such as the jump of a knight.

use std::sync::{Arc, OnceLock};

use super::{Bool, Builder, Context, Int, Result, WalkStep};
use crate::board::{Relation, Topology};
use crate::budget::Budget;
use crate::direction::Facing;
use crate::language::Call;
use crate::region::Region;
use crate::site::SiteType;

/// Someone who walks from site to site.
#[derive(Clone, Copy, Debug)]
pub(super) struct Walker<'a> {
    board: &'a Topology,
    kind: SiteType,
    pub(super) at: i32,
    facing: Facing,
}

impl<'a> Walker<'a> {
    /// A walker on a site for each orthogonal direction of the board, facing that way.
    pub(super) fn every_way(
        board: &'a Topology,
        kind: SiteType,
        at: i32,
    ) -> impl Iterator<Item = Self> {
        let ways = board.directions(kind, Relation::Orthogonal).iter();
        ways.map(move |&facing| Self { board, kind, at, facing })
    }

    /// Takes one step of a walk, unless that leads off the board.
    pub(super) fn take(&mut self, step: WalkStep) -> Option<()> {
        match step {
            WalkStep::F => {
                let ahead = self.facing.direction();
                self.at = self.board.step(self.kind, self.at, self.kind, ahead).last()?;
            }
            WalkStep::R => self.facing = self.turned(Facing::right)?,
            WalkStep::L => self.facing = self.turned(Facing::left)?,
        }
        Some(())
    }

    /// The nearest of the board's directions to one side.
    fn turned(&self, side: fn(Facing) -> Facing) -> Option<Facing> {
        // No family of directions has more than this many.
        const MOST: usize = 18;
        let ways = self.board.directions(self.kind, Relation::Orthogonal);
        let turned = std::iter::successors(Some(side(self.facing)), |&way| Some(side(way)));
        turned.take(MOST).find(|way| ways.contains(way))
    }
}

/// The sites where walks from a site end.
#[derive(Clone, Debug)]
pub struct Walk {
    kind: SiteType,
    from: Int,
    walks: Vec<Vec<WalkStep>>,
    /// Whether the walks are taken from every orthogonal direction, not only the first. They are if
    /// nothing says.
    rotations: Option<Bool>,
    /// The ends from each site of the board, once they have been worked out. There is no place to
    /// keep them if they can change during play.
    known: Arc<[OnceLock<Region>]>,
}

impl Walk {
    pub(super) fn new(
        kind: SiteType,
        from: Int,
        walks: Vec<Vec<WalkStep>>,
        rotations: Option<Bool>,
        board: &Topology,
    ) -> Self {
        let fixed = matches!(rotations, None | Some(Bool::Const(_)));
        let kept = if fixed { board.elements(kind).len() } else { 0 };
        let known = (0..kept).map(|_| OnceLock::new()).collect();
        Self { kind, from, walks, rotations, known }
    }

    pub(super) fn eval(&self, ctx: &mut Context<'_>) -> Region {
        let from = self.from.eval(ctx);
        let all = self.rotations.as_ref().is_none_or(|rotations| rotations.eval(ctx));
        let board = ctx.board();
        // Walks only go over the board.
        if board.element(self.kind, from).is_none() || !ctx.budget.spend(1) {
            return Region::new();
        }
        let known = usize::try_from(from).ok().and_then(|site| self.known.get(site));
        if let Some(ends) = known.and_then(OnceLock::get) {
            return ends.clone();
        }
        let follow = || self.follow_all(board, from, all, ctx.budget);
        let Some(known) = known else { return follow() };
        let ends = ctx.budget.to_keep(follow);
        if !ctx.budget.is_spent() {
            known.get_or_init(|| ends.clone());
        }
        ends
    }

    /// The ends of every walk from a site, starting in every direction or only the first.
    fn follow_all(&self, board: &Topology, from: i32, all: bool, budget: &Budget) -> Region {
        let mut ends = Region::new();
        let ways = if all { usize::MAX } else { 1 };
        for start in Walker::every_way(board, self.kind, from).take(ways) {
            for walk in &self.walks {
                if !budget.spend(walk.len() as u32 + 1) {
                    return ends;
                }
                let mut walker = start;
                if walk.iter().all(|&step| walker.take(step).is_some()) {
                    ends.insert(walker.at);
                }
            }
        }
        ends
    }

    /// Builds `(sites {{F F R F}} ...)`.
    pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Option<Self>> {
        if call.path() != "functions.region.sites.Sites" || !call.has_parameter("possibleSteps") {
            return Ok(None);
        }
        let args = b.args(call);
        Ok(Some(Self::new(
            args.kind("elementType")?,
            args.or("index", Int::from())?,
            args.get("possibleSteps")?,
            args.get("rotations")?,
            &b.equipment.board.topology,
        )))
    }
}
