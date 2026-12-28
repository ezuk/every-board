//! Pieces that cover several sites, and dominoes among them.

use std::sync::Arc;

use super::State;
use crate::board::Board;
use crate::budget::Budget;
use crate::direction::{Direction, Facing};
use crate::equipment::{Component, ComponentKind};
use crate::site::SiteType;

/// What a position has to know about pieces that cover several sites.
#[derive(Clone, Debug, Default)]
pub struct LargePieces(Option<Arc<Shapes>>);

#[derive(Debug)]
struct Shapes {
    board: Arc<Board>,
    /// The components that cover several sites, by number.
    pieces: Vec<Option<Component>>,
    /// The components of a game with dominoes, which are all in the pile at first.
    pile: Vec<i32>,
    /// Whether dominoes open up sites around the ends of the line that they form.
    line_of_play: bool,
}

/// Two are equal if they are the same one.
impl PartialEq for LargePieces {
    fn eq(&self, other: &Self) -> bool {
        match (&self.0, &other.0) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (a, b) => a.is_none() && b.is_none(),
        }
    }
}

impl Eq for LargePieces {}

impl LargePieces {
    /// Whether the game has pieces that cover several sites.
    pub fn any(&self) -> bool {
        self.0.is_some()
    }

    /// Takes what is needed from the components of a game.
    pub fn new(board: &Arc<Board>, components: &[Component], line_of_play: bool) -> Self {
        let dominoes = components.iter().skip(1).any(|piece| piece.name.contains("Domino"));
        if !dominoes && !components.iter().any(Component::is_large) {
            return Self::default();
        }
        let large = |piece: &Component| Some(piece.clone()).filter(Component::is_large);
        let numbers = if dominoes { 1..components.len() as i32 } else { 0..0 };
        Self(Some(Arc::new(Shapes {
            board: board.clone(),
            pieces: components.iter().map(large).collect(),
            pile: numbers.collect(),
            line_of_play,
        })))
    }

    fn piece(&self, what: i32) -> Option<(&Shapes, &Component)> {
        let shapes = self.0.as_deref()?;
        let piece = shapes.pieces.get(usize::try_from(what).ok()?)?.as_ref()?;
        Some((shapes, piece))
    }

    /// The cells that a component covers from `site` in a local state, the first being `site`.
    /// Nothing if it covers one site only.
    pub fn covers(&self, what: i32, site: i32, state: i32) -> Option<Vec<i32>> {
        let (shapes, piece) = self.piece(what)?;
        // A walk is a short list, so it needs no budget.
        Some(piece.covers(&shapes.board.topology, site, state, &Budget::unlimited()))
    }

    /// The numbers on the two halves of a domino.
    pub fn domino(&self, what: i32) -> Option<(i32, i32)> {
        match self.piece(what)?.1.kind {
            ComponentKind::Domino(first, second) => Some((first, second)),
            _ => None,
        }
    }

    /// The dominoes that are in the pile when a game starts.
    pub(super) fn pile(&self) -> &[i32] {
        self.0.as_deref().map_or(&[], |shapes| &shapes.pile)
    }

    /// Whether the game is one of dominoes. Java goes by the names of the pieces.
    pub fn has_dominoes(&self) -> bool {
        !self.pile().is_empty()
    }

    /// Whether dominoes form a line of play.
    pub(crate) fn line_of_play(&self) -> bool {
        self.0.as_deref().is_some_and(|shapes| shapes.line_of_play)
    }
}

impl State {
    /// Marks the cells that a large piece has come to cover, its root included.
    ///
    /// `container` holds the root, and `count` is what each cell is said to have. With `dominoes`,
    /// the halves of a domino write their numbers on their cells.
    pub(crate) fn cover(
        &mut self,
        container: usize,
        what: i32,
        cells: &[i32],
        count: i32,
        dominoes: bool,
    ) {
        let numbers = self.layout().features().large.domino(what);
        let Some(container) = self.container_mut(container) else { return };
        for &cell in cells {
            container.set_empty(SiteType::Cell, cell, false);
            container.set_count(cell, count);
        }
        if let (true, Some(numbers)) = (dominoes, numbers) {
            write_numbers(container, cells, numbers);
        }
    }

    /// Frees the cells that a large piece has left.
    pub(crate) fn uncover(&mut self, container: usize, what: i32, cells: &[i32]) {
        let numbers = self.layout().features().large.domino(what);
        let Some(held) = self.container_mut(container) else { return };
        for &cell in cells {
            held.set_empty(SiteType::Cell, cell, true);
            held.set_count(cell, 0);
        }
        // Java writes the numbers again where it might have been expected to clear them.
        if let (0, Some(numbers)) = (container, numbers) {
            write_numbers(held, cells, numbers);
        }
    }

    /// Works out anew where dominoes may go, at the ends of the line that they form.
    ///
    /// `moved` is the domino that was just put down.
    pub(crate) fn open_line_of_play(&mut self, moved: i32, kind: SiteType) {
        let large = self.layout().features().large.clone();
        let cells = self.layout().features().containers.first().map_or(0, |c| c.sites) as i32;
        if let Some(board) = self.container_mut(0) {
            (0..cells).for_each(|cell| board.set_playable(cell, false));
        }
        for site in 0..cells {
            let what = self.what(kind, site);
            let state = self.state(kind, site);
            if what == 0 {
                continue;
            }
            // Java walks the shape of the domino that moved, which all dominoes share.
            let Some(cells) = large.covers(moved, site, state) else { continue };
            let [a, b, c, d, e, f, g, h] = domino_cells(&cells);
            let Ok(state) = usize::try_from(state) else { continue };
            // The side of a domino that faces west, north, east or south before it is turned.
            let side = |side: usize| {
                let sides = [Direction::W, Direction::N, Direction::E, Direction::S];
                (state < sides.len()).then(|| sides[(side + state) % sides.len()])
            };
            let ends = [(a, b, 0, false, true), (h, g, 2, false, false)];
            let flanks = [(c, f, 1, true, true), (d, e, 3, true, true)];
            let is_double = large.domino(what).is_some_and(|(first, second)| first == second);
            let flanks = flanks.iter().filter(|_| is_double);
            for &(one, other, way, double, left) in ends.iter().chain(flanks) {
                if let Some(way) = side(way) {
                    self.open_end((one, other), way, double, left);
                }
            }
        }
    }

    /// Opens the cells beyond one end of a domino, if the next two are free.
    fn open_end(&mut self, ends: (i32, i32), way: Direction, double: bool, left: bool) {
        let Some(shapes) = self.layout().features().large.0.clone() else { return };
        let board = &shapes.board.topology;
        let line = |site: i32, way: Direction| {
            board.radials(SiteType::Cell, site, way).next().map(|radial| radial.sites())
        };
        let (Some(one), Some(other)) = (line(ends.0, way), line(ends.1, way)) else { return };
        let free = |state: &Self, site: i32| state.is_empty(SiteType::Cell, site);
        if one.len() <= 2 || other.len() <= 2 || !free(self, one[1]) || !free(self, other[1]) {
            return;
        }
        let aside = Facing::new(way).map(|way| {
            let (port, starboard) = (way.left().left(), way.right().right());
            if left { (port, starboard) } else { (starboard, port) }
        });
        for (step, (&to, &beside)) in one.iter().zip(other).enumerate().take(5).skip(1) {
            if !free(self, to) || !free(self, beside) {
                return;
            }
            let mut opened = vec![to, beside];
            if let Some((first, second)) = aside.filter(|_| !double && step < 3) {
                let next = |site, way: Facing| line(site, way.direction())?.get(1).copied();
                let sides = [next(ends.0, first), next(ends.1, second)];
                opened.extend(sides.into_iter().flatten().filter(|&site| free(self, site)));
            }
            if let Some(board) = self.container_mut(0) {
                opened.into_iter().for_each(|site| board.set_playable(site, true));
            }
        }
    }
}

/// The eight cells of a domino. One that is turned so that it does not fit on the board covers
/// none, and Java then reads the number of each as 0.
pub(crate) fn domino_cells(covered: &[i32]) -> [i32; 8] {
    std::array::from_fn(|place| covered.get(place).copied().unwrap_or(0))
}

/// Writes the numbers of a domino on the cells of its two halves.
fn write_numbers(held: &mut super::Container, cells: &[i32], (first, second): (i32, i32)) {
    for (place, cell) in domino_cells(cells).into_iter().enumerate() {
        held.set_value(cell, if place < 4 { first } else { second });
    }
}
