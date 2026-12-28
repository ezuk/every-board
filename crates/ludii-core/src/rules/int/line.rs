//! The longest line on the board: `(count SizeBiggestLine ...)`.

use crate::direction::Direction;
use crate::language::Call;
use crate::rules::{Bool, Builder, Context, Result};
use crate::site::SiteType;

/// How long the longest line of sites that pass a test is.
#[derive(Clone, Debug)]
pub struct BiggestLine {
    kind: SiteType,
    direction: Direction,
    /// Sees the site as `(to)`. Without it, the site has to be occupied.
    test: Option<Bool>,
}

impl BiggestLine {
    pub(super) fn eval(&self, ctx: &mut Context<'_>) -> i32 {
        let board = ctx.board();
        let count = board.elements(self.kind).len();
        let mut passing = vec![false; count];
        // Java leaves `(to)` on the last site of the board.
        for (site, passes) in passing.iter_mut().enumerate() {
            if !ctx.budget.spend(1) {
                return 0;
            }
            ctx.vars.to = site as i32;
            *passes = match &self.test {
                Some(test) => test.eval(ctx),
                None => ctx.play.state.what(self.kind, site as i32) != 0,
            };
        }
        // Java compares the numbers of edges with those of vertices, and gives up on a larger one.
        let known = if self.kind == SiteType::Edge { board.vertices.len() } else { count };
        if let Some(beyond) = (known..count).find(|&site| passing[site]) {
            ctx.vars.to = beyond as i32;
            return -1;
        }
        let passes = |site: i32| passing.get(site as usize) == Some(&true);
        let run = |sites: &[i32]| sites.iter().skip(1).take_while(|&&site| passes(site)).count();
        let mut biggest = 0;
        for pivot in (0..count as i32).filter(|&site| passes(site)) {
            for radial in board.distinct_radials(self.kind, pivot, self.direction) {
                if !ctx.budget.spend(radial.sites().len() as u32) {
                    return biggest;
                }
                let other_way = radial.opposite().map_or(0, |opposite| run(opposite.sites()));
                biggest = biggest.max(1 + (run(radial.sites()) + other_way) as i32);
            }
        }
        biggest
    }
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Option<BiggestLine>> {
    if call.path() != "functions.ints.count.Count" || call.word() != "SizeBiggestLine" {
        return Ok(None);
    }
    let args = b.args(call);
    Ok(Some(BiggestLine {
        kind: args.kind("type")?,
        direction: args.or("directions", Direction::Adjacent)?,
        test: args.get("if")?,
    }))
}
