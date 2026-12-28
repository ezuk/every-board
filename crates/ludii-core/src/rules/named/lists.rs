//! What a word such as `Rows` stands for in a deduction puzzle: several lists of sites, which the
//! constraints look at one by one.

use crate::board::{Area, Line, Relation};
use crate::budget::Budget;
use crate::direction::Direction;
use crate::game::Game;
use crate::rules::StaticRegion;
use crate::site::SiteType;

/// The lists of sites that one word stands for. They never change.
#[derive(Clone, Debug)]
pub(in crate::rules) struct Lists {
    pub(in crate::rules) word: StaticRegion,
    pub(in crate::rules) all: Vec<Vec<i32>>,
}

const SIDES: [Area; 8] = [
    Area::SideN,
    Area::SideNE,
    Area::SideE,
    Area::SideSE,
    Area::SideS,
    Area::SideSW,
    Area::SideW,
    Area::SideNW,
];

impl Lists {
    /// A word before the game is there to work it out.
    pub(in crate::rules) fn new(word: StaticRegion) -> Self {
        Self { word, all: vec![] }
    }

    /// Works the lists out. `labelled` hints can be of vertices and edges too.
    pub(in crate::rules) fn fill(&mut self, game: &Game, labelled: bool, budget: &Budget) {
        let (board, kind) = (&game.equipment.board.topology, game.default_site);
        let sites = 0..board.elements(kind).len() as i32;
        let lines = |line| {
            let lists = board.lines(kind, line);
            (0..lists.len()).map(|at| lists.get(at).to_vec()).collect()
        };
        let corners = board.area(kind, Area::Corners);
        self.all = match self.word {
            StaticRegion::Rows => lines(Line::Rows),
            StaticRegion::Columns => lines(Line::Columns),
            StaticRegion::Layers => lines(Line::Layers),
            // Java never fills in its list of diagonals.
            StaticRegion::Diagonals => vec![],
            StaticRegion::AllSites => vec![sites.collect()],
            StaticRegion::Corners => corners.iter().map(|&site| vec![site]).collect(),
            StaticRegion::Sides => SIDES.map(|side| board.area(kind, side).to_vec()).into(),
            StaticRegion::SidesNoCorners => {
                let inner = |side| {
                    let side = board.area(kind, side).iter().copied();
                    side.filter(|site| !corners.contains(site)).collect()
                };
                SIDES.map(inner).into()
            }
            StaticRegion::HintRegions => hinted(game, labelled),
            StaticRegion::AllDirections => {
                sites.map_while(|site| in_sight(game, site, budget)).collect()
            }
            StaticRegion::SubGrids => sub_grids(game),
            StaticRegion::Regions | StaticRegion::Vertices | StaticRegion::Touching => {
                let pairs = |site| {
                    let near = board.neighbours(kind, site, Relation::Adjacent);
                    near.iter().map(move |&other| vec![site, other])
                };
                sites.flat_map(pairs).collect()
            }
        };
    }
}

/// The sites of the hints. Without a label only those of cells count.
fn hinted(game: &Game, labelled: bool) -> Vec<Vec<i32>> {
    let kinds = [SiteType::Vertex, SiteType::Cell, SiteType::Edge];
    let found = kinds.into_iter().find(|&kind| labelled && !game.hints.of(kind).is_empty());
    let hints = game.hints.of(found.unwrap_or(SiteType::Cell));
    hints.iter().map(|hint| hint.sites.clone()).collect()
}

/// A site and every site that a straight line from it passes.
fn in_sight(game: &Game, site: i32, budget: &Budget) -> Option<Vec<i32>> {
    let (board, kind) = (&game.equipment.board.topology, game.default_site);
    let mut seen = vec![false; board.elements(kind).len()];
    let mut found = vec![];
    let lines = board.radials(kind, site, Direction::All);
    let passed = lines.into_iter().flat_map(|line| line.sites().iter().copied());
    for other in std::iter::once(site).chain(passed) {
        if !budget.spend(1) {
            return None;
        }
        let seen = usize::try_from(other).ok().and_then(|at| seen.get_mut(at));
        if seen.is_some_and(|seen| !std::mem::replace(seen, true)) {
            found.push(other);
        }
    }
    Some(found)
}

/// The squares of a Sudoku grid. Their size follows from the number of cells.
fn sub_grids(game: &Game) -> Vec<Vec<i32>> {
    let cells = &game.equipment.board.topology.cells;
    let size = cells.len().isqrt().isqrt() as i32;
    let square = |row: i32, column: i32| {
        let inside = |at: i32, part: i32| at >= part * size && at < (part + 1) * size;
        let found = cells.iter().enumerate();
        let found = found.filter(|(_, cell)| inside(cell.row, row) && inside(cell.column, column));
        found.map(|(site, _)| site as i32).collect()
    };
    (0..size).flat_map(|row| (0..size).map(move |column| square(row, column))).collect()
}
