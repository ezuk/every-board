//! Numbers that belong to the pieces on a site.

use super::Int;
use crate::game::Flags;
use crate::language::Call;
use crate::rules::{Bool, Builder, Context, Result, Sites, StackEnd};
use crate::site::{OFF, SiteType};

/// A number that belongs to a site.
#[derive(Clone, Debug)]
pub struct OfPiece {
    property: Property,
    kind: SiteType,
    site: Int,
    level: Option<Int>,
}

/// What to read from a site.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Property {
    What,
    Who,
    State,
    Rotation,
    Value,
    /// The highest level of a stack.
    TopLevel,
    /// The number that a die shows.
    Face,
}

/// How many pieces there are on some sites.
#[derive(Clone, Debug)]
pub struct Height {
    kind: SiteType,
    sites: Option<Sites>,
    /// Counts pieces of a pile as well, and reads off-board sites only for cells.
    piles: bool,
}

/// How many levels of some stacks pass a test, up to the first one that says to stop.
#[derive(Clone, Debug)]
pub struct Levels {
    kind: SiteType,
    sites: Sites,
    from: StackEnd,
    test: Option<Bool>,
    stop: Option<Bool>,
}

impl Levels {
    pub(super) fn eval(&self, ctx: &mut Context<'_>) -> i32 {
        let sites = self.sites.eval(ctx);
        let before = (ctx.vars.to, ctx.vars.level);
        let mut count = 0;
        for site in sites.iter() {
            ctx.vars.to = site;
            let holder = ctx.play.state.layout().container_of(site);
            let held = ctx.play.state.container(holder);
            let height = held.map_or(0, |held| held.stack_size(self.kind, site)) as i32;
            for step in 0..height {
                ctx.vars.level = match self.from {
                    StackEnd::FromBottom => step,
                    StackEnd::FromTop => height - 1 - step,
                };
                if self.stop.as_ref().is_some_and(|stop| stop.eval(ctx)) {
                    break;
                }
                count += i32::from(self.test.as_ref().is_none_or(|test| test.eval(ctx)));
            }
        }
        (ctx.vars.to, ctx.vars.level) = before;
        count
    }
}

impl OfPiece {
    pub(super) fn eval(&self, ctx: &mut Context<'_>) -> i32 {
        let site = self.site.eval(ctx);
        let level = self.level.as_ref().map(|level| level.eval(ctx));
        let (state, kind) = (&ctx.play.state, self.kind);
        let holder = state.layout().container_of(site);
        let Some(container) = state.container(holder).filter(|_| site >= 0) else {
            return if self.property == Property::Face { OFF } else { 0 };
        };
        let stacking = state.layout().is_stacking();
        // Java only heeds the level of an owner or a value if a rule needs stacks, not for the sake
        // of cards or a board that allows them.
        let heeded = match self.property {
            Property::Who | Property::Value => ctx.game.flags.has(Flags::STACKING),
            _ => stacking,
        };
        // A level of -1 is the top.
        let level = level.filter(|_| heeded).filter(|&level| level != OFF);
        let at = |read: fn(&crate::state::Container, SiteType, i32, usize) -> i32, level: i32| {
            usize::try_from(level).map_or(0, |level| read(container, kind, site, level))
        };
        match self.property {
            // Without a level, a stack gives its bottom piece.
            Property::What if stacking && self.level.is_none() => container.what_at(kind, site, 0),
            Property::What => match level {
                Some(level) => at(|c, kind, site, level| c.what_at(kind, site, level), level),
                None => container.what(kind, site),
            },
            Property::Who => match level {
                Some(level) => at(|c, kind, site, level| c.who_at(kind, site, level), level),
                None if self.level.is_some() => container.who(kind, site),
                None => state.who(kind, site),
            },
            Property::State => match level.filter(|_| holder == 0) {
                Some(level) => at(|c, kind, site, level| c.state_at(kind, site, level), level),
                None => container.state(kind, site),
            },
            Property::Rotation => match level.filter(|_| holder == 0) {
                Some(level) => at(|c, kind, site, level| c.rotation_at(kind, site, level), level),
                None => container.rotation(kind, site),
            },
            Property::Value => match level {
                Some(level) => at(|c, kind, site, level| c.value_at(kind, site, level), level),
                None => container.value(kind, site),
            },
            Property::TopLevel if !stacking => 0,
            Property::TopLevel => (container.stack_size(kind, site) as i32 - 1).max(0),
            Property::Face => ctx.play.face(site, &ctx.game.dice).unwrap_or(OFF),
        }
    }
}

impl Height {
    /// Counts the pieces on one site.
    pub(super) fn count(kind: SiteType, site: Int) -> Self {
        Self { kind, sites: Some(Sites::one(site)), piles: true }
    }

    pub(super) fn eval(&self, ctx: &mut Context<'_>) -> i32 {
        let sites: Vec<i32> = match &self.sites {
            Some(sites) => sites.eval(ctx).iter().collect(),
            None => vec![ctx.play.last_to()],
        };
        let state = &ctx.play.state;
        let size = |site: i32| {
            let holder = if self.piles && self.kind != SiteType::Cell {
                0
            } else {
                state.layout().container_of(site)
            };
            state.container(holder).map_or(0, |container| {
                if state.layout().is_stacking() || !self.piles {
                    container.stack_size(self.kind, site) as i32
                } else {
                    container.count(self.kind, site)
                }
            })
        };
        sites.into_iter().filter(|&site| site >= 0).map(size).sum()
    }
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Option<Int>> {
    let args = b.args(call);
    let property = match (call.path(), call.word()) {
        ("functions.ints.state.What", _) => Property::What,
        ("functions.ints.state.Who", _) => Property::Who,
        ("functions.ints.state.State", _) => Property::State,
        ("functions.ints.state.Rotation", _) => Property::Rotation,
        ("functions.ints.value.Value", "Piece") => Property::Value,
        ("functions.ints.stacking.TopLevel", _) => Property::TopLevel,
        ("functions.ints.dice.Face", _) => {
            let (property, kind) = (Property::Face, SiteType::Cell);
            let piece = OfPiece { property, kind, site: args.get("locn")?, level: None };
            return Ok(Some(Int::OfPiece(piece.into())));
        }
        ("functions.ints.count.Count", "Stack") => {
            let levels = Levels {
                kind: args.kind_to_read("type")?,
                sites: match args.get("at")? {
                    Some(site) => Sites::one(site),
                    None => args.get("to")?,
                },
                from: args.or("stackDirection", StackEnd::FromBottom)?,
                test: args.get("if")?,
                stop: args.get("stop")?,
            };
            return Ok(Some(Int::Levels(levels.into())));
        }
        ("functions.ints.size.Size", "Stack") | ("functions.ints.count.Count", "" | "Pieces") => {
            return height(call, b);
        }
        _ => return Ok(None),
    };
    let level = if call.has_parameter("level") { args.get("level")? } else { None };
    let piece =
        OfPiece { property, kind: args.kind_to_read("type")?, site: args.get("at")?, level };
    Ok(Some(Int::OfPiece(piece.into())))
}

fn height(call: &Call, b: &Builder<'_>) -> Result<Option<Int>> {
    let args = b.args(call);
    // `(count Pieces ...)` counts pieces of an owner, not of a site.
    if call.has_parameter("of") {
        return Ok(None);
    }
    let kind = args.kind_to_read("type")?;
    let sites = match args.get("at")? {
        Some(site) => Some(Sites::one(site)),
        None => args.get("in")?,
    };
    if call.name() == "Count" {
        args.pass_over(&["name", "who", "what", "whats"]);
    }
    let height = Height { kind, sites, piles: call.name() == "Count" };
    Ok(Some(Int::Height(height.into())))
}
