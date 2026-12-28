//! What each element of a graph is: its place on the outline, its phase and its coordinates.

mod outline;
mod phase;
mod situation;

use super::graph::{Graph, Pivot};
use super::work::Work;
use crate::error::Error;
use crate::site::SiteType;

pub(crate) use outline::perimeters;

/// The bits of [`Element::properties`](super::Element::properties), numbered as in Java.
pub mod property {
    macro_rules! bits {
        ($($(#[$doc:meta])* $name:ident = $bit:literal;)*) => {
            $($(#[$doc])* pub const $name: u64 = 1 << $bit;)*
        };
    }

    bits! {
        /// Not on the outline.
        INNER = 0;
        /// On or touching the outline.
        OUTER = 1;
        /// On the outline.
        PERIMETER = 2;
        /// Closest to the middle.
        CENTRE = 3;
        /// A cell with the most sides.
        MAJOR = 4;
        /// A cell with fewer sides.
        MINOR = 5;
        /// The centre of rotational directions.
        PIVOT = 6;
        /// Between layers.
        INTERLAYER = 7;
        /// A cell with an edge that has no neighbour on one side.
        NULL_NEIGHBOUR = 8;
        /// A corner of the board.
        CORNER = 10;
        /// A corner that points outwards.
        CORNER_CONVEX = 11;
        /// A corner that points inwards.
        CORNER_CONCAVE = 12;
        /// First of the phases, none of which touches itself.
        PHASE_0 = 13;
        /// Furthest left.
        LEFT = 25;
        /// Furthest right.
        RIGHT = 26;
        /// Furthest up.
        TOP = 27;
        /// Furthest down.
        BOTTOM = 28;
        /// An edge along a row or column.
        AXIAL = 30;
        /// A level edge.
        HORIZONTAL = 31;
        /// An upright edge.
        VERTICAL = 32;
        /// A sloping edge.
        ANGLED = 33;
        /// An edge rising to the right.
        SLASH = 34;
        /// An edge falling to the right.
        SLOSH = 35;
        /// On the north side.
        SIDE_N = 40;
        /// On the east side.
        SIDE_E = 41;
        /// On the south side.
        SIDE_S = 42;
        /// On the west side.
        SIDE_W = 43;
        /// On the north east side.
        SIDE_NE = 44;
        /// On the south east side.
        SIDE_SE = 45;
        /// On the south west side.
        SIDE_SW = 46;
        /// On the north west side.
        SIDE_NW = 47;
    }
}

/// One value of a kind for every element, by element kind and number.
pub(crate) type PerElement<T> = [Vec<T>; 3];

/// Where an element falls in the grid of rows, columns and layers.
#[derive(Clone, Debug, Default)]
pub(crate) struct Situation {
    pub(crate) row: i32,
    pub(crate) column: i32,
    pub(crate) layer: i32,
    pub(crate) label: String,
}

/// Everything measured on a graph.
pub(crate) struct Measures {
    pub(crate) properties: PerElement<u64>,
    pub(crate) situations: PerElement<Situation>,
    /// Whether two elements of a kind ended up with one label.
    pub(crate) duplicate_coordinates: [bool; 3],
}

pub(crate) fn measure(graph: &Graph, work: Work) -> Result<Measures, Error> {
    work.charge(graph.size())?;
    let mut properties: PerElement<u64> = SiteType::ALL.map(|kind| vec![0; graph.count(kind)]);
    let [vertices, ..] = &mut properties;
    for vertex in &graph.vertices {
        if let Some(Pivot::Vertex(pivot)) = vertex.pivot {
            vertices[pivot] |= property::PIVOT;
        }
    }
    outline::measure(graph, &mut properties, work)?;
    phase::measure(graph, &mut properties, work)?;
    let (situations, duplicate_coordinates) = situation::measure(graph, work)?;
    situation::centre(graph, &mut properties, work)?;
    Ok(Measures { properties, situations, duplicate_coordinates })
}

/// Which of `count` equal arcs an angle falls in, counting anticlockwise from due east.
pub(crate) fn discrete_direction(angle: f64, count: u32) -> u32 {
    use std::f64::consts::PI;
    let arc = 2.0 * PI / f64::from(count);
    let mut angle = angle;
    while angle < 0.0 {
        angle += 2.0 * PI;
    }
    while angle > 2.0 * PI {
        angle -= 2.0 * PI;
    }
    (((angle + arc / 2.0) / arc) as u32 + count) % count
}
