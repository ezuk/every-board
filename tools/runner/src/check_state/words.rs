//! Reads the lines that the Java tool writes.

use std::str::FromStr;

use ludii_core::state::{ContainerShape, Features, Flags, Ranges, Secret, SiteType};

/// A line split at its spaces.
pub(super) struct Words<'a>(pub(super) Vec<&'a str>);

impl<'a> Words<'a> {
    pub(super) fn of(line: &'a str) -> Self {
        Self(line.split(' ').collect())
    }

    pub(super) fn text(&self, at: usize) -> Result<&'a str, String> {
        self.0.get(at).copied().ok_or_else(|| format!("short line: {:?}", self.0))
    }

    pub(super) fn get<T: FromStr>(&self, at: usize) -> Result<T, String> {
        let text = self.text(at)?;
        text.parse().map_err(|_| format!("bad number `{text}` in {:?}", self.0))
    }

    pub(super) fn all<T: FromStr>(&self, from: usize) -> Result<Vec<T>, String> {
        let words = self.0.iter().skip(from).filter(|word| !word.is_empty());
        words.map(|w| w.parse().map_err(|_| format!("bad number `{w}`"))).collect()
    }

    pub(super) fn flag(&self, at: usize) -> Result<bool, String> {
        Ok(self.get::<i32>(at)? != 0)
    }

    pub(super) fn kind(&self, at: usize) -> Result<Option<SiteType>, String> {
        match self.text(at)? {
            "cell" => Ok(Some(SiteType::Cell)),
            "vertex" => Ok(Some(SiteType::Vertex)),
            "edge" => Ok(Some(SiteType::Edge)),
            "none" => Ok(None),
            other => Err(format!("unknown site type `{other}`")),
        }
    }

    pub(super) fn secret(&self, at: usize) -> Result<Secret, String> {
        let names = ["all", "what", "who", "state", "count", "rotation", "value"];
        let name = self.text(at)?;
        let found = names.iter().zip(Secret::ALL).find(|(known, _)| **known == name);
        found.map(|(_, secret)| secret).ok_or_else(|| format!("unknown secret `{name}`"))
    }
}

/// Adds what a `layout` line says to the features of a game.
pub(super) fn read_layout(features: &mut Features, line: &Words) -> Result<(), String> {
    match line.text(1)? {
        "players" => features.players = line.get(2)?,
        "container" => features.containers.push(ContainerShape {
            sites: line.get(2)?,
            first_site: line.get(3)?,
            hand: line.flag(4)?,
        }),
        "board" => {
            features.cells = line.get(2)?;
            features.vertices = line.get(3)?;
            features.edges = line.get(4)?;
            features.total_default_sites = line.get(5)?;
        }
        "owners" => features.owners = line.all(2)?,
        "flags" => {
            for name in line.0.iter().skip(2).filter(|n| !n.is_empty()) {
                *flag(&mut features.flags, name)? = true;
            }
        }
        "limits" => {
            features.max_count = line.get(2)?;
            features.max_local_states = line.get(3)?;
            features.max_rotations = line.get(4)?;
            features.max_value = line.get(5)?;
        }
        "adjacent" => {
            let cell: usize = line.get(2)?;
            features.adjacent.resize(features.cells, vec![]);
            *features.adjacent.get_mut(cell).ok_or("no such cell")? = line.all(3)?;
        }
        "centre" => features.centre = Some(line.get(2)?),
        "track" => features.tracks.push(line.all(2)?),
        "dice" => features.dice_hands = line.all(2)?,
        "phases" => features.phases = line.all(2)?,
        "ranges" => {
            features.ranges = Ranges {
                cell: (line.get(2)?, line.get(3)?),
                vertex: (line.get(4)?, line.get(5)?),
                edge: (line.get(6)?, line.get(7)?),
            }
        }
        other => return Err(format!("unknown layout line `{other}`")),
    }
    Ok(())
}

fn flag<'a>(flags: &'a mut Flags, name: &str) -> Result<&'a mut bool, String> {
    Ok(match name {
        "cell" => &mut flags.cell,
        "vertex" => &mut flags.vertex,
        "edge" => &mut flags.edge,
        "graph" => &mut flags.graph,
        "stacking" => &mut flags.stacking,
        "card" => &mut flags.card,
        "large_stack" => &mut flags.large_stack,
        "count" => &mut flags.count,
        "local_state" => &mut flags.local_state,
        "rotation" => &mut flags.rotation,
        "piece_value" => &mut flags.piece_value,
        "hidden" => &mut flags.hidden,
        "boardless" => &mut flags.boardless,
        "puzzle" => &mut flags.puzzle,
        "pending" => &mut flags.pending,
        "bet" => &mut flags.bet,
        "visited" => &mut flags.visited,
        "sequence_capture" => &mut flags.sequence_capture,
        "vote" => &mut flags.vote,
        "value_map" => &mut flags.value_map,
        "team" => &mut flags.team,
        "remembering" => &mut flags.remembering,
        "scores" => &mut flags.scores,
        "simulation" => &mut flags.simulation,
        other => return Err(format!("unknown flag `{other}`")),
    })
}
