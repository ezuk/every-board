//! Telling moves apart, also between two games that went differently.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

use ludii_core::game::{Flags, Match, MatchTrial};
use ludii_core::play::{Effect, Move};

/// A number for each legal move that is the same wherever the same choice is offered. Only equality
/// matters. Moves that are equal in every way share a number.
pub(crate) fn ids(game: &Match, trial: &MatchTrial) -> Vec<u64> {
    let legal = trial.legal();
    if game.game(trial).flags.has(Flags::HIDDEN) {
        return picks(legal);
    }
    let outlines: Vec<u64> = legal.iter().map(outline).collect();
    let mut order: Vec<usize> = (0..legal.len()).collect();
    order.sort_by_key(|&at| outlines[at]);
    let mut ids = outlines.clone();
    for alike in order.chunk_by(|&a, &b| outlines[a] == outlines[b]) {
        let mut kinds: Vec<usize> = vec![];
        for &at in alike {
            let kind = kinds.iter().position(|&other| legal[other] == legal[at]);
            let kind = kind.unwrap_or_else(|| {
                kinds.push(at);
                kinds.len() - 1
            });
            if kind > 0 {
                ids[at] = hash(&(outlines[at], kind));
            }
        }
    }
    ids
}

/// The numbers where pieces are hidden, which go only by the sites and pieces that the player
/// picks. The rest of a move says what would come of it, and a level whether there is a piece.
/// Moves with the same picks are counted.
fn picks(legal: &[Move]) -> Vec<u64> {
    let mut seen = HashMap::new();
    let number = |m| {
        let mut hasher = DefaultHasher::new();
        add_picks(m, &mut hasher);
        let count: &mut u32 = seen.entry(hasher.finish()).or_default();
        *count += 1;
        hash(&(hasher.finish(), *count))
    };
    legal.iter().map(number).collect()
}

fn add_picks(m: &Move, hasher: &mut DefaultHasher) {
    (m.mover, m.edge).hash(hasher);
    for action in &m.actions {
        match &action.effect {
            Effect::Moves(inner) => add_picks(inner, hasher),
            effect if action.decision => {
                std::mem::discriminant(effect).hash(hasher);
                effect.places().map(|(from, to)| (from.site, to.site)).hash(hasher);
                piece(effect).hash(hasher);
            }
            _ => {}
        }
    }
}

/// The piece that an action brings.
fn piece(effect: &Effect) -> Option<i32> {
    match *effect {
        Effect::Add { what, .. } | Effect::Promote { what, .. } => Some(what),
        _ => None,
    }
}

fn hash(value: &impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

/// What most moves differ in. Dice are left out, because each game throws its own.
fn outline(m: &Move) -> u64 {
    let mut hasher = DefaultHasher::new();
    add(m, &mut hasher);
    hasher.finish()
}

fn add(m: &Move, hasher: &mut DefaultHasher) {
    (m.mover, m.from, m.to, m.level_min, m.level_max, m.state, m.edge).hash(hasher);
    for action in &m.actions {
        match &action.effect {
            Effect::RollDie { .. } | Effect::SetDiceEqual(_) => continue,
            Effect::Moves(inner) => add(inner, hasher),
            effect => {
                std::mem::discriminant(effect).hash(hasher);
                if let Some((from, to)) = effect.places() {
                    (from.site, from.level, to.site, to.level).hash(hasher);
                }
                piece(effect).hash(hasher);
            }
        }
    }
}
