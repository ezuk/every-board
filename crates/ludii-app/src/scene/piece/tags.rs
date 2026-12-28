//! Small letters for pieces that would otherwise look like another kind of piece.

use std::collections::{BTreeMap, BTreeSet};

use ludii_core::equipment::{Component, ComponentKind};
use ludii_core::game::Game;

use super::kind_name;
use super::specimen::specimens;
use crate::scene::look::Look;

/// The letters for each component that needs them.
pub(crate) type Tags = BTreeMap<usize, String>;

/// Works out which kinds of piece cannot be told apart by their pictures, and what to write on each.
///
/// Kinds with different names get the first letters that differ. Kinds that only belong to
/// different players get the number of the player. Dice with different faces get their highest one.
pub(crate) fn tags(game: &Game, look: &Look) -> Tags {
    let components = &game.equipment.components;
    let mut same: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for specimen in specimens(game, look, &Tags::new()) {
        if !specimen.shapes.is_empty() {
            same.entry(specimen.looks).or_default().push(specimen.component);
        }
    }
    let mut tags = Tags::new();
    for group in same.into_values() {
        let named = |&number: &usize| Some((number, components.get(number)?));
        let group: Vec<(usize, &Component)> = group.iter().filter_map(named).collect();
        let names: BTreeSet<&str> = group.iter().map(|(_, c)| kind_name(c)).collect();
        let owners: BTreeSet<i32> = group.iter().map(|(_, c)| c.owner).collect();
        let faces: BTreeSet<&[i32]> = group.iter().filter_map(|(_, c)| die_faces(c)).collect();
        for (number, component) in group {
            let highest = die_faces(component).and_then(|faces| faces.iter().max());
            let mut tag = match highest {
                _ if names.len() > 1 => telling(kind_name(component), &names),
                Some(highest) if faces.len() > 1 => highest.to_string(),
                _ => String::new(),
            };
            if owners.len() > 1 {
                tag.push_str(&component.owner.to_string());
            }
            if !tag.is_empty() {
                tags.insert(number, tag);
            }
        }
    }
    tags
}

fn die_faces(component: &Component) -> Option<&[i32]> {
    match &component.kind {
        ComponentKind::Die { faces, .. } => Some(faces),
        _ => None,
    }
}

/// The first letter of a name, with as many of the next ones that differ as it takes.
fn telling(name: &str, others: &BTreeSet<&str>) -> String {
    let letters: Vec<char> = name.chars().collect();
    let Some(&first) = letters.first() else { return String::new() };
    let first: String = first.to_uppercase().collect();
    let starts =
        |other: &&&str| **other != name && other.chars().next() == letters.first().copied();
    if !others.iter().any(|other| starts(&other)) {
        return first;
    }
    // The first place where the name differs from every other that starts the same way.
    let apart = |other: &&str| {
        let shared = name.chars().zip(other.chars()).take_while(|(a, b)| a == b).count();
        shared.min(letters.len().saturating_sub(1))
    };
    let at = others.iter().filter(starts).map(apart).max().unwrap_or(1).max(1);
    let next = letters.get(at).or_else(|| letters.last());
    next.map_or(first.clone(), |next| format!("{first}{next}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_tell_names_apart() {
        let names = BTreeSet::from(["GoldGeneral", "SilverGeneral"]);
        assert_eq!(telling("GoldGeneral", &names), "G");
        let names = BTreeSet::from(["DragonHorse", "DragonKing"]);
        assert_eq!(telling("DragonHorse", &names), "DH");
        assert_eq!(telling("DragonKing", &names), "DK");
    }
}
