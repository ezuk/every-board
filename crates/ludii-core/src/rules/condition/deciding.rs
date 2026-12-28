//! The pieces that make a condition true: those of a line, a chain, a ring or a pattern.

use super::threat::Threat;
use super::{Bool, Context, Shape};
use crate::play::{Effect, Place};
use crate::site::{OFF, SiteType};
use crate::state::Change;

impl Bool {
    /// The pieces of the shapes that this condition asks for, if it holds.
    pub(in crate::rules) fn deciding(&self, ctx: &mut Context<'_>) -> Vec<Place> {
        if !self.eval(ctx) {
            return vec![];
        }
        match self.inner() {
            Self::All(parts) | Self::Any(parts) => {
                parts.iter().flat_map(|part| part.deciding(ctx)).collect()
            }
            shape if shape.is_shape() => shape.needed(ctx),
            _ => vec![],
        }
    }

    /// Whether it asks for pieces that stand together in some way.
    fn is_shape(&self) -> bool {
        match self {
            Self::InLine(_) => true,
            Self::Threat(threat) => matches!(**threat, Threat::Pattern(_)),
            Self::Shape(shape) => {
                matches!(**shape, Shape::Connected(_) | Shape::Loop(_) | Shape::PyramidCorners(_))
            }
            _ => false,
        }
    }

    /// The pieces that are left when every other one is taken off the board without making this
    /// condition false.
    fn needed(&self, ctx: &mut Context<'_>) -> Vec<Place> {
        let whole = ctx.play.clone();
        let mut sites = occupied(ctx);
        sites.retain(|&(kind, site)| {
            // Without a piece there, empty sites could make a line.
            if matches!(self, Self::InLine(line) if line.needs(site, ctx)) {
                return true;
            }
            let before = ctx.play.clone();
            clear(kind, site, ctx);
            let is_needed = !self.eval(ctx);
            if is_needed {
                *ctx.play = before;
            }
            is_needed
        });
        let level = |&(kind, site): &(SiteType, i32)| self.needed_level(kind, site, ctx);
        let levels: Vec<i32> = sites.iter().map(level).collect();
        *ctx.play = whole;
        if ctx.budget.is_spent() {
            return vec![];
        }
        let places = sites.into_iter().zip(levels);
        places.map(|((kind, site), level)| Place { kind, site, level }).collect()
    }

    /// The highest level of a stack that holds a needed piece, or `OFF` if it is no stack of a cell
    /// or all of it is needed.
    fn needed_level(&self, kind: SiteType, site: i32, ctx: &mut Context<'_>) -> i32 {
        let height = ctx.play.state.stack_size(kind, site);
        let is_needed = |&level: &usize| {
            let before = ctx.play.clone();
            blank(site, level, ctx);
            let is_needed = !self.eval(ctx);
            *ctx.play = before;
            is_needed
        };
        let levels = if kind == SiteType::Cell && height > 1 { 0..height } else { 0..0 };
        levels.rev().find(is_needed).map_or(OFF, |level| level as i32)
    }
}

/// The sites of the board that hold a piece.
fn occupied(ctx: &Context<'_>) -> Vec<(SiteType, i32)> {
    let state = &ctx.play.state;
    let sites = SiteType::ALL.into_iter().flat_map(|kind| {
        let sites = 0..ctx.board().elements(kind).len() as i32;
        sites.filter(move |&site| state.what(kind, site) > 0).map(move |site| (kind, site))
    });
    sites.collect()
}

/// Takes everything off a site.
fn clear(kind: SiteType, site: i32, ctx: &mut Context<'_>) {
    for _ in 0..ctx.play.state.stack_size(kind, site) {
        ctx.play.change(&Effect::Remove(Place { kind, site, level: OFF }), &ctx.game.dice);
    }
}

/// Makes nobody's nothing of one piece in the stack of a cell. Those above it stay where they are.
fn blank(cell: i32, level: usize, ctx: &mut Context<'_>) {
    let state = &mut ctx.play.state;
    let index = state.container_index(SiteType::Cell, cell);
    if let Some(container) = state.container_mut(index) {
        container.set_level(cell, level, Change { what: 0, who: 0, ..Change::KEEP });
    }
}
