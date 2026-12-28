//! The words shared by every kind of storage: site types, field values and changes to them.

pub use crate::site::SiteType;

/// The site types in the order that storage keeps their layers.
pub(crate) const LAYERS: [SiteType; 3] = [SiteType::Cell, SiteType::Vertex, SiteType::Edge];

impl SiteType {
    /// The place of its layer in [`LAYERS`].
    pub(crate) fn layer(self) -> usize {
        match self {
            Self::Cell => 0,
            Self::Vertex => 1,
            Self::Edge => 2,
        }
    }
}

/// One of the things remembered about a piece on a site.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Field {
    What,
    Who,
    State,
    Rotation,
    Value,
}

impl Field {
    pub(crate) const ALL: [Field; 5] =
        [Field::What, Field::Who, Field::State, Field::Rotation, Field::Value];
}

/// Something that can be kept secret from a player.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Secret {
    /// The whole site.
    All,
    /// Which piece it is.
    What,
    /// Whose it is.
    Who,
    /// Its local state.
    State,
    /// How many there are.
    Count,
    /// Its rotation.
    Rotation,
    /// Its value.
    Value,
}

impl Secret {
    /// Every kind of secret.
    pub const ALL: [Secret; 7] = [
        Secret::All,
        Secret::What,
        Secret::Who,
        Secret::State,
        Secret::Count,
        Secret::Rotation,
        Secret::Value,
    ];
}

/// New values for some fields of a site. A field set to -1 is left as it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Change {
    /// Owner of the piece.
    pub who: i32,
    /// Component number of the piece.
    pub what: i32,
    /// Number of pieces.
    pub count: i32,
    /// Local state.
    pub state: i32,
    /// Rotation.
    pub rotation: i32,
    /// Piece value.
    pub value: i32,
}

impl Change {
    /// Changes nothing. Name the fields to change and take the rest from here.
    pub const KEEP: Change =
        Change { who: -1, what: -1, count: -1, state: -1, rotation: -1, value: -1 };

    /// Writes zero to every field.
    pub const CLEAR: Change = Change { who: 0, what: 0, count: 0, state: 0, rotation: 0, value: 0 };
}

/// A piece to put on a stack.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Piece {
    /// Component number.
    pub what: i32,
    /// Owner.
    pub who: i32,
    /// Local state.
    pub state: i32,
    /// Rotation.
    pub rotation: i32,
    /// Piece value.
    pub value: i32,
}

impl Piece {
    pub(crate) fn get(self, field: Field) -> i32 {
        match field {
            Field::What => self.what,
            Field::Who => self.who,
            Field::State => self.state,
            Field::Rotation => self.rotation,
            Field::Value => self.value,
        }
    }
}

/// The largest value each field can hold. Zero means the field is not stored.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Limits {
    pub(crate) what: i32,
    pub(crate) who: i32,
    pub(crate) count: i32,
    pub(crate) state: i32,
    pub(crate) rotation: i32,
    pub(crate) value: i32,
}

impl Limits {
    pub(crate) fn of(self, field: Field) -> i32 {
        match field {
            Field::What => self.what,
            Field::Who => self.who,
            Field::State => self.state,
            Field::Rotation => self.rotation,
            Field::Value => self.value,
        }
    }
}
