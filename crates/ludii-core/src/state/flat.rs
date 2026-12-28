//! Storage with one entry on each site, for Java's four flat container states.

use super::bits::Bits;
use super::kept::Kept;
use super::layout::Spec;
use super::site::{Change, Field, LAYERS, Limits, Secret, SiteType};

/// What one flat site, or one level of a stack, holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Slot {
    pub(crate) count: i32,
    pub(crate) value: i32,
    what: u16,
    who: u16,
    state: u16,
    rotation: u16,
}

impl Slot {
    /// Everything that it holds.
    pub(crate) fn packed(self) -> [u64; 2] {
        let Self { count, value, what, who, state, rotation } = self;
        let piece = [what, who, state, rotation].into_iter().map(u64::from);
        let numbers = [count, value].into_iter().map(|n| u64::from(n.cast_unsigned()));
        [piece.fold(0, |all, n| all << 16 | n), numbers.fold(0, |all, n| all << 32 | n)]
    }

    pub(crate) fn get(self, field: Field) -> i32 {
        i32::from(match field {
            Field::What => self.what,
            Field::Who => self.who,
            Field::State => self.state,
            Field::Rotation => self.rotation,
            Field::Value => return self.value,
        })
    }

    /// Writes a value, cut to what the field can hold where Java would throw.
    pub(crate) fn set(&mut self, field: Field, value: i32, limits: Limits) {
        let value = cut(value, limits.of(field));
        let small = u16::try_from(value).unwrap_or(u16::MAX);
        match field {
            Field::What => self.what = small,
            Field::Who => self.who = small,
            Field::State => self.state = small,
            Field::Rotation => self.rotation = small,
            Field::Value => self.value = value,
        }
    }
}

/// Keeps a value between zero and a limit.
pub(crate) fn cut(value: i32, limit: i32) -> i32 {
    value.clamp(0, limit.max(0))
}

/// The sites of one type.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Layer {
    pub(crate) slots: Kept<Slot>,
    /// Sites with nothing on them, as far as anyone has said.
    pub(crate) empty: Bits,
    /// For each secret and player in turn, the sites it applies to.
    pub(crate) hidden: Bits,
}

impl Layer {
    fn new(spec: &Spec, kind: usize) -> Self {
        let len = spec.lengths[kind];
        let sets = if spec.hidden { Secret::ALL.len() * spec.players } else { 0 };
        Self {
            slots: vec![Slot::default(); len].into(),
            empty: Bits::first(spec.existing[kind], len),
            hidden: Bits::new(sets * len),
        }
    }

    fn occupied(&self, spec: &Spec, i: usize) -> bool {
        self.slots.get(i).is_some_and(|&slot| Flat::count(spec, slot) != 0)
    }

    /// Where [`Layer::hidden`] keeps one secret about a site.
    fn secret(&self, spec: &Spec, i: usize, secret: Secret, player: usize) -> Option<usize> {
        let known = i < self.slots.len() && (1..=spec.players).contains(&player);
        known.then(|| (secret as usize * spec.players + player - 1) * self.slots.len() + i)
    }
}

/// A container with flat sites.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Flat {
    pub(crate) layers: [Option<Layer>; 3],
    /// Cells that may be played on, in a boardless game. A hand's set stays as it starts, empty.
    pub(crate) playable: Option<Bits>,
}

impl Flat {
    pub(crate) fn new(spec: &Spec) -> Self {
        let layer = |kind: usize| spec.layers[kind].then(|| Layer::new(spec, kind));
        Self {
            layers: [layer(0), layer(1), layer(2)],
            playable: spec.boardless.then(|| Bits::new(spec.lengths[0])),
        }
    }

    /// The only layer, if the container has one. Such a container ignores the site type on writing.
    pub(crate) fn only(spec: &Spec) -> Option<SiteType> {
        let mut present = LAYERS.into_iter().filter(|t| spec.layers[t.layer()]);
        let first = present.next()?;
        present.next().is_none().then_some(first)
    }

    /// The layer that a write lands in.
    pub(crate) fn target(spec: &Spec, kind: Option<SiteType>) -> SiteType {
        Self::only(spec).unwrap_or_else(|| spec.asked(kind))
    }

    /// The layer whose empty set a call names. Graph games go by the type even in a hand.
    pub(crate) fn empty_target(spec: &Spec, kind: Option<SiteType>) -> SiteType {
        Self::only(spec).unwrap_or_else(|| kind.unwrap_or(SiteType::Cell))
    }

    pub(crate) fn layer(&self, layer: SiteType) -> Option<&Layer> {
        self.layers[layer.layer()].as_ref()
    }

    pub(crate) fn layer_mut(&mut self, layer: SiteType) -> Option<&mut Layer> {
        self.layers[layer.layer()].as_mut()
    }

    pub(crate) fn slot(&self, spec: &Spec, layer: SiteType, site: i32) -> Slot {
        let slot = spec.at(layer, site).and_then(|i| self.layer(layer)?.slots.get(i));
        slot.copied().unwrap_or_default()
    }

    /// The number of pieces, which without a count field is whether there is a piece.
    pub(crate) fn count(spec: &Spec, slot: Slot) -> i32 {
        match spec.limits.count {
            1.. => slot.count,
            _ => i32::from(slot.who != 0 || (spec.limits.what > 0 && slot.what != 0)),
        }
    }

    pub(crate) fn what(spec: &Spec, slot: Slot) -> i32 {
        slot.get(if spec.limits.what > 0 { Field::What } else { Field::Who })
    }

    pub(crate) fn set_site(&mut self, spec: &Spec, layer: SiteType, site: i32, change: Change) {
        let Some(i) = spec.at(layer, site) else { return };
        let Some(l) = self.layer_mut(layer) else { return };
        let was_occupied = l.occupied(spec, i);
        let Some(&before) = l.slots.get(i) else { return };
        let mut after = before;
        write(&mut after, spec.limits, change);
        if after != before
            && let Some(slot) = l.slots.edit(i)
        {
            *slot = after;
        }
        let occupied = l.occupied(spec, i);
        if occupied == was_occupied {
            return;
        }
        l.empty.set(i, !occupied);
        if layer == SiteType::Cell {
            self.open_around(spec, i, occupied, change);
        }
    }

    /// Updates the playable cells of a boardless board after a cell is filled or emptied.
    fn open_around(&mut self, spec: &Spec, i: usize, occupied: bool, change: Change) {
        let (Some(playable), Some(adjacent)) = (&mut self.playable, &spec.adjacent) else { return };
        let Some(cells) = &self.layers[SiteType::Cell.layer()] else { return };
        let is_occupied = |c: usize| cells.occupied(spec, c);
        let around = |c: usize| adjacent.get(c).map_or(&[][..], Vec::as_slice);
        let any_neighbour = |c: usize| around(c).iter().any(|&n| is_occupied(n));
        // Java does this only when no value is given.
        if change.value == -1 {
            if occupied {
                playable.set(i, false);
                for &n in around(i).iter().filter(|&&n| !is_occupied(n)) {
                    playable.set(n, true);
                }
            } else {
                for &c in std::iter::once(&i).chain(around(i)) {
                    playable.set(c, !is_occupied(c) && any_neighbour(c));
                }
            }
        }
        if change.what == 0 && !occupied {
            for &c in std::iter::once(&i).chain(around(i)).filter(|&&c| !is_occupied(c)) {
                playable.set(c, any_neighbour(c));
            }
        }
    }

    pub(crate) fn is_as_written(
        &self,
        spec: &Spec,
        kind: SiteType,
        site: i32,
        change: Change,
    ) -> bool {
        let layer = Self::target(spec, Some(kind));
        let slot = spec.at(layer, site).and_then(|i| self.layer(layer)?.slots.get(i));
        slot.is_none_or(|&slot| {
            let mut written = slot;
            write(&mut written, spec.limits, change);
            written == slot
        })
    }

    pub(crate) fn hidden(
        &self,
        spec: &Spec,
        layer: SiteType,
        site: i32,
        secret: Secret,
        player: usize,
    ) -> bool {
        let at = spec.at(layer, site);
        self.layer(layer).zip(at).is_some_and(|(layer, i)| {
            layer.secret(spec, i, secret, player).is_some_and(|at| layer.hidden.get(at))
        })
    }

    pub(crate) fn set_hidden(
        &mut self,
        spec: &Spec,
        layer: SiteType,
        site: i32,
        secret: Secret,
        player: usize,
        on: bool,
    ) {
        if let Some(i) = spec.at(layer, site)
            && let Some(layer) = self.layer_mut(layer)
            && let Some(at) = layer.secret(spec, i, secret, player)
        {
            layer.hidden.set(at, on);
        }
    }
}

/// Writes the fields of a change into a slot.
fn write(slot: &mut Slot, limits: Limits, change: Change) {
    if change.who != -1 {
        slot.set(Field::Who, change.who, limits);
    }
    // Without a field for the component, it overwrites the owner.
    if change.what != -1 {
        let field = if limits.what > 0 { Field::What } else { Field::Who };
        slot.set(field, change.what, limits);
    }
    if change.count != -1 && limits.count > 0 {
        slot.count = cut(change.count, limits.count);
    }
    for (field, value) in [
        (Field::State, change.state),
        (Field::Rotation, change.rotation),
        (Field::Value, change.value),
    ] {
        if value != -1 && limits.of(field) > 0 {
            slot.set(field, value, limits);
        }
    }
}
