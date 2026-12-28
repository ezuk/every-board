//! Which parts of a game this version leaves out.

use std::cell::RefCell;
use std::collections::BTreeMap;

use super::Game;
use super::compile::meta;
use crate::equipment::Equipment;
use crate::error::{Error, ErrorKind, Location};
use crate::language::{Arg, Call};
use crate::rules::{
    Bool, Build, Builder, Directions, End, Int, Moves, Numbers, Probes, Sites, Start,
};
use crate::text::Span;

impl Game {
    /// Says which features of a game this version does not support, each one once by name.
    ///
    /// [`Game::compile`] stops at the first of them. This finds them all, so that authors can see
    /// at once what stands in the way. `locate` finds a place in the author's files.
    pub fn gaps(
        call: &Call,
        equipment: &Equipment,
        locate: &dyn Fn(Span) -> Option<Location>,
    ) -> Vec<Error> {
        let proposals = RefCell::default();
        let probes = Probes::default();
        let b = Builder {
            locate,
            players: equipment.players,
            default_site: equipment.default_site(),
            prepared: true,
            listed: false,
            traces: true,
            equipment,
            proposals: &proposals,
            probes: &probes,
        };
        let mut gaps = BTreeMap::new();
        call.visit(&mut |part| {
            if let Err(error) = try_out(part, &b)
                && let ErrorKind::Unsupported { feature } = error.kind()
            {
                gaps.entry(feature.clone()).or_insert(error);
            }
        });
        gaps.into_values().collect()
    }
}

/// Builds one part of a game on its own.
fn try_out(part: &Call, b: &Builder<'_>) -> Result<(), Error> {
    // Other rules read this themselves.
    if part.name() == "Apply" {
        return Ok(());
    }
    let fits = |kind: &str| part.class.fits(kind);
    let arg = Arg::Call(part.clone());
    if fits("game.rules.play.moves.Moves") {
        Moves::from_call(part, b).map(drop)
    } else if fits("game.functions.booleans.BooleanFunction") {
        Bool::build(&arg, b).map(drop)
    } else if fits("game.functions.ints.IntFunction") {
        Int::build(&arg, b).map(drop)
    } else if fits("game.functions.region.RegionFunction") {
        Sites::build(&arg, b).map(drop)
    } else if fits("game.functions.intArray.IntArrayFunction") {
        Numbers::build(&arg, b).map(drop)
    } else if fits("game.functions.directions.DirectionsFunction") {
        Directions::build(&arg, b).map(drop)
    } else {
        match part.path() {
            "rules.start.Start" => Start::build(&arg, b).map(drop),
            "rules.end.End" => End::build(&arg, b).map(drop),
            "rules.Rules" => meta(b.args(part), b).map(drop),
            _ => Ok(()),
        }
    }
}
