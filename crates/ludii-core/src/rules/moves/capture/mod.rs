//! What happens to pieces around the end of a move.

mod enclose;
mod line;
mod sandwich;

use enclose::Enclose;
use line::{Attract, Directional, Push};
use sandwich::{Custodial, Intervene, Surround};

use super::Moves;
use super::parts::{Apply, At, From};
use crate::language::Call;
use crate::play::Move;
use crate::rules::{Bool, Builder, Context, Int, Result, Var};
use crate::site::SiteType;

/// Captures, pushes or attracts pieces around a site.
#[derive(Clone, Debug)]
pub(super) enum Capture {
    /// Takes lines of pieces between the site and a friend.
    Custodial(Custodial),
    /// Takes pieces on both sides of the site.
    Intervene(Intervene),
    /// Takes neighbours of the site that have friends on every side.
    Surround(Surround),
    /// Takes groups around the site that have no room left.
    Enclose(Enclose),
    /// Takes the lines of pieces that start next to the site.
    Directional(Directional),
    /// Pushes a line of pieces one site further.
    Push(Push),
    /// Draws the pieces on each line towards the site.
    Attract(Attract),
}

impl Capture {
    /// Whether Java forgets what should follow from the rule.
    pub(super) fn drops_then(&self) -> bool {
        matches!(self, Self::Surround(_) | Self::Directional(_))
    }

    /// What captures do is never chosen by a player.
    pub(super) fn generate(&self, _chosen: bool, ctx: &mut Context<'_>) -> Vec<Move> {
        let before = (ctx.vars.from, ctx.vars.to, ctx.vars.between);
        let moves = match self {
            Self::Custodial(rule) => rule.generate(ctx),
            Self::Intervene(rule) => rule.generate(ctx),
            Self::Surround(rule) => rule.generate(ctx),
            Self::Enclose(rule) => rule.generate(ctx),
            Self::Directional(rule) => rule.generate(ctx),
            Self::Push(rule) => rule.generate(ctx),
            Self::Attract(rule) => rule.generate(ctx),
        };
        (ctx.vars.from, ctx.vars.to, ctx.vars.between) = before;
        moves
    }
}

/// The site that a capture happens around.
#[derive(Clone, Debug)]
struct Around {
    kind: SiteType,
    site: Int,
}

impl Around {
    /// Reads `(from ...)`. Without one, `usual` says which site is meant.
    fn build(call: &Call, b: &Builder<'_>, usual: Int) -> Result<Self> {
        let Some(from) = b.args(call).get::<Option<From>>("from")? else {
            return Ok(Self { kind: b.default_site, site: usual });
        };
        let site = match from.at {
            At::Site(site) => site,
            // Java does not look at the region here, and cannot load the other rules with one.
            At::Sites(_) if call.name() == "Enclose" => usual,
            At::Sites(_) => {
                return Err(b.invalid(call, "A capture happens around one site, not a region"));
            }
        };
        Ok(Self { kind: from.kind, site })
    }

    /// The site, unless it is not on the board.
    fn site(&self, ctx: &mut Context<'_>) -> Option<i32> {
        let site = self.site.eval(ctx);
        ctx.board().element(self.kind, site).map(|_| site)
    }
}

/// Whether a condition holds with `between` set to a site.
fn holds_between(test: &Bool, site: i32, ctx: &mut Context<'_>) -> bool {
    ctx.vars.between = site;
    ctx.budget.spend(1) && test.eval(ctx)
}

/// Whether a condition holds with `to` set to a site.
fn holds_to(test: &Bool, site: i32, ctx: &mut Context<'_>) -> bool {
    ctx.vars.to = site;
    ctx.budget.spend(1) && test.eval(ctx)
}

/// Notes on the last move which sites it was about.
fn mark(moves: &mut [Move], sites: &[i32]) {
    if let Some(last) = moves.last_mut() {
        last.between = sites.to_vec();
    }
}

/// The effect that takes away the piece on the site in a variable.
fn removal(var: Var, b: &Builder<'_>) -> Apply {
    Apply { test: None, effect: Some(Moves::removal(b.default_site, Int::Var(var))) }
}

/// The effect the author gave, or the removal of the piece on the site in a variable.
fn effect_or_removal(effect: Option<Apply>, var: Var, b: &Builder<'_>) -> Apply {
    effect.unwrap_or_else(|| removal(var, b))
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Capture> {
    Ok(match call.name() {
        "Custodial" => Capture::Custodial(sandwich::custodial(call, b)?),
        "Intervene" => Capture::Intervene(sandwich::intervene(call, b)?),
        "Surround" => Capture::Surround(sandwich::surround(call, b)?),
        "Enclose" => Capture::Enclose(enclose::build(call, b)?),
        "Directional" => Capture::Directional(line::directional(call, b)?),
        "Push" => Capture::Push(line::push(call, b)?),
        "Attract" => Capture::Attract(line::attract(call, b)?),
        _ => return Err(b.unsupported(call)),
    })
}
