//! Sites of tracks.

use std::sync::Arc;

use crate::board::Track;
use crate::language::Call;
use crate::region::Region;
use crate::rules::{Builder, Context, Int, Result};
use crate::site::OFF;

/// Sites of a track.
#[derive(Clone, Debug)]
pub enum OnTrack {
    /// The sites in the order from `from` until `to`, as a set.
    Sites { player: Option<Int>, name: Option<Arc<str>>, from: Option<Int>, to: Option<Int> },
}

/// The track that `(trackSite FirstSite ...)` and `(trackSite EndSite ...)` mean. If none fits, it
/// is the first track of the board.
pub(in crate::rules) fn track_of<'a>(
    player: Option<&Int>,
    name: Option<&str>,
    ctx: &mut Context<'a>,
) -> Option<&'a Track> {
    let player = player.map_or(0, |player| player.eval(ctx));
    let tracks = &ctx.game.equipment.board.tracks;
    let found = tracks.iter().find(|track| match name {
        Some(name) => track.name.contains(name) && (player == 0 || track.owner == player),
        None => track.owner == player || track.owner == 0,
    });
    found.or_else(|| tracks.first())
}

impl OnTrack {
    pub(super) fn eval(&self, ctx: &mut Context<'_>) -> Region {
        let Self::Sites { player, name, from, to } = self;
        let tracks = &ctx.game.equipment.board.tracks;
        let track = if ctx.vars.track == OFF {
            let player = player.as_ref().map_or(0, |player| player.eval(ctx));
            let name = name.as_deref().unwrap_or("");
            tracks.iter().find(|track| {
                let theirs = track.owner == player || track.owner == 0;
                track.name == name || track.name.contains(name) && theirs
            })
        } else {
            usize::try_from(ctx.vars.track).ok().and_then(|number| tracks.get(number))
        };
        let Some(track) = track else { return Region::new() };
        let sites = track.stops.iter().map(|stop| stop.site);
        if !ctx.budget.spend(track.stops.len() as u32) {
            return Region::new();
        }
        if from.is_none() && to.is_none() {
            return sites.filter(|&site| site >= 0).collect();
        }
        let from = from.as_ref().map_or(OFF, |from| from.eval(ctx));
        let to = to.as_ref().map_or(OFF, |to| to.eval(ctx));
        let start = if from == OFF { Some(0) } else { track.index_of(from) };
        let Some(start) = start else { return Region::new() };
        // From there to the end, and then round from the beginning, until `to` turns up.
        let mut round = sites.clone().skip(start).chain(sites.take(start));
        let mut passed = vec![];
        for site in &mut round {
            passed.push(site);
            if site == to {
                break;
            }
        }
        passed.into_iter().filter(|&site| site >= 0).collect()
    }
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Option<OnTrack>> {
    if (call.path(), call.word()) != ("functions.region.sites.Sites", "Track") {
        return Ok(None);
    }
    let args = b.args(call);
    Ok(Some(OnTrack::Sites {
        player: args.any(&["pid", "role"])?,
        name: args.get("name")?,
        from: args.get("from")?,
        to: args.get("to")?,
    }))
}
