//! Boards: the graph of vertices, edges and cells that a game is played on.
//!
//! [`Board::build`] turns the board construct of a game into its [`Graph`] and the [`Topology`]
//! that rules look at. Numbering and coordinates follow Java exactly.

mod areas;
mod build;
mod distances;
mod generate;
mod geometry;
mod graph;
mod kinds;
mod lists;
mod mancala;
mod measure;
mod operate;
mod polygon;
mod radials;
mod relations;
mod steps;
mod surakarta;
mod topology;
mod track;
mod value;
mod work;

pub use areas::{Area, Line};
pub use distances::Goal;
pub use geometry::{Point, Vector};
pub use graph::{Edge, Face, Graph, Pivot, Style, Vertex};
pub use kinds::{Basis, Shape};
pub use lists::Lists;
pub use measure::property;
pub use radials::Radial;
pub use relations::Relation;
pub use steps::Step;
pub use topology::{Element, Topology};
pub use track::{END, Stop, Track};

use crate::budget::Budget;
use crate::error::Error;
use crate::language::{Arg, Call};
use crate::site::SiteType;
use topology::Numbering;
use value::{dimension, given, needed, word};
use work::{Work, unsupported};

/// Which board construct a board came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoardKind {
    /// `(board ...)`.
    Board,
    /// `(boardless ...)`.
    Boardless,
    /// `(mancalaBoard ...)`.
    Mancala,
    /// `(surakartaBoard ...)`.
    Surakarta,
}

impl BoardKind {
    /// Java's name for the board.
    pub fn name(self) -> &'static str {
        match self {
            Self::Board => "Board",
            Self::Boardless => "Boardless",
            Self::Mancala => "MancalaBoard",
            Self::Surakarta => "SurakartaBoard",
        }
    }
}

/// A board ready to be played on.
#[derive(Clone, Debug)]
pub struct Board {
    /// The construct it came from.
    pub kind: BoardKind,
    /// The kind of site that pieces go on unless a rule says otherwise.
    pub default_site: SiteType,
    /// Its shape.
    pub graph: Graph,
    /// The sizes its generator reports, such as rows and columns. Empty for most other boards.
    pub dim: Vec<i32>,
    /// Whether two sites of a kind had the same coordinate, by [`SiteType::index`].
    pub duplicate_coordinates: [bool; 3],
    /// Its sites.
    pub topology: Topology,
    /// Its tracks, in order. A track's number is its place here.
    pub tracks: Vec<Track>,
}

impl Board {
    /// Builds the board that `call` describes.
    ///
    /// `three_dimensions` says whether the game uses layers, which changes how rows and columns
    /// are counted.
    pub fn build(call: &Call, three_dimensions: bool, budget: &Budget) -> Result<Self, Error> {
        let work = Work::new(budget);
        let name = call.class.name.strip_prefix("game.equipment.container.board.");
        let (kind, default_site, generated) = match name {
            Some("Board") => {
                let site = word(call, "use").and_then(SiteType::from_name);
                let site = site.unwrap_or(SiteType::Cell);
                let generated = build::graph(needed(call, "graphFn")?, site, work)?;
                (BoardKind::Board, site, generated)
            }
            Some("Boardless") => (BoardKind::Boardless, SiteType::Cell, boardless(call, work)?),
            Some("custom.MancalaBoard") => {
                let graph = mancala::mancala(call, work)?;
                let generated = generate::Generated::new(graph, []);
                (BoardKind::Mancala, SiteType::Vertex, generated)
            }
            Some("custom.SurakartaBoard") => {
                let site = SiteType::Vertex;
                let generated = build::graph(needed(call, "graphFn")?, site, work)?;
                (BoardKind::Surakarta, site, generated)
            }
            _ => return Err(unsupported(call.class.name)),
        };
        let generate::Generated { graph, dim } = generated;
        if !graph.vertices.iter().all(|v| v.at.is_finite()) {
            return Err(work::invalid("The board has a position that is not a number"));
        }
        let measures = measure::measure(&graph, work)?;
        let duplicate_coordinates = measures.duplicate_coordinates;
        let boardless = kind == BoardKind::Boardless;
        let numbering = Numbering { boardless, three_dimensions };
        let topology = Topology::build(&graph, measures, numbering, work)?;
        let tracks = match kind {
            BoardKind::Surakarta => surakarta::tracks(call, &topology, graph.style.basis, work)?,
            // The numbers on a puzzle's sites take the place of tracks.
            _ if given(call, "values").or(given(call, "valuesArray")).is_some() => vec![],
            BoardKind::Boardless => vec![],
            _ => track::tracks(call, &topology, default_site, work)?,
        };
        Ok(Self { kind, default_site, graph, dim, duplicate_coordinates, topology, tracks })
    }

    /// The number of sides of every cell's shape, if the board is one regular tiling.
    pub fn sides_per_cell(&self) -> Option<usize> {
        let first = self.topology.cells.first()?;
        self.graph.is_regular().then_some(first.edges.len())
    }
}

/// The centres of the cells in a row of `length` tiles with `sides` sides, as hands, dice and decks
/// are laid out.
pub(crate) fn strip(sides: usize, length: i32, budget: &Budget) -> Result<Vec<Point>, Error> {
    let work = Work::new(budget);
    let site = SiteType::Cell;
    let graph = match sides {
        6 => generate::strip_of_hexes(1, length, work)?.graph,
        3 => generate::strip_of_triangles(1, length, site, work)?.graph,
        _ => generate::rectangle(1, length, Shape::Rectangle, None, false, site, work)?,
    };
    Ok(graph.faces.iter().map(|face| face.at).collect())
}

/// A board with no edge, standing in for an endless one.
fn boardless(call: &Call, work: Work) -> Result<generate::Generated, Error> {
    let tiling = match call.arg("tiling") {
        Arg::Word(word) => word.name,
        _ => "Square",
    };
    let size = given(call, "dimension").map(|arg| dimension(arg, work)).transpose()?;
    let site = SiteType::Cell;
    Ok(match tiling {
        "Square" => {
            let size = size.unwrap_or(41);
            let graph = generate::rectangle(size, size, Shape::Square, None, false, site, work)?;
            generate::Generated::new(graph, [size, size])
        }
        "Hexagonal" => {
            let size = size.unwrap_or(21);
            generate::Generated::new(generate::hexagon_of_hexes(size, work)?, [size])
        }
        _ => {
            let size = size.unwrap_or(41);
            let graph = generate::triangle_of_triangles(size, site, work)?;
            generate::Generated::new(graph, [size])
        }
    })
}

#[cfg(test)]
mod tests;
