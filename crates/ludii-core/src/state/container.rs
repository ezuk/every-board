//! One container's storage, whichever way it is kept, answering as Java's container states do.

use std::sync::Arc;

use super::bits::Bits;
use super::chunks::Chunks;
use super::flat::{Flat, Slot, cut};
use super::kept::Rewind;
use super::layout::{Spec, Storage};
use super::lists::Lists;
use super::puzzle::Puzzle;
use super::site::{Change, Field, LAYERS, Piece, Secret, SiteType};
use super::stacked::{Stack, Stacked};
use crate::region::Region;

#[derive(Clone, Debug, PartialEq)]
#[expect(clippy::large_enum_variant, reason = "a game has few containers")]
pub(crate) enum Store {
    Flat(Flat),
    Stacks(Stacked<Chunks>),
    Large(Stacked<Lists>),
    Puzzle(Puzzle),
}

/// What is on the sites of one container.
///
/// A `kind` of `None` stands for Java's missing site type, which a few operations treat on their
/// own. Questions about sites that do not exist are answered with 0 or `false`, and writes to them
/// are ignored. Values too large for Java's storage are cut to the largest it holds.
#[derive(Clone, Debug, PartialEq)]
pub struct Container {
    pub(crate) spec: Arc<Spec>,
    pub(crate) store: Store,
}

/// Runs the same code on either kind of stack.
macro_rules! on_stacks {
    ($store:expr, $stacks:ident => $body:expr, $other:pat => $else:expr) => {
        match $store {
            Store::Stacks($stacks) => $body,
            Store::Large($stacks) => $body,
            $other => $else,
        }
    };
}

impl Container {
    pub(crate) fn new(spec: Arc<Spec>) -> Self {
        let store = match spec.storage {
            Storage::Flat => Store::Flat(Flat::new(&spec)),
            Storage::Stacks { .. } => Store::Stacks(Stacked::new(&spec)),
            Storage::LargeStacks => Store::Large(Stacked::new(&spec)),
            Storage::Puzzle { .. } => Store::Puzzle(Puzzle::new(&spec)),
        };
        Self { spec, store }
    }

    /// Calls something on every list that can go back.
    pub(crate) fn each_list(&mut self, act: &mut dyn FnMut(&mut dyn Rewind)) {
        match &mut self.store {
            Store::Flat(flat) => {
                for layer in flat.layers.iter_mut().flatten() {
                    act(&mut layer.slots);
                    act(&mut layer.empty.words);
                    if self.spec.hidden {
                        act(&mut layer.hidden.words);
                    }
                }
                flat.playable.iter_mut().for_each(|set| act(&mut set.words));
            }
            Store::Stacks(stacks) => {
                for layer in stacks.layers.iter_mut().flatten() {
                    act(&mut layer.stacks);
                    act(&mut layer.empty.words);
                }
                stacks.playable.iter_mut().for_each(|set| act(&mut set.words));
            }
            Store::Large(stacks) => {
                for layer in stacks.layers.iter_mut().flatten() {
                    act(&mut layer.stacks);
                    act(&mut layer.empty.words);
                }
                stacks.playable.iter_mut().for_each(|set| act(&mut set.words));
            }
            Store::Puzzle(puzzle) => {
                puzzle.each_list(act);
                act(&mut puzzle.empty.words);
            }
        }
    }

    /// The kinds of sites that are stored here.
    pub fn kinds(&self) -> impl Iterator<Item = SiteType> + '_ {
        LAYERS.into_iter().filter(|kind| self.spec.layers[kind.layer()])
    }

    fn field(&self, field: Field, kind: Option<SiteType>, site: i32, level: Option<usize>) -> i32 {
        let layer = self.spec.asked(kind);
        match &self.store {
            Store::Flat(flat) => {
                let slot = flat.slot(&self.spec, layer, site);
                match field {
                    Field::What => Flat::what(&self.spec, slot),
                    _ => slot.get(field),
                }
            }
            Store::Puzzle(puzzle) => {
                let what = puzzle.resolved(layer, site).map_or(0, u32::cast_signed);
                match field {
                    Field::What => what,
                    // Java's large variant says that no cell has an owner.
                    Field::Who if self.spec.is_large_puzzle() => {
                        i32::from(what != 0 && layer != SiteType::Cell)
                    }
                    Field::Who => i32::from(what != 0),
                    _ => 0,
                }
            }
            stacks => on_stacks!(stacks, s => s.stack(&self.spec, layer, site).map_or(0, |stack| {
                match level {
                    Some(level) => stack.at(field, level),
                    None => stack.top(field),
                }
            }), _ => 0),
        }
    }

    /// The lowest site below `end` with a component. Much faster on flat sites than asking about
    /// each.
    pub(crate) fn first_with(&self, kind: SiteType, what: i32, end: i32) -> Option<i32> {
        let layer = self.spec.asked(Some(kind));
        match &self.store {
            Store::Flat(flat) if self.spec.at(layer, 0) == Some(0) => {
                let end = usize::try_from(end).unwrap_or(0);
                let slots = flat.layer(layer)?.slots.iter().take(end);
                let found = slots.map(|&slot| Flat::what(&self.spec, slot)).position(|w| w == what);
                found.and_then(|site| i32::try_from(site).ok())
            }
            _ => (0..end).find(|&site| self.what(kind, site) == what),
        }
    }

    /// The component on top of a site.
    pub fn what(&self, kind: impl Into<Option<SiteType>>, site: i32) -> i32 {
        self.field(Field::What, kind.into(), site, None)
    }

    /// The owner of the piece on top of a site.
    pub fn who(&self, kind: impl Into<Option<SiteType>>, site: i32) -> i32 {
        self.field(Field::Who, kind.into(), site, None)
    }

    /// The local state on top of a site.
    pub fn state(&self, kind: impl Into<Option<SiteType>>, site: i32) -> i32 {
        self.field(Field::State, kind.into(), site, None)
    }

    /// The rotation on top of a site.
    pub fn rotation(&self, kind: impl Into<Option<SiteType>>, site: i32) -> i32 {
        self.field(Field::Rotation, kind.into(), site, None)
    }

    /// The piece value on top of a site.
    pub fn value(&self, kind: impl Into<Option<SiteType>>, site: i32) -> i32 {
        self.field(Field::Value, kind.into(), site, None)
    }

    /// The component at a level of a stack. Flat sites ignore the level.
    pub fn what_at(&self, kind: impl Into<Option<SiteType>>, site: i32, level: usize) -> i32 {
        self.field(Field::What, kind.into(), site, Some(level))
    }

    /// The owner at a level of a stack.
    pub fn who_at(&self, kind: impl Into<Option<SiteType>>, site: i32, level: usize) -> i32 {
        self.field(Field::Who, kind.into(), site, Some(level))
    }

    /// The local state at a level of a stack.
    pub fn state_at(&self, kind: impl Into<Option<SiteType>>, site: i32, level: usize) -> i32 {
        self.field(Field::State, kind.into(), site, Some(level))
    }

    /// The rotation at a level of a stack.
    pub fn rotation_at(&self, kind: impl Into<Option<SiteType>>, site: i32, level: usize) -> i32 {
        self.field(Field::Rotation, kind.into(), site, Some(level))
    }

    /// The piece value at a level of a stack.
    pub fn value_at(&self, kind: impl Into<Option<SiteType>>, site: i32, level: usize) -> i32 {
        self.field(Field::Value, kind.into(), site, Some(level))
    }

    /// The number of pieces on a site. On a stack, 1 if the top piece has an owner.
    pub fn count(&self, kind: impl Into<Option<SiteType>>, site: i32) -> i32 {
        let kind = kind.into();
        match &self.store {
            Store::Flat(flat) => {
                Flat::count(&self.spec, flat.slot(&self.spec, self.spec.asked(kind), site))
            }
            Store::Puzzle(_) => i32::from(self.what(kind, site) != 0),
            _ => i32::from(self.who(kind, site) != 0),
        }
    }

    /// The height of the stack on a site.
    pub fn stack_size(&self, kind: impl Into<Option<SiteType>>, site: i32) -> usize {
        let kind = kind.into();
        let layer = self.spec.asked(kind);
        match &self.store {
            // On cells Java answers from the set of empty sites.
            Store::Flat(flat) if layer == SiteType::Cell => {
                let i = self.spec.at(layer, site);
                let layer = flat.layer(layer);
                usize::from(i.zip(layer).is_some_and(|(i, layer)| !layer.empty.get(i)))
            }
            Store::Flat(_) => usize::from(self.what(kind, site) != 0),
            Store::Puzzle(puzzle) if layer == SiteType::Cell => {
                usize::from(puzzle.resolved(layer, site).is_some())
            }
            Store::Puzzle(_) => usize::from(self.what(kind, site) != 0),
            stacks => on_stacks!(stacks, s => s.size(&self.spec, layer, site), _ => 0),
        }
    }

    /// Whether a site is in the set of empty sites.
    pub fn is_empty(&self, kind: impl Into<Option<SiteType>>, site: i32) -> bool {
        let layer = self.spec.asked(kind.into());
        let i = self.spec.at(layer, site);
        let empty = match &self.store {
            Store::Flat(flat) => flat.layer(layer).map(|l| &l.empty),
            Store::Puzzle(puzzle) => (layer == SiteType::Cell).then_some(&puzzle.empty),
            stacks => on_stacks!(stacks, s => s.layer(layer).map(|l| &l.empty), _ => None),
        };
        empty.is_none_or(|empty| i.is_some_and(|i| empty.get(i)))
    }

    /// The set that Java's `emptyRegion` returns: the only one, or else the type's own.
    fn empty_set(&self, kind: Option<SiteType>) -> Option<&Bits> {
        let layer = Flat::empty_target(&self.spec, kind);
        match &self.store {
            Store::Flat(flat) => flat.layer(layer).map(|l| &l.empty),
            Store::Puzzle(puzzle) => Some(&puzzle.empty),
            stacks => on_stacks!(stacks, s => s.layer(layer).map(|l| &l.empty), _ => None),
        }
    }

    /// The empty sites in ascending order, counted from the container's first site.
    pub fn empty_sites(&self, kind: impl Into<Option<SiteType>>) -> impl Iterator<Item = i32> + '_ {
        let sites = self.empty_set(kind.into()).into_iter().flat_map(|set| set.iter());
        sites.filter_map(|i| i32::try_from(i).ok())
    }

    /// [`Container::empty_sites`] as a set.
    pub fn empty_region(&self, kind: impl Into<Option<SiteType>>) -> Region {
        Region::from_words(self.empty_set(kind.into()).map_or(&[], |set| set.words()))
    }

    /// Whether [`Container::empty_sites`] lists a site.
    pub fn lists_as_empty(&self, kind: impl Into<Option<SiteType>>, site: i32) -> bool {
        let set = self.empty_set(kind.into());
        usize::try_from(site).is_ok_and(|site| set.is_some_and(|set| set.get(site)))
    }

    /// Records whether a site is empty. Stacks, counts and values do not do this themselves.
    pub fn set_empty(&mut self, kind: impl Into<Option<SiteType>>, site: i32, empty: bool) {
        let kind = kind.into();
        let layer = match &self.store {
            Store::Flat(_) => Flat::empty_target(&self.spec, kind),
            Store::Puzzle(_) => SiteType::Cell,
            _ => self.spec.asked(kind),
        };
        let Some(i) = self.spec.at(layer, site) else { return };
        let set = match &mut self.store {
            Store::Flat(flat) => flat.layer_mut(layer).map(|l| &mut l.empty),
            Store::Puzzle(puzzle) => Some(&mut puzzle.empty),
            stacks => on_stacks!(stacks, s => s.layer_mut(layer).map(|l| &mut l.empty), _ => None),
        };
        if let Some(set) = set {
            set.set(i, empty);
        }
    }

    /// Whether a cell may be played on. Always true where Java keeps no record.
    pub fn is_playable(&self, site: i32) -> bool {
        let i = self.spec.at(SiteType::Cell, site);
        let listed = |set: &Bits| i.is_some_and(|i| set.get(i));
        match &self.store {
            Store::Flat(flat) if flat.layer(SiteType::Cell).is_none() => true,
            Store::Flat(flat) => flat.playable.as_ref().is_none_or(listed),
            Store::Stacks(stacks) => stacks.playable.as_ref().is_some_and(listed),
            Store::Large(large) => large.stack(&self.spec, SiteType::Cell, site).is_some(),
            Store::Puzzle(_) => false,
        }
    }

    /// Marks a cell as playable or not, on a boardless board.
    pub fn set_playable(&mut self, site: i32, on: bool) {
        let set = match &mut self.store {
            Store::Flat(flat) => flat.playable.as_mut().filter(|_| !self.spec.hand),
            Store::Stacks(stacks) => stacks.playable.as_mut(),
            Store::Large(_) | Store::Puzzle(_) => None,
        };
        if let (Some(set), Some(i)) = (set, self.spec.at(SiteType::Cell, site)) {
            set.set(i, on);
        }
    }

    /// Writes some fields of a site, or of the top of its stack.
    ///
    /// Flat sites keep the set of empty sites up to date. Stacks do not, and an empty stack stays
    /// empty.
    pub fn set_site(&mut self, kind: impl Into<Option<SiteType>>, site: i32, change: Change) {
        let kind = kind.into();
        match &mut self.store {
            // Java's graph state cannot do without a site type.
            Store::Flat(_) if kind.is_none() && Flat::only(&self.spec).is_none() => {}
            Store::Flat(flat) => {
                flat.set_site(&self.spec, Flat::target(&self.spec, kind), site, change);
            }
            Store::Puzzle(_) => {}
            // Java's stacks do nothing when the site type is missing.
            stacks => on_stacks!(stacks, s => if let Some(layer) = kind {
                s.set(&self.spec, layer, site, None, change);
            }, _ => {}),
        }
    }

    /// Whether [`Container::set_site`] would leave everything as it is. Only flat sites are looked
    /// at.
    pub(crate) fn is_as_written(&self, kind: SiteType, site: i32, change: Change) -> bool {
        match &self.store {
            Store::Flat(flat) => flat.is_as_written(&self.spec, kind, site, change),
            _ => false,
        }
    }

    /// Writes some fields of one level of a cell stack. Flat sites ignore the level.
    pub fn set_level(&mut self, site: i32, level: usize, change: Change) {
        match &mut self.store {
            Store::Flat(flat) => {
                let layer = Flat::target(&self.spec, None);
                flat.set_site(&self.spec, layer, site, change);
            }
            Store::Puzzle(_) => {}
            stacks => on_stacks!(stacks, s => {
                s.set(&self.spec, SiteType::Cell, site, Some(level), change);
            }, _ => {}),
        }
    }

    /// Sets the number of pieces on a flat cell, leaving the set of empty sites alone.
    pub fn set_count(&mut self, site: i32, count: i32) {
        let limit = self.spec.limits.count;
        if count != -1
            && limit > 0
            && let Some(slot) = self.flat_cell(site)
        {
            slot.count = cut(count, limit);
        }
    }

    /// Sets the piece value on a flat cell, leaving the set of empty sites alone.
    pub fn set_value(&mut self, site: i32, value: i32) {
        let limit = self.spec.limits.value;
        if value != -1
            && limit > 0
            && let Some(slot) = self.flat_cell(site)
        {
            slot.value = cut(value, limit);
        }
    }

    fn flat_cell(&mut self, site: i32) -> Option<&mut Slot> {
        let i = self.spec.at(SiteType::Cell, site)?;
        match &mut self.store {
            Store::Flat(flat) => flat.layer_mut(SiteType::Cell)?.slots.edit(i),
            _ => None,
        }
    }

    /// Puts a piece on top of a stack. State, rotation and value are whatever that level held.
    pub fn add(&mut self, kind: impl Into<Option<SiteType>>, site: i32, what: i32, who: i32) {
        let layer = self.spec.asked(kind.into());
        let piece = Piece { what, who, ..Piece::default() };
        on_stacks!(&mut self.store, s => s.add(&self.spec, layer, site, piece, false), _ => {});
    }

    /// Puts a piece with all its fields on top of a stack.
    pub fn add_piece(&mut self, kind: impl Into<Option<SiteType>>, site: i32, piece: Piece) {
        let layer = self.spec.asked(kind.into());
        on_stacks!(&mut self.store, s => s.add(&self.spec, layer, site, piece, true), _ => {});
    }

    /// Puts a piece in at a level of a stack. A state, rotation or value of -1 is stored as 0.
    pub fn insert(
        &mut self,
        kind: impl Into<Option<SiteType>>,
        site: i32,
        level: usize,
        piece: Piece,
    ) {
        let layer = self.spec.asked(kind.into());
        on_stacks!(&mut self.store, s => s.insert(&self.spec, layer, site, level, piece), _ => {});
    }

    /// The layer that a removal takes from. Java's graph stacks take a missing type to mean edges.
    fn removal(&self, kind: Option<SiteType>) -> SiteType {
        if self.spec.layers[SiteType::Edge.layer()] {
            kind.unwrap_or(SiteType::Edge)
        } else {
            SiteType::Cell
        }
    }

    /// Clears a flat site, or takes the top piece off a stack. Returns the component.
    pub fn remove(&mut self, kind: impl Into<Option<SiteType>>, site: i32) -> i32 {
        let kind = kind.into();
        let layer = self.removal(kind);
        match &mut self.store {
            Store::Flat(_) => {
                let what = self.what(kind, site);
                self.set_site(kind, site, Change::CLEAR);
                what
            }
            Store::Puzzle(_) => 0,
            stacks => on_stacks!(stacks, s => s.remove_top(&self.spec, layer, site), _ => 0),
        }
    }

    /// Takes out a level of a stack, naming the site type. Returns the component.
    pub fn remove_at(&mut self, kind: impl Into<Option<SiteType>>, site: i32, level: usize) -> i32 {
        let kind = kind.into();
        let layer = self.removal(kind);
        let graph = self.spec.layers[SiteType::Edge.layer()];
        match &mut self.store {
            Store::Stacks(s) => s.remove_level(&self.spec, layer, site, level, false),
            Store::Large(s) => {
                let what = s.remove_level(&self.spec, layer, site, level, false);
                // Java's large graph stacks go on to remove from the edge as well.
                if graph && kind == Some(SiteType::Cell) {
                    s.remove_level(&self.spec, SiteType::Edge, site, level, false)
                } else {
                    what
                }
            }
            Store::Flat(_) | Store::Puzzle(_) => self.remove(kind, site),
        }
    }

    /// Takes out a level of a cell stack by moving the levels above it down, which is what Java
    /// does when no site type is given. Returns the component.
    pub fn remove_shifting(&mut self, site: i32, level: usize) -> i32 {
        match &mut self.store {
            Store::Flat(_) => {
                let kind = Flat::target(&self.spec, None);
                self.remove(kind, site)
            }
            Store::Puzzle(_) => 0,
            stacks => on_stacks!(stacks, s => {
                s.remove_level(&self.spec, SiteType::Cell, site, level, true)
            }, _ => 0),
        }
    }

    /// Forgets a whole stack, leaving the set of empty sites alone.
    pub fn remove_stack(&mut self, kind: impl Into<Option<SiteType>>, site: i32) {
        let layer = self.spec.asked(kind.into());
        on_stacks!(&mut self.store, s => s.remove_stack(&self.spec, layer, site), _ => {});
    }

    /// Whether something about a site is hidden from a player. Flat sites ignore the level.
    pub fn is_hidden(
        &self,
        kind: impl Into<Option<SiteType>>,
        site: i32,
        level: usize,
        player: usize,
        secret: Secret,
    ) -> bool {
        let layer = Flat::target(&self.spec, kind.into());
        match &self.store {
            Store::Flat(flat) => flat.hidden(&self.spec, layer, site, secret, player),
            Store::Puzzle(_) => false,
            stacks => on_stacks!(stacks, s => {
                (1..=self.spec.players).contains(&player)
                    && s.stack(&self.spec, layer, site).is_some_and(|stack| {
                        stack.hidden(level, secret, player, self.spec.limits)
                    })
            }, _ => false),
        }
    }

    /// Hides something about a site from a player, or reveals it.
    pub fn set_hidden(
        &mut self,
        kind: impl Into<Option<SiteType>>,
        site: i32,
        level: usize,
        player: usize,
        secret: Secret,
        on: bool,
    ) {
        let layer = Flat::target(&self.spec, kind.into());
        match &mut self.store {
            Store::Flat(flat) => flat.set_hidden(&self.spec, layer, site, secret, player, on),
            Store::Puzzle(_) => {}
            stacks => on_stacks!(stacks, s => {
                s.set_hidden(&self.spec, layer, site, level, (secret, player, on));
            }, _ => {}),
        }
    }

    /// The values a puzzle variable may still take, ascending.
    pub fn values(&self, kind: SiteType, var: i32) -> impl Iterator<Item = u32> + '_ {
        let puzzle = match &self.store {
            Store::Puzzle(puzzle) => Some(puzzle),
            _ => None,
        };
        puzzle.into_iter().flat_map(move |p| p.values(kind, var))
    }

    /// Whether a puzzle variable may take a value.
    pub fn allows(&self, kind: SiteType, var: i32, value: i32) -> bool {
        matches!(&self.store, Store::Puzzle(puzzle) if puzzle.allows(kind, var, value))
    }

    /// Whether a puzzle variable has exactly one value left.
    pub fn is_resolved(&self, kind: SiteType, var: i32) -> bool {
        matches!(&self.store, Store::Puzzle(puzzle) if puzzle.resolved(kind, var).is_some())
    }

    /// Gives a puzzle variable one value.
    pub fn decide(&mut self, kind: SiteType, var: i32, value: i32) {
        if let Store::Puzzle(puzzle) = &mut self.store {
            puzzle.set(&self.spec, kind, var, value);
        }
    }

    /// Takes a value from a puzzle variable, or gives it back.
    pub fn toggle(&mut self, kind: SiteType, var: i32, value: i32) {
        if let Store::Puzzle(puzzle) = &mut self.store {
            puzzle.toggle(&self.spec, kind, var, value);
        }
    }

    /// Gives a puzzle variable its first `count` values back.
    pub fn reset_variable(&mut self, kind: SiteType, var: i32, count: i32) {
        if let Store::Puzzle(puzzle) = &mut self.store {
            puzzle.reset(&self.spec, kind, var, count);
        }
    }
}
