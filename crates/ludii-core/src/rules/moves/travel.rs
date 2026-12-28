//! Moves that take a piece from one site to another.

use super::from_to::{self, FromTo};
use super::hop::{self, Hop};
use super::leap::{self, Leap};
use super::slide::{self, Slide};
use super::sow::{self, Sow};
use super::step::{self, Step};
use crate::language::Call;
use crate::play::Move;
use crate::rules::{Builder, Context, Result};
use crate::site::SiteType;

/// A rule that takes a piece from one site to another.
#[derive(Clone, Debug)]
pub(super) enum Travel {
    Step(Box<Step>),
    /// Slides, and shots, which go the same way.
    Slide(Box<Slide>),
    Hop(Box<Hop>),
    Leap(Box<Leap>),
    FromTo(Box<FromTo>),
    Sow(Box<Sow>),
}

impl Travel {
    /// [`Moves::lines`](super::Moves) of the rule. Slides along tracks and shots are not held to
    /// lines from `(from)`.
    pub(super) fn lines(&self) -> Option<SiteType> {
        match self {
            Self::Step(step) => step.lines(),
            Self::Slide(slide) => slide.lines(),
            Self::Hop(hop) => hop.lines(),
            _ => None,
        }
    }

    pub(super) fn ends_at_to(&self) -> bool {
        matches!(self, Self::FromTo(from_to) if from_to.ends_at_to())
    }

    /// The moves of the rule. With `only`, moves to other sites may be left out, which saves
    /// building them when the question is whether a site can be reached.
    pub(super) fn generate(
        &self,
        chosen: bool,
        only: Option<i32>,
        ctx: &mut Context<'_>,
    ) -> Vec<Move> {
        match self {
            Self::Step(step) => step.generate(chosen, only, ctx),
            Self::Slide(slide) => slide.generate(chosen, only, ctx),
            Self::Hop(hop) => hop.generate(chosen, only, ctx),
            Self::Leap(leap) => leap.generate(chosen, only, ctx),
            Self::FromTo(from_to) => from_to.generate(chosen, only, ctx),
            Self::Sow(sow) => sow.generate(chosen, ctx),
        }
    }
}

/// Whether moves to a site are of no interest.
pub(super) fn unwanted(only: Option<i32>, site: i32) -> bool {
    only.is_some_and(|only| only != site)
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Option<Travel>> {
    let word = if call.name() == "Move" { call.word() } else { call.name() };
    Ok(Some(match word {
        "Step" => Travel::Step(Box::new(step::build(call, b)?)),
        "Slide" | "Shoot" => Travel::Slide(Box::new(slide::build(call, b)?)),
        "Hop" => Travel::Hop(Box::new(hop::build(call, b)?)),
        "Leap" => Travel::Leap(Box::new(leap::build(call, b)?)),
        "FromTo" => Travel::FromTo(Box::new(from_to::build(call, b)?)),
        "Sow" => Travel::Sow(Box::new(sow::build(call, b)?)),
        "" if call.has_parameter("from") => Travel::FromTo(Box::new(from_to::build(call, b)?)),
        _ => return Ok(None),
    }))
}
