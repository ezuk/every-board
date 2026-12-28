//! Groups that are closed in: `(enclose ...)`.

use super::{Around, effect_or_removal, holds_between, mark};
use crate::board::Topology;
use crate::direction::Direction;
use crate::language::Call;
use crate::play::Move;
use crate::rules::moves::parts::{Apply, Between, directions};
use crate::rules::{Bool, Builder, Context, Directions, Int, Result, Var, View};

/// Takes the groups next to a site that are left without room.
#[derive(Clone, Debug)]
pub(in crate::rules::moves) struct Enclose {
    around: Around,
    directions: Directions,
    target: Bool,
    /// Whether the condition on targets speaks of empty sites. Room is then a site that fails it,
    /// and what surrounds a group has to be connected.
    target_may_be_empty: bool,
    /// How many empty sites a group can contain and still be taken.
    empty_allowed: Int,
    effect: Apply,
}

/// A set of sites that remembers the order in which they came.
struct Group {
    sites: Vec<i32>,
    has: Vec<bool>,
}

impl Group {
    fn new(size: usize) -> Self {
        Self { sites: vec![], has: vec![false; size] }
    }

    fn contains(&self, site: i32) -> bool {
        usize::try_from(site).is_ok_and(|site| self.has.get(site) == Some(&true))
    }

    fn add(&mut self, site: i32) {
        if let Ok(at) = usize::try_from(site)
            && let Some(has) = self.has.get_mut(at)
            && !*has
        {
            *has = true;
            self.sites.push(site);
        }
    }
}

impl Enclose {
    pub(super) fn generate(&self, ctx: &mut Context<'_>) -> Vec<Move> {
        let Some(from) = self.around.site(ctx) else { return vec![] };
        let kind = self.around.kind;
        if ctx.play.state.what(kind, from) <= 0 {
            return vec![];
        }
        let allowed = self.empty_allowed.eval(ctx);
        let board = ctx.board();
        let size = board.elements(kind).len();
        let mut targets = Group::new(size);
        for to in self.neighbours(board, from, ctx) {
            if !targets.contains(to)
                && (holds_between(&self.target, to, ctx)
                    || allowed > 0 && ctx.play.state.what(kind, to) == 0)
            {
                targets.add(to);
            }
        }
        let mut checked = vec![false; size];
        let mut moves = vec![];
        for &target in &targets.sites {
            if checked[target as usize] || !ctx.budget.spend(1) {
                continue;
            }
            let Some(group) = self.group(board, target, allowed, &mut checked, ctx) else {
                continue;
            };
            if !self.is_closed_in(board, &group, ctx) {
                continue;
            }
            for &site in &group.sites {
                ctx.vars.between = site;
                moves.extend(self.effect.generate(ctx));
            }
            mark(&mut moves, &group.sites);
        }
        moves
    }

    /// The sites one step away, in the order of the directions.
    fn neighbours(&self, board: &Topology, site: i32, ctx: &mut Context<'_>) -> Vec<i32> {
        let kind = self.around.kind;
        let ways = self.directions.eval(View::from(kind, site), ctx);
        ways.iter().flat_map(|&way| board.step(kind, site, kind, way)).collect()
    }

    /// The group that `start` belongs to, unless it has more empty neighbours than allowed.
    fn group(
        &self,
        board: &Topology,
        start: i32,
        mut allowed: i32,
        checked: &mut [bool],
        ctx: &mut Context<'_>,
    ) -> Option<Group> {
        let kind = self.around.kind;
        if allowed > 0 && ctx.play.state.what(kind, start) == 0 {
            allowed -= 1;
        }
        let mut group = Group::new(checked.len());
        group.add(start);
        let mut at = 0;
        while let Some(&site) = group.sites.get(at) {
            for to in self.neighbours(board, site, ctx) {
                if group.contains(to) {
                    continue;
                }
                if holds_between(&self.target, to, ctx) {
                    group.add(to);
                } else if ctx.play.state.what(kind, to) == 0 {
                    if allowed <= 0 {
                        return None;
                    }
                    allowed -= 1;
                    group.add(to);
                }
            }
            checked[site as usize] = true;
            at += 1;
        }
        Some(group)
    }

    /// Whether there is no room next to a group.
    fn is_closed_in(&self, board: &Topology, group: &Group, ctx: &mut Context<'_>) -> bool {
        let kind = self.around.kind;
        let mut wall = Group::new(group.has.len());
        for &site in &group.sites {
            for to in self.neighbours(board, site, ctx) {
                if group.contains(to) || wall.contains(to) {
                    continue;
                }
                let room = if self.target_may_be_empty {
                    holds_between(&self.target, to, ctx)
                } else {
                    ctx.play.state.what(kind, to) == 0
                };
                if room {
                    return false;
                }
                wall.add(to);
            }
        }
        !self.target_may_be_empty || self.is_connected(board, wall.sites)
    }

    /// Whether Java's walk through the sites gets to all of them.
    fn is_connected(&self, board: &Topology, mut wall: Vec<i32>) -> bool {
        let kind = self.around.kind;
        let Some(&first) = wall.first() else { return true };
        let mut site = first;
        while wall.len() > 1 {
            let mut steps = board.step(kind, site, kind, Direction::All);
            let Some(next) = steps.find(|to| wall.contains(to)) else { return false };
            wall.retain(|&other| other != site);
            site = next;
        }
        true
    }
}

/// Whether a condition speaks of empty, friendly and enemy sites, as Java's concepts record it.
/// A negation turns one into the other two.
fn speaks_of(call: &Call) -> [bool; 3] {
    let mut found = [false; 3];
    for arg in &call.args {
        for inner in arg.calls() {
            let below = speaks_of(inner);
            found = std::array::from_fn(|i| found[i] || below[i]);
        }
    }
    let [empty, friend, enemy] = found;
    match (call.name(), call.word()) {
        ("Is", "Empty") => [true, friend, enemy],
        ("Is", "Friend") => [empty, true, enemy],
        ("Is", "Enemy") => [empty, friend, true],
        ("Not", _) if friend => [true, false, true],
        ("Not", _) if enemy => [true, true, false],
        ("Not", _) if empty => [false, true, true],
        _ => found,
    }
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Enclose> {
    let args = b.args(call);
    let between = args.get::<Option<Between>>("between")?.unwrap_or_default();
    let test = call.arg("between").call().and_then(|between| between.arg("if").call());
    let mut around = Around::build(call, b, Int::last_to())?;
    around.kind = args.kind("type")?;
    Ok(Enclose {
        around,
        directions: directions(args)?,
        target_may_be_empty: test.is_some_and(|test| speaks_of(test)[0]),
        target: between.test.unwrap_or_else(|| Bool::is_enemy(Int::Var(Var::Between))),
        empty_allowed: args.or("numException", Int::Const(0))?,
        effect: effect_or_removal(between.apply, Var::Between, b),
    })
}
