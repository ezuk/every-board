//! Places on a board or in a hand.

/// The number that rules use for "no place" and "no value".
pub const OFF: i32 = -1;

/// What kind of place a site number refers to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SiteType {
    /// A point where lines meet.
    Vertex,
    /// A line between two points.
    Edge,
    /// A space enclosed by lines.
    #[default]
    Cell,
}

impl SiteType {
    /// All kinds, in the order Java lists them.
    pub const ALL: [Self; 3] = [Self::Vertex, Self::Edge, Self::Cell];

    /// Its place in [`ALL`](Self::ALL).
    pub fn index(self) -> usize {
        self as usize
    }

    /// The word for it in the language.
    pub fn name(self) -> &'static str {
        match self {
            Self::Vertex => "Vertex",
            Self::Edge => "Edge",
            Self::Cell => "Cell",
        }
    }

    /// Finds a kind by its word in the language.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.name() == name)
    }
}
