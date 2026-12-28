//! The named parts of a board: corners, sides and the like, and its rows, columns and phases.

use super::measure::property;
use crate::direction::{Direction, Facing};

macro_rules! areas {
    ($($(#[$doc:meta])* $name:ident = $bit:ident,)*) => {
        /// A named part of a board.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Area { $($(#[$doc])* $name),* }

        impl Area {
            /// Every area.
            pub const ALL: &[Self] = &[$(Self::$name),*];

            /// The property that marks its sites.
            pub(crate) fn property(self) -> u64 {
                match self {
                    $(Self::$name => property::$bit),*
                }
            }
        }
    };
}

areas! {
    /// The corners.
    Corners = CORNER,
    /// Corners that point outwards.
    CornersConvex = CORNER_CONVEX,
    /// Corners that point inwards.
    CornersConcave = CORNER_CONCAVE,
    /// Cells with the most sides.
    Major = MAJOR,
    /// Cells with fewer sides.
    Minor = MINOR,
    /// On or touching the outline.
    Outer = OUTER,
    /// On the outline.
    Perimeter = PERIMETER,
    /// Not on the outline.
    Inner = INNER,
    /// Between layers.
    Interlayer = INTERLAYER,
    /// Furthest up.
    Top = TOP,
    /// Furthest down.
    Bottom = BOTTOM,
    /// Furthest left.
    Left = LEFT,
    /// Furthest right.
    Right = RIGHT,
    /// Closest to the middle.
    Centre = CENTRE,
    /// Edges along a row or column.
    Axial = AXIAL,
    /// Level edges.
    Horizontal = HORIZONTAL,
    /// Upright edges.
    Vertical = VERTICAL,
    /// Sloping edges.
    Angled = ANGLED,
    /// Edges rising to the right.
    Slash = SLASH,
    /// Edges falling to the right.
    Slosh = SLOSH,
    /// The north side.
    SideN = SIDE_N,
    /// The east side.
    SideE = SIDE_E,
    /// The south side.
    SideS = SIDE_S,
    /// The west side.
    SideW = SIDE_W,
    /// The north east side.
    SideNE = SIDE_NE,
    /// The south east side.
    SideSE = SIDE_SE,
    /// The south west side.
    SideSW = SIDE_SW,
    /// The north west side.
    SideNW = SIDE_NW,
}

impl Area {
    /// The side of the board facing a compass direction. Only eight of them have one.
    pub fn side(facing: Facing) -> Option<Self> {
        Some(match facing.direction() {
            Direction::N => Self::SideN,
            Direction::E => Self::SideE,
            Direction::S => Self::SideS,
            Direction::W => Self::SideW,
            Direction::NE => Self::SideNE,
            Direction::SE => Self::SideSE,
            Direction::SW => Self::SideSW,
            Direction::NW => Self::SideNW,
            _ => return None,
        })
    }
}

/// A way of dividing a board into numbered lists of sites.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Line {
    /// Rows, counted from the bottom.
    Rows,
    /// Columns, counted from the left.
    Columns,
    /// Layers, counted from the ground. A board with no edge has none.
    Layers,
    /// The colours of a colouring where neighbours differ. There are always six.
    Phases,
}
