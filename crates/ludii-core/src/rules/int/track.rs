//! Numbers that depend on a track.

use std::sync::Arc;

use super::Int;
use crate::board::Track;
use crate::game::Flags;
use crate::language::Call;
use crate::rules::sites::track::track_of;
use crate::rules::{Bool, Builder, Context, Result};
use crate::site::OFF;

/// A site on a track.
#[derive(Clone, Debug)]
pub enum OnTrack {
    /// The site a number of steps further along.
    Ahead { from: Int, player: Int, name: Option<Arc<str>>, steps: Int },
    /// The first site from `from` on that passes a test.
    First { player: Option<Int>, name: Option<Arc<str>>, from: Option<Int>, test: Option<Bool> },
    /// The last site.
    End { player: Option<Int>, name: Option<Arc<str>> },
    /// How many steps along the track it is from one site to another.
    Between { player: Int, name: Option<Arc<str>>, from: Int, to: Int },
}

impl OnTrack {
    pub(super) fn eval(&self, ctx: &mut Context<'_>) -> i32 {
        match self {
            Self::Ahead { from, player, name, steps } => {
                ahead(from, player, name.as_deref(), steps, ctx)
            }
            Self::First { player, name, from, test } => {
                let Some(track) = track_of(player.as_ref(), name.as_deref(), ctx) else {
                    return OFF;
                };
                let from = from.as_ref().map_or(OFF, |from| from.eval(ctx));
                let start = if from == OFF { Some(0) } else { track.index_of(from) };
                let Some(start) = start else { return OFF };
                let before = ctx.vars.to;
                let length = track.stops.len();
                let mut round = (start..start + length).map(|i| track.stops[i % length].site);
                let found = round.find(|&site| {
                    ctx.vars.to = site;
                    ctx.budget.spend(1) && test.as_ref().is_none_or(|test| test.eval(ctx))
                });
                ctx.vars.to = before;
                found.unwrap_or(OFF)
            }
            Self::End { player, name } => {
                let track = track_of(player.as_ref(), name.as_deref(), ctx);
                track.and_then(|track| track.stops.last()).map_or(OFF, |stop| stop.site)
            }
            Self::Between { player, name, from, to } => {
                between(player, name.as_deref(), from, to, ctx)
            }
        }
    }
}

/// The track that `(trackSite Move ...)` follows for a player.
fn moving_track<'a>(tracks: &'a [Track], name: Option<&str>, player: i32) -> Option<&'a Track> {
    let owned = |owner| tracks.iter().find(|track| track.owner == owner);
    let named = name.and_then(|name| {
        let fits = |track: &&Track| track.name.contains(name);
        let mut own = tracks.iter().filter(fits).filter(|track| track.owner == player);
        own.next().or_else(|| tracks.iter().find(fits))
    });
    named.or_else(|| owned(player)).or_else(|| owned(0))
}

/// Whether a track crosses itself somewhere and has an end, so that a site alone does not say how
/// far along a piece is.
fn has_visits(track: &Track, ctx: &Context<'_>) -> bool {
    !track.looped && ctx.game.flags.has(Flags::INTERNAL_LOOP)
}

/// How far along a track a player's piece on `site` is, or the length of the track if the site is
/// not on it.
fn place_of(track: &Track, site: i32, player: i32, ctx: &Context<'_>) -> usize {
    let off_track = track.stops.len();
    if has_visits(track, ctx) {
        let (state, kind) = (&ctx.play.state, ctx.game.default_site);
        let mut levels = 0..state.stack_size(kind, site);
        let own = levels.find(|&level| state.who_at(kind, site, level) == player);
        let what =
            own.map_or_else(|| state.what(kind, site), |level| state.what_at(kind, site, level));
        if what != 0 {
            // On a track that crosses itself, the counts say which visit a piece is on.
            let tracks = &ctx.game.equipment.board.tracks;
            let number = tracks.iter().position(|other| std::ptr::eq(other, track)).unwrap_or(0);
            let mut places = state.tracks.positions_of(number, site).iter().copied();
            let counted = places.find(|&place| state.tracks.count(number, what, place) > 0);
            return counted.unwrap_or(off_track);
        }
    }
    track.index_of(site).unwrap_or(off_track)
}

fn ahead(from: &Int, player: &Int, name: Option<&str>, steps: &Int, ctx: &mut Context<'_>) -> i32 {
    let player = player.eval(ctx);
    let game = ctx.game;
    let tracks = &game.equipment.board.tracks;
    let Some(track) = moving_track(tracks, name, player) else { return OFF };
    let from = from.eval(ctx);
    if from < 0 && has_visits(track, ctx) {
        return OFF;
    }
    let at = place_of(track, from, player, ctx);
    let steps = usize::try_from(steps.eval(ctx)).unwrap_or(0);
    site_at(track, at.saturating_add(steps))
}

fn between(player: &Int, name: Option<&str>, from: &Int, to: &Int, ctx: &mut Context<'_>) -> i32 {
    let player = player.eval(ctx);
    let tracks = &ctx.game.equipment.board.tracks;
    // Unlike `(trackSite Move ...)`, a name only picks a track of the player.
    let named = name.and_then(|name| {
        tracks.iter().find(|track| track.owner == player && track.name.contains(name))
    });
    let owned = |owner| tracks.iter().find(|track| track.owner == owner);
    let Some(track) = named.or_else(|| owned(player)).or_else(|| owned(0)) else { return OFF };
    let from = from.eval(ctx);
    let to = to.eval(ctx);
    if !ctx.budget.spend(track.stops.len() as u32) || from < 0 && has_visits(track, ctx) {
        return OFF;
    }
    let at = place_of(track, from, player, ctx).min(track.stops.len());
    let (before, ahead) = track.stops.split_at(at);
    // Where no piece can be twice on a site, the count goes on round the track.
    let round = if has_visits(track, ctx) { &[] } else { before };
    let found = ahead.iter().chain(round).position(|stop| stop.site == to);
    found.map_or(OFF, |steps| steps as i32)
}

/// The site at a place on a track, going round again if the end leads anywhere.
fn site_at(track: &Track, place: usize) -> i32 {
    if let Some(stop) = track.stops.get(place) {
        return stop.site;
    }
    let Some(last) = track.stops.last().filter(|last| last.next != OFF) else { return OFF };
    match place - track.stops.len() {
        0 => last.next,
        past => track.stops[(past - 1) % track.stops.len()].next,
    }
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Option<OnTrack>> {
    let count = (call.path(), call.word()) == ("functions.ints.count.Count", "StepsOnTrack");
    if !count && call.path() != "functions.ints.trackSite.TrackSite" {
        return Ok(None);
    }
    let args = b.args(call);
    let player = args.any::<Int>(&["player", "role"])?;
    let name = args.get("name")?;
    if count {
        let player = player.unwrap_or_else(Int::mover);
        let (from, to) = (args.get("site1")?, args.get("site2")?);
        return Ok(Some(OnTrack::Between { player, name, from, to }));
    }
    Ok(Some(match call.word() {
        "Move" => OnTrack::Ahead {
            from: args.or("from", Int::from())?,
            player: player.unwrap_or_else(Int::mover),
            name,
            steps: args.get("steps")?,
        },
        "FirstSite" => {
            OnTrack::First { player, name, from: args.get("from")?, test: args.get("if")? }
        }
        "EndSite" => OnTrack::End { player, name },
        _ => return Err(b.unsupported(call)),
    }))
}
