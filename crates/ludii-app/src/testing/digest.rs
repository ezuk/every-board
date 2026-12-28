//! A short hash of everything the rules depend on.

use std::fmt::{self, Write};

use ludii_core::chance::Chance;
use ludii_core::equipment::ContainerKind;
use ludii_core::game::{Game, MatchTrial};
use ludii_core::play::notation;
use ludii_core::site::SiteType;
use ludii_core::state::Secret;

use crate::Session;

/// Two short hashes in one text of 16 hexadecimal digits. The first 8 stand for the move that was
/// chosen last, the others for the position, the legal moves, whose turn it is, the scores and the
/// result.
///
/// Two builds of the engine that agree on it at every turn play the same game. If they do not, the
/// first half says whether the same move was chosen. The hashes are made from whole numbers and
/// names, which are the same on every platform.
pub fn digest<C: Chance + Clone>(session: &Session<C>) -> String {
    let trial = session.trial();
    let game = session.loaded().game.game(trial);
    let chosen = short(|out| out.write_str(session.last_choice()));
    let position = short(|out| write_all(out, game, trial));
    format!("{chosen:08x}{position:08x}")
}

/// The 64-bit FNV-1a hash of what is written, folded in half.
fn short(write: impl FnOnce(&mut Hash) -> fmt::Result) -> u32 {
    let mut hash = Hash::new();
    // Writing into a hash cannot fail.
    let _ = write(&mut hash);
    (hash.0 >> 32) as u32 ^ hash.0 as u32
}

/// The 64-bit FNV-1a hash of a text.
pub(super) fn fnv(text: &str) -> u64 {
    let mut hash = Hash::new();
    // Writing into a hash cannot fail.
    let _ = hash.write_str(text);
    hash.0
}

struct Hash(u64);

impl Hash {
    fn new() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }
}

impl Write for Hash {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        for &byte in text.as_bytes() {
            self.0 = (self.0 ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
        }
        Ok(())
    }
}

fn write_all(out: &mut Hash, game: &Game, trial: &MatchTrial) -> fmt::Result {
    let play = trial.play();
    let state = &play.state;
    write!(out, "round {} over {}", trial.round(), trial.is_over())?;
    write!(out, "{:?}{:?}", trial.standing(), play.standing)?;
    write!(
        out,
        "{:?}{:?}{:?}{:?}{:?}",
        state.turn, state.players, state.dice, state.pending, state.memory
    )?;
    write!(out, "{} {} {}", state.temp(), state.pot, state.trump)?;
    write!(out, "{:?}{:?}{:?}", play.tally, play.costs, play.phases)?;
    write!(out, "setup {} moves {}", play.setup_moves, play.moves.len())?;
    if let Some(last) = play.moves.last() {
        out.write_str(&notation::write_move(last))?;
    }
    play.positions.iter().chain(&play.turn_positions).try_for_each(|key| write!(out, " {key}"))?;
    write_sites(out, game, trial)?;
    write_lists(out, game, trial)?;
    trial.legal().iter().try_for_each(|m| write!(out, "\n{}", notation::write_move(m)))
}

/// Where the pieces of each player are listed, and what is counted along tracks. Rules read these
/// instead of the sites, and their order decides the order of the moves.
fn write_lists(out: &mut Hash, game: &Game, trial: &MatchTrial) -> fmt::Result {
    let state = &trial.play().state;
    for player in 0..=game.layout.features().players + 1 {
        for &component in state.owned.components(player) {
            write!(out, "\n{player} has {component}")?;
            let component = i32::try_from(component).unwrap_or(i32::MAX);
            for at in state.owned.locations(player, component) {
                write!(out, " {:?} {} {}", at.kind, at.site, at.level)?;
            }
        }
    }
    let components = 0..i32::try_from(game.equipment.components.len()).unwrap_or(i32::MAX);
    for track in 0..state.tracks.len() {
        for component in components.clone() {
            for position in state.tracks.positions_with(track, component) {
                let count = state.tracks.count(track, component, position);
                write!(out, " {track}:{component}:{position}:{count}")?;
            }
        }
    }
    Ok(())
}

/// What is on every site, and what is hidden there from whom.
fn write_sites(out: &mut Hash, game: &Game, trial: &MatchTrial) -> fmt::Result {
    const SECRETS: [Secret; 7] = [
        Secret::All,
        Secret::What,
        Secret::Who,
        Secret::State,
        Secret::Count,
        Secret::Rotation,
        Secret::Value,
    ];
    let state = &trial.play().state;
    let topology = &game.equipment.board.topology;
    let players = game.layout.features().players;
    let hidden = game.layout.features().flags.hidden;
    for (index, container) in game.equipment.containers.iter().enumerate() {
        let Some(sites) = state.container(index) else { continue };
        let board = container.kind == ContainerKind::Board;
        let kinds: &[SiteType] = if board {
            &[SiteType::Cell, SiteType::Vertex, SiteType::Edge]
        } else {
            &[SiteType::Cell]
        };
        for &kind in kinds {
            let count = if board { topology.elements(kind).len() } else { container.sites };
            for number in 0..count {
                let first = if board { 0 } else { container.first_site };
                let site = i32::try_from(first + number).unwrap_or(i32::MAX);
                let height = state.stack_size(kind, site);
                write!(out, "\n{index} {kind:?} {site} {height} {}", state.count(kind, site))?;
                write!(out, " {} {}", state.is_empty(kind, site), sites.is_playable(site))?;
                sites.values(kind, site).try_for_each(|value| write!(out, " ={value}"))?;
                for level in 0..height.max(1) {
                    let what = state.what_at(kind, site, level);
                    let who = state.who_at(kind, site, level);
                    let local = state.state_at(kind, site, level);
                    let rotation = state.rotation_at(kind, site, level);
                    let value = state.value_at(kind, site, level);
                    write!(out, " {what},{who},{local},{rotation},{value}")?;
                    if !hidden {
                        continue;
                    }
                    for player in 1..=players {
                        for secret in SECRETS {
                            let is = sites.is_hidden(kind, site, level, player, secret);
                            out.write_char(if is { '1' } else { '0' })?;
                        }
                    }
                }
            }
        }
    }
    Ok(())
}
