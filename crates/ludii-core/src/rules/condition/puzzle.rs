//! Constraints of deduction puzzles.
//!
//! A variable is settled once it has exactly one value left. Most constraints hold as long as the
//! settled values do not break them.

use std::sync::Arc;

use super::Bool;
use crate::language::Call;
use crate::rules::{Args, Builder, Context, Int, Result, Sites, StaticRegion, Var};
use crate::site::SiteType;

/// A constraint on the values of a deduction puzzle.
#[derive(Clone, Debug)]
pub enum Puzzle {
    /// No value comes twice.
    AllDifferent(AllDifferent),
    /// Some sites hold a value a given number of times.
    Count { kind: Option<SiteType>, region: Option<Sites>, what: Int, result: Int },
    /// The values of some sites add up to a number.
    Sum(Sum),
    /// No two rows hold the same values in the same order, and the like for each word that the
    /// equipment names.
    Unique(SiteType),
    /// A condition holds with `from` at every site of a kind.
    ForEvery(SiteType, Bool),
    /// A condition holds for every hint.
    ForHints(Bool),
    /// Every constraint holds, counting each open variable as 0.
    Solved,
}

/// No value comes twice among some sites, or within any region of the equipment.
#[derive(Clone, Debug)]
pub struct AllDifferent {
    kind: Option<SiteType>,
    region: Option<Sites>,
    except: Vec<Int>,
}

/// The values of some sites, or of each list of the regions with a name like this, add up to a
/// number.
#[derive(Clone, Debug)]
pub struct Sum {
    kind: SiteType,
    region: Option<Sites>,
    name: Arc<str>,
    result: Int,
}

/// Whether no settled value comes twice. A 0 is wrong unless it is one of the exceptions.
fn differ(
    ctx: &mut Context<'_>,
    kind: SiteType,
    sites: impl IntoIterator<Item = i32>,
    except: &[i32],
) -> bool {
    let mut seen = vec![];
    for site in sites {
        if !ctx.budget.spend(1) {
            break;
        }
        let Some(value) = ctx.settled(kind, site) else { continue };
        if except.contains(&value) {
            continue;
        }
        if value == 0 || seen.contains(&value) {
            return false;
        }
        seen.push(value);
    }
    true
}

/// Looks at each settled value of some sites. Says whether all of the sites are settled.
fn each_settled(
    ctx: &Context<'_>,
    kind: SiteType,
    sites: impl IntoIterator<Item = i32>,
    mut look: impl FnMut(i32),
) -> bool {
    let mut complete = true;
    for site in sites {
        if !ctx.budget.spend(1) {
            break;
        }
        match ctx.settled(kind, site) {
            Some(value) => look(value),
            None => complete = false,
        }
    }
    complete
}

/// What the settled sites add up to, and whether all of them are settled.
fn total(ctx: &Context<'_>, kind: SiteType, sites: impl IntoIterator<Item = i32>) -> (i32, bool) {
    let mut sum = 0_i32;
    let complete = each_settled(ctx, kind, sites, |value| sum = sum.wrapping_add(value));
    (sum, complete)
}

/// Whether a count or a sum can still come out right.
fn possible((found, complete): (i32, bool), wanted: i32) -> bool {
    found <= wanted && (!complete || found == wanted)
}

/// In a puzzle, `<` and the like compare the values at two sites. There is nothing to compare, and
/// the condition holds, while either is open. Java does this even where the numbers are counts.
///
/// It compares two fixed sites only once, before the game starts. No site has a value then, unless
/// there is just one to choose from. All values are equal in that case.
pub(super) fn compared(ctx: &Context<'_>, a: i32, b: i32, fixed: bool) -> Option<(i32, i32)> {
    let kind = ctx.game.default_site;
    if fixed {
        return ctx.play.state.layout().starts_settled(kind).then_some((0, 0));
    }
    Some((ctx.settled(kind, a)?, ctx.settled(kind, b)?))
}

impl Puzzle {
    pub(super) fn eval(&self, ctx: &mut Context<'_>) -> bool {
        match self {
            Self::AllDifferent(all) => all.holds(None, ctx),
            Self::Count { kind, region, what, result } => {
                let Some(region) = region else { return false };
                let kind = kind.unwrap_or(ctx.game.default_site);
                let (what, result) = (what.eval(ctx), result.eval(ctx));
                let (sites, mut count) = (region.eval(ctx), 0);
                let found = |value| count += i32::from(value == what);
                let complete = each_settled(ctx, kind, sites.iter(), found);
                possible((count, complete), result)
            }
            Self::Sum(sum) => sum.eval(ctx),
            Self::Unique(kind) => {
                let mut lists = ctx.game.regions.iter().flat_map(|region| &region.lists);
                lists.all(|lists| all_unlike(ctx, *kind, &lists.all))
            }
            Self::ForEvery(kind, condition) => for_every(ctx, *kind, condition),
            Self::ForHints(condition) => for_hints(ctx, condition),
            Self::Solved => solved(ctx),
        }
    }

    /// Whether the constraint holds, if it did before one variable got its value.
    pub(crate) fn still_holds(&self, changed: i32, ctx: &mut Context<'_>) -> bool {
        match self {
            Self::AllDifferent(all) => all.holds(Some(changed), ctx),
            _ => self.eval(ctx),
        }
    }

    /// The variables that the constraint names, in Java's order. A constraint on every site of a
    /// kind names them all and ends the list.
    pub(crate) fn variables(&self, ctx: &mut Context<'_>, found: &mut Vec<i32>) -> bool {
        let region = match self {
            Self::ForEvery(..) | Self::ForHints(_) => {
                let kind = ctx.game.default_site;
                found.extend(0..ctx.board().elements(kind).len() as i32);
                return true;
            }
            Self::AllDifferent(AllDifferent { region, .. }) | Self::Sum(Sum { region, .. }) => {
                region.as_ref()
            }
            Self::Unique(_) => None,
            Self::Count { .. } | Self::Solved => return false,
        };
        match region {
            Some(region) => found.extend(region.eval(ctx).iter()),
            None => {
                for region in &ctx.game.regions {
                    region.every_list(ctx, |_, _, sites| {
                        found.extend(sites);
                        true
                    });
                }
            }
        }
        false
    }
}

impl AllDifferent {
    /// With `changed`, it held before that variable got its value, so only the lists that the
    /// variable is in need another look.
    fn holds(&self, changed: Option<i32>, ctx: &mut Context<'_>) -> bool {
        let kind = self.kind.unwrap_or(ctx.game.default_site);
        let except: Vec<i32> = self.except.iter().map(|value| value.eval(ctx)).collect();
        if let Some(region) = &self.region {
            let region = region.eval(ctx);
            return differ(ctx, kind, region.iter(), &except);
        }
        // Exceptions and regions that are read off the board may themselves have changed.
        let fixed = self.except.iter().all(|value| matches!(value, Int::Const(_)));
        let changed = changed.filter(|_| fixed);
        let mut regions = ctx.game.regions.iter();
        regions.all(|region| {
            let changed = changed.filter(|_| !region.changes());
            region.every_list(ctx, |ctx, word, sites| {
                if changed.is_some_and(|changed| !sites.contains(&changed)) {
                    return true;
                }
                // Lines from a site that is open or empty do not count.
                let first = sites.first().and_then(|&first| ctx.settled(kind, first));
                let skip = word == Some(StaticRegion::AllDirections) && first.unwrap_or(0) == 0;
                skip || differ(ctx, kind, sites.iter().copied(), &except)
            })
        })
    }
}

impl Sum {
    fn eval(&self, ctx: &mut Context<'_>) -> bool {
        let mut result = self.result.eval(ctx);
        if let Some(region) = &self.region {
            let sites = region.eval(ctx);
            return possible(total(ctx, self.kind, sites.iter()), result);
        }
        let from_hint = matches!(self.result, Int::Var(Var::Hint) | Int::Hint(_));
        let game = ctx.game;
        // Only the lists of words count here, not regions that list their sites.
        let named = game.regions.iter().filter(|region| region.name.contains(&*self.name));
        let lists = named.flat_map(|region| &region.lists);
        for (at, sites) in lists.flat_map(|lists| lists.all.iter().enumerate()) {
            if from_hint {
                // Java pairs the lists with the hints by number, and leaves the hint set.
                let Some(hint) = game.hints.of(self.kind).get(at) else {
                    ctx.budget.fail("There are fewer hints than regions that need one");
                    return false;
                };
                ctx.vars.hint = hint.value;
                result = self.result.eval(ctx);
            }
            if !possible(total(ctx, self.kind, sites.iter().copied()), result) {
                return false;
            }
        }
        true
    }
}

/// Whether no two of the lists that are complete hold the same values. Java only compares as many
/// values as the earlier list has.
fn all_unlike(ctx: &Context<'_>, kind: SiteType, lists: &[Vec<i32>]) -> bool {
    let mut complete: Vec<Vec<i32>> = vec![];
    for sites in lists {
        let mut values = vec![];
        if !each_settled(ctx, kind, sites.iter().copied(), |value| values.push(value)) {
            continue;
        }
        if !ctx.budget.spend(complete.len() as u32) {
            break;
        }
        if complete.iter().any(|earlier| values.starts_with(earlier)) {
            return false;
        }
        complete.push(values);
    }
    true
}

fn for_every(ctx: &mut Context<'_>, kind: SiteType, condition: &Bool) -> bool {
    let (hint, edge, to) = (ctx.vars.hint, ctx.vars.edge, ctx.vars.to);
    let mut sites = 0..ctx.board().elements(kind).len() as i32;
    let holds = sites.all(|site| {
        ctx.vars.from = site;
        ctx.budget.spend(1) && condition.eval(ctx)
    });
    (ctx.vars.hint, ctx.vars.edge, ctx.vars.to) = (hint, edge, to);
    // Java puts back "to" as "from".
    ctx.vars.from = to;
    holds
}

fn for_hints(ctx: &mut Context<'_>, condition: &Bool) -> bool {
    let (hint, edge, to) = (ctx.vars.hint, ctx.vars.edge, ctx.vars.to);
    let game = ctx.game;
    let holds = game.hints.of(game.default_site).iter().all(|record| {
        ctx.vars.edge = lines_drawn(ctx, record.sites.iter().copied(), record.value);
        if let Some(&first) = record.sites.first() {
            ctx.vars.from = first;
        }
        if let Some(&second) = record.sites.get(1) {
            ctx.vars.to = second;
        }
        ctx.vars.hint = record.value;
        ctx.budget.spend(1) && condition.eval(ctx)
    });
    (ctx.vars.hint, ctx.vars.edge, ctx.vars.to) = (hint, edge, to);
    ctx.vars.from = to;
    holds
}

/// Java's `(edge)` inside a rule for hints: the sum of the edge values around the last of the
/// hint's sites, read as a vertex, or the hint while more could still be drawn.
fn lines_drawn(ctx: &mut Context<'_>, sites: impl Iterator<Item = i32>, hint: i32) -> i32 {
    let (mut drawn, mut complete) = (0, true);
    for site in sites {
        let vertex = ctx.board().element(SiteType::Vertex, site);
        let edges = vertex.map_or(&[][..], |vertex| &vertex.edges);
        let around = total(ctx, SiteType::Edge, edges.iter().map(|&edge| edge as i32));
        drawn = around.0;
        complete &= around.1;
    }
    if !complete && drawn < hint { hint } else { drawn }
}

/// `(is Solved)`: the constraints of the first phase with 0 in every open variable.
fn solved(ctx: &mut Context<'_>) -> bool {
    let game = ctx.game;
    let Some(puzzle) = game.puzzle() else {
        ctx.budget.fail("(is Solved) needs the moves of the game to be (satisfy ...)");
        return false;
    };
    let before = ctx.vars.clone();
    ctx.vars.zeros = Some(Arc::new(ctx.play.variables.iter().copied().collect()));
    let holds = puzzle.holds(ctx);
    ctx.vars = before;
    holds
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Option<Puzzle>> {
    let args = b.args(call);
    let puzzle = match (call.path(), call.word()) {
        ("functions.booleans.deductionPuzzle.ForAll", _) => {
            let condition = args.get("constraint")?;
            match args.call_word("type")? {
                "Hint" => Puzzle::ForHints(condition),
                _ => Puzzle::ForEvery(args.get("type")?, condition),
            }
        }
        ("functions.booleans.deductionPuzzle.all.All", "Different") => {
            let except =
                if args.has("except") { vec![args.get("except")?] } else { args.get("excepts")? };
            let (kind, region) = (args.get("elementType")?, args.get("region")?);
            Puzzle::AllDifferent(AllDifferent { kind, region, except })
        }
        ("functions.booleans.deductionPuzzle.is.Is", word) => is(word, args)?,
        _ => return Ok(None),
    };
    Ok(Some(puzzle))
}

fn is(word: &str, args: Args<'_>) -> Result<Puzzle> {
    Ok(match word {
        "Solved" => Puzzle::Solved,
        "Unique" => Puzzle::Unique(args.or("elementType", SiteType::Cell)?),
        "Count" => Puzzle::Count {
            kind: args.get("type")?,
            region: args.get("region")?,
            what: args.or("of", Int::Const(1))?,
            result: args.get("result")?,
        },
        _ => Puzzle::Sum(Sum {
            kind: args.or("type", SiteType::Cell)?,
            region: args.get("region")?,
            name: args.or("nameRegion", "".into())?,
            result: args.get("result")?,
        }),
    })
}
