//! The names Java gives to tilings and board outlines.

macro_rules! named {
    ($(#[$doc:meta])* $name:ident { $($variant:ident),* $(,)? }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        #[allow(missing_docs, non_camel_case_types, reason = "these are Java's names")]
        pub enum $name { $($variant),* }

        impl $name {
            /// Java's name for it.
            pub fn name(self) -> &'static str {
                match self {
                    $(Self::$variant => stringify!($variant)),*
                }
            }
        }
    };
}

named!(
    /// The tiling an element or graph was made from.
    Basis {
        NoBasis,
        Triangular,
        Square,
        Hexagonal,
        T33336,
        T33344,
        T33434,
        T3464,
        T3636,
        T4612,
        T488,
        T31212,
        T333333_33434,
        SquarePyramidal,
        Concentric,
        Spiral,
        Dual,
        Brick,
        Mesh,
        Celtic,
        QuadHex,
    }
);

named!(
    /// The outline of an element or graph.
    Shape {
        NoShape,
        Custom,
        Square,
        Rectangle,
        Triangle,
        Hexagon,
        Diamond,
        Prism,
        Quadrilateral,
        Rhombus,
        Spiral,
        Wedge,
        Star,
        Limping,
        Regular,
        Polygon,
    }
);
