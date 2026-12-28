//! Storage with a stack on each site, for Java's four stacking container states.

use super::bits::Bits;
use super::kept::Kept;
use super::layout::Spec;
use super::site::{Change, Field, Limits, Piece, Secret, SiteType};

/// What the two kinds of stack can do. Java's quirks differ between them.
pub(crate) trait Stack: Clone + Default {
    /// Whether these stacks exist from the start and cannot be restarted once removed.
    const PERMANENT: bool;

    fn size(&self) -> usize;
    /// The field at a level, or 0 at or above the size.
    fn at(&self, field: Field, level: usize) -> i32;
    fn top(&self, field: Field) -> i32;
    fn set_at(&mut self, field: Field, level: usize, value: i32, limits: Limits);
    fn set_top(&mut self, field: Field, value: i32, limits: Limits);
    /// Raises the size, unless the stack is as tall as it can be.
    fn grow(&mut self) -> bool;
    fn shrink(&mut self);
    /// Takes the top piece off.
    fn drop_top(&mut self, limits: Limits);
    /// Takes out a level, as a removal that names the site type does.
    fn drop_level(&mut self, level: usize, limits: Limits);
    fn hidden(&self, level: usize, secret: Secret, player: usize, limits: Limits) -> bool;
    fn set_hidden(&mut self, level: usize, secret: Secret, player: usize, on: bool, limits: Limits);

    /// Moves the levels above `level` down one, then zeroes the component and owner on top.
    fn shift_down(&mut self, level: usize, limits: Limits) {
        for i in level..self.size().saturating_sub(1) {
            for field in Field::ALL {
                self.set_at(field, i, self.at(field, i + 1), limits);
            }
        }
        self.set_top(Field::What, 0, limits);
        self.set_top(Field::Who, 0, limits);
        self.shrink();
    }
}

/// What is hidden from whom in one stack: the players as bits, for each level and secret.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Secrets(Vec<[u32; Secret::ALL.len()]>);

impl Secrets {
    pub(crate) fn get(&self, level: usize, secret: Secret, player: usize) -> bool {
        self.0.get(level).is_some_and(|players| players[secret as usize] >> player & 1 != 0)
    }

    pub(crate) fn set(&mut self, level: usize, secret: Secret, player: usize, on: bool) {
        if self.0.len() <= level {
            self.0.resize(level + 1, Default::default());
        }
        let players = &mut self.0[level][secret as usize];
        *players = *players & !(1 << player) | u32::from(on) << player;
    }
}

/// The sites of one type.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Layer<S> {
    /// `None` where no stack has been started, or a whole stack was removed.
    pub(crate) stacks: Kept<Option<S>>,
    pub(crate) empty: Bits,
}

impl<S: Stack> Layer<S> {
    fn occupied(&self, i: usize) -> bool {
        self.stacks.get(i).is_some_and(|s| s.as_ref().is_some_and(|s| s.top(Field::What) != 0))
    }
}

/// A container with stacks.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Stacked<S> {
    pub(crate) layers: [Option<Layer<S>>; 3],
    /// Cells that may be played on, in a boardless game.
    pub(crate) playable: Option<Bits>,
}

impl<S: Stack> Stacked<S> {
    pub(crate) fn new(spec: &Spec) -> Self {
        let layer = |i: usize| {
            spec.layers[i].then(|| Layer {
                stacks: vec![S::PERMANENT.then(S::default); spec.lengths[i]].into(),
                empty: Bits::first(spec.existing[i], spec.lengths[i]),
            })
        };
        let boardless = spec.adjacent.is_some() && !S::PERMANENT;
        Self {
            layers: [layer(0), layer(1), layer(2)],
            playable: boardless.then(|| Bits::new(spec.lengths[0])),
        }
    }

    pub(crate) fn layer(&self, layer: SiteType) -> Option<&Layer<S>> {
        self.layers[layer.layer()].as_ref()
    }

    pub(crate) fn layer_mut(&mut self, layer: SiteType) -> Option<&mut Layer<S>> {
        self.layers[layer.layer()].as_mut()
    }

    pub(crate) fn stack(&self, spec: &Spec, layer: SiteType, site: i32) -> Option<&S> {
        self.layer(layer)?.stacks.get(spec.at(layer, site)?)?.as_ref()
    }

    fn existing(&mut self, spec: &Spec, layer: SiteType, site: i32) -> Option<&mut S> {
        let i = spec.at(layer, site)?;
        self.layer_mut(layer)?.stacks.edit(i)?.as_mut()
    }

    /// The stack on a site, starting one if this kind of storage can.
    fn started(&mut self, spec: &Spec, layer: SiteType, site: i32) -> Option<&mut S> {
        let stack = self.layer_mut(layer)?.stacks.edit(spec.at(layer, site)?)?;
        if S::PERMANENT { stack.as_mut() } else { Some(stack.get_or_insert_default()) }
    }

    pub(crate) fn size(&self, spec: &Spec, layer: SiteType, site: i32) -> usize {
        self.stack(spec, layer, site).map_or(0, S::size)
    }

    /// Puts a piece on top. Without `all`, state, rotation and value are whatever the level held.
    pub(crate) fn add(&mut self, spec: &Spec, layer: SiteType, site: i32, piece: Piece, all: bool) {
        let Some(stack) = self.started(spec, layer, site) else { return };
        if !stack.grow() {
            return;
        }
        let fields = if all { &Field::ALL[..] } else { &[Field::What, Field::Who][..] };
        for &field in fields {
            stack.set_top(field, piece.get(field), spec.limits);
        }
        if layer == SiteType::Cell {
            self.open_around(spec, site);
        }
    }

    /// Closes the cell of a boardless board that got a piece, and opens the empty ones around it.
    fn open_around(&mut self, spec: &Spec, site: i32) {
        if let (Some(playable), Some(adjacent)) = (&mut self.playable, &spec.adjacent)
            && let (Some(i), Some(cells)) = (spec.at(SiteType::Cell, site), &self.layers[0])
        {
            playable.set(i, false);
            for &n in adjacent.get(i).into_iter().flatten().filter(|&&n| !cells.occupied(n)) {
                playable.set(n, true);
            }
        }
    }

    /// Puts a piece in at a level, raising the pieces from there up. A level above the size does
    /// nothing.
    pub(crate) fn insert(
        &mut self,
        spec: &Spec,
        layer: SiteType,
        site: i32,
        level: usize,
        piece: Piece,
    ) {
        let limits = spec.limits;
        // Java mixes up value and level for a piece put on top of these, writing a 0.
        let mixed_up = layer == SiteType::Vertex || (layer == SiteType::Edge && S::PERMANENT);
        let Some(stack) = self.started(spec, layer, site) else { return };
        let size = stack.size();
        let zeroed = |field| match piece.get(field) {
            -1 if !matches!(field, Field::What | Field::Who) => 0,
            v => v,
        };
        if level == size {
            if !stack.grow() {
                return;
            }
            for field in Field::ALL {
                if field == Field::Value && mixed_up {
                    if let Ok(at) = usize::try_from(zeroed(field)) {
                        stack.set_at(field, at, 0, limits);
                    }
                } else {
                    stack.set_top(field, zeroed(field), limits);
                }
            }
        } else if level < size {
            if !stack.grow() {
                return;
            }
            for i in (level..size).rev() {
                for field in Field::ALL {
                    stack.set_at(field, i + 1, stack.at(field, i), limits);
                }
            }
            for field in Field::ALL {
                stack.set_at(field, level, zeroed(field), limits);
            }
        }
        let now_empty = stack.size() == 0;
        if (size == 0) != now_empty
            && let (Some(i), Some(layer)) = (spec.at(layer, site), self.layer_mut(layer))
        {
            layer.empty.set(i, now_empty);
        }
    }

    pub(crate) fn remove_top(&mut self, spec: &Spec, layer: SiteType, site: i32) -> i32 {
        let Some(stack) = self.existing(spec, layer, site) else { return 0 };
        let what = stack.top(Field::What);
        stack.drop_top(spec.limits);
        what
    }

    /// Takes out a level. With `shifting`, does it the way the untyped removal does.
    pub(crate) fn remove_level(
        &mut self,
        spec: &Spec,
        layer: SiteType,
        site: i32,
        level: usize,
        shifting: bool,
    ) -> i32 {
        let Some(stack) = self.existing(spec, layer, site) else { return 0 };
        let what = stack.at(Field::What, level);
        if shifting {
            stack.shift_down(level, spec.limits);
        } else {
            stack.drop_level(level, spec.limits);
        }
        what
    }

    pub(crate) fn remove_stack(&mut self, spec: &Spec, layer: SiteType, site: i32) {
        let at = spec.at(layer, site);
        if let Some(stack) = at.and_then(|i| self.layer_mut(layer)?.stacks.edit(i)) {
            *stack = None;
        }
    }

    /// Writes the fields of the top piece, or of one level. An empty stack stays empty.
    pub(crate) fn set(
        &mut self,
        spec: &Spec,
        layer: SiteType,
        site: i32,
        level: Option<usize>,
        change: Change,
    ) {
        let Some(stack) = self.started(spec, layer, site) else { return };
        for (field, value) in [
            (Field::Who, change.who),
            (Field::What, change.what),
            (Field::State, change.state),
            (Field::Rotation, change.rotation),
            (Field::Value, change.value),
        ] {
            if value != -1 {
                match level {
                    Some(level) => stack.set_at(field, level, value, spec.limits),
                    None => stack.set_top(field, value, spec.limits),
                }
            }
        }
    }

    pub(crate) fn set_hidden(
        &mut self,
        spec: &Spec,
        layer: SiteType,
        site: i32,
        level: usize,
        (secret, player, on): (Secret, usize, bool),
    ) {
        if spec.hidden
            && (1..=spec.players).contains(&player)
            && let Some(stack) = self.existing(spec, layer, site)
        {
            stack.set_hidden(level, secret, player, on, spec.limits);
        }
    }
}
