//! Directions on a board, and turning from one to another.

/// Defines the directions and their names in the language.
macro_rules! directions {
    ($($name:ident),* $(,)?) => {
        /// A direction, or a whole family of directions, in the order of the language.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        #[expect(missing_docs, reason = "the names are those of the language")]
        pub enum Direction { $($name),* }

        impl Direction {
            /// Every direction, in order.
            pub const EVERY: &[Self] = &[$(Self::$name),*];

            /// Its name in the language.
            pub fn name(self) -> &'static str {
                match self {
                    $(Self::$name => stringify!($name)),*
                }
            }

            /// Finds a direction by its name in the language.
            pub fn from_name(name: &str) -> Option<Self> {
                Self::EVERY.iter().copied().find(|direction| direction.name() == name)
            }
        }
    };
}

directions! {
    All, Angled, Adjacent, Axial, Orthogonal, Diagonal, OffDiagonal, SameLayer, Upward, Downward,
    Rotational, Base, Support, N, E, S, W, NE, SE, NW, SW, NNW, WNW, WSW, SSW, SSE, ESE, ENE, NNE,
    CW, CCW, In, Out, U, UN, UNE, UE, USE, US, USW, UW, UNW, D, DN, DNE, DE, DSE, DS, DSW, DW, DNW,
}

use Direction::{
    CCW, CW, D, DE, DN, DNE, DNW, DS, DSE, DSW, DW, E, ENE, ESE, In, N, NE, NNE, NNW, NW, Out, S,
    SE, SSE, SSW, SW, U, UE, UN, UNE, UNW, US, USE, USW, UW, W, WNW, WSW,
};

impl Direction {
    /// Its place in a set that is kept as bits.
    pub(crate) fn bit(self) -> u64 {
        1 << self as u32
    }
}

/// The directions of the compass, clockwise from north.
pub(crate) const COMPASS: [Direction; 16] =
    [N, NNE, NE, ENE, E, ESE, SE, SSE, S, SSW, SW, WSW, W, WNW, NW, NNW];

/// The directions of a round board, each with what is to its left, to its right and behind it.
const ROUND: [[Direction; 4]; 4] =
    [[Out, CCW, CW, In], [CW, In, In, CCW], [In, CW, CCW, Out], [CCW, Out, Out, CW]];

/// The directions down and up, clockwise, after the one that goes straight down or up.
const SPACE: [[Direction; 9]; 2] =
    [[D, DN, DNE, DE, DSE, DS, DSW, DW, DNW], [U, UN, UNE, UE, USE, US, USW, UW, UNW]];

/// One particular direction that a piece can face.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Facing(Direction);

/// Where a direction belongs.
enum Family {
    Compass(usize),
    Round(usize),
    /// Down or up, and which of the nine.
    Space(usize, usize),
}

impl Facing {
    /// North, which pieces face unless something else is said.
    pub const NORTH: Self = Self(N);

    /// The direction as something to face, unless it stands for several.
    pub fn new(direction: Direction) -> Option<Self> {
        (direction >= N).then_some(Self(direction))
    }

    /// The direction to look up on a board. Java takes the last one for its neighbour.
    pub fn direction(self) -> Direction {
        if self.0 == DNW { DSW } else { self.0 }
    }

    fn family(self) -> Family {
        let find = |list: &[Direction]| list.iter().position(|&direction| direction == self.0);
        if let Some(index) = find(&COMPASS) {
            Family::Compass(index)
        } else if let Some(index) = ROUND.iter().position(|row| row[0] == self.0) {
            Family::Round(index)
        } else {
            let half = usize::from(self.0 < D);
            Family::Space(half, find(&SPACE[half]).unwrap_or(0))
        }
    }

    /// Its number within its family, which is how Java orders the directions of a board.
    pub(crate) fn index(self) -> usize {
        match self.family() {
            Family::Compass(index) | Family::Round(index) => index,
            Family::Space(half, index) => half * 9 + index,
        }
    }

    /// Turns over the compass by so many sixteenths, or to an entry of the table for round boards.
    fn turn(self, sixteenths: usize, round: usize) -> Self {
        Self(match self.family() {
            Family::Compass(index) => COMPASS[(index + sixteenths) % 16],
            Family::Round(index) => ROUND[index][round],
            // Straight down and up have nothing beside them.
            Family::Space(half, 0) => SPACE[half][0],
            Family::Space(half, index) => {
                let steps = if round == 1 { 7 } else { 1 };
                SPACE[half][(index - 1 + steps) % 8 + 1]
            }
        })
    }

    /// The nearest direction clockwise.
    pub fn right(self) -> Self {
        self.turn(1, 2)
    }

    /// The nearest direction anticlockwise.
    pub fn left(self) -> Self {
        self.turn(15, 1)
    }

    /// A quarter turn clockwise.
    pub fn rightward(self) -> Self {
        self.turn(4, 2)
    }

    /// A quarter turn anticlockwise.
    pub fn leftward(self) -> Self {
        self.turn(12, 1)
    }

    /// The way back.
    pub fn opposite(self) -> Self {
        match self.family() {
            Family::Space(half, 0) => Self(SPACE[1 - half][0]),
            Family::Space(half, index) => Self(SPACE[1 - half][(index + 3) % 8 + 1]),
            _ => self.turn(8, 3),
        }
    }
}

/// Defines the relative directions and their names in the language.
macro_rules! relative {
    ($($name:ident),* $(,)?) => {
        /// A direction as seen from the way that a piece faces.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[expect(missing_docs, reason = "the names are those of the language")]
        pub enum Relative { $($name),* }

        impl Relative {
            /// Finds a relative direction by its name in the language.
            pub fn from_name(name: &str) -> Option<Self> {
                match name {
                    $(stringify!($name) => Some(Self::$name),)*
                    _ => None,
                }
            }
        }
    };
}

relative! {
    Forward, Backward, Rightward, Leftward, Forwards, Backwards, Rightwards, Leftwards,
    FL, FLL, FLLL, BL, BLL, BLLL, FR, FRR, FRRR, BR, BRR, BRRR, SameDirection, OppositeDirection,
}

/// The most turns that can lead somewhere new.
const TURNS: usize = 18;

/// A few directions, kept without setting memory aside.
#[derive(Clone, Copy, Debug)]
pub struct Facings {
    all: [Facing; TURNS],
    count: usize,
}

impl Facings {
    fn of(facings: impl IntoIterator<Item = Facing>) -> Self {
        let mut these = Self { all: [Facing::NORTH; TURNS], count: 0 };
        for (place, facing) in these.all.iter_mut().zip(facings) {
            *place = facing;
            these.count += 1;
        }
        these
    }
}

impl std::ops::Deref for Facings {
    type Target = [Facing];

    fn deref(&self) -> &[Facing] {
        &self.all[..self.count]
    }
}

impl Relative {
    /// The directions that a board has, as seen by a piece that faces `ahead`.
    ///
    /// Gives nothing when turning on and on never ends. The last two depend on a move, so they have
    /// no directions of their own.
    pub fn from(self, ahead: Facing, on_board: &[Facing]) -> Option<Facings> {
        let known = |facing: &Facing| on_board.contains(facing);
        let one = |facing: Facing| Some(Facings::of(Some(facing).filter(known)));
        let between = |first: Facing, turn: fn(Facing) -> Facing, end: Facing| {
            let all = std::iter::successors(Some(first), |&facing| Some(turn(facing)));
            let all = all.take(TURNS).take_while(|&facing| facing != end);
            (all.clone().count() < TURNS).then(|| Facings::of(all.filter(known)))
        };
        let nearest = |from: Facing, turn: fn(Facing) -> Facing| {
            let all = std::iter::successors(Some(turn(from)), |&facing| Some(turn(facing)));
            all.take(TURNS).find(known).map(|facing| Facings::of(Some(facing)))
        };
        let around =
            |middle: Facing| between(middle.leftward().right(), Facing::right, middle.rightward());
        let behind = ahead.opposite();
        match self {
            Self::Forward => one(ahead),
            Self::Backward => one(behind),
            Self::Rightward => one(ahead.rightward()),
            Self::Leftward => one(ahead.leftward()),
            Self::Forwards => around(ahead),
            Self::Backwards => around(behind),
            Self::Rightwards => between(ahead.right(), Facing::right, behind),
            Self::Leftwards => between(ahead.left(), Facing::left, behind),
            Self::FL | Self::FLL | Self::FLLL => nearest(ahead, Facing::left),
            Self::FR | Self::FRR | Self::FRRR => nearest(ahead, Facing::right),
            Self::BL | Self::BLL | Self::BLLL => nearest(behind, Facing::left),
            Self::BR | Self::BRR | Self::BRRR => nearest(behind, Facing::right),
            Self::SameDirection | Self::OppositeDirection => Some(Facings::of(None)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::language::table;

    fn facing(names: &str) -> Vec<Facing> {
        let direction = |name| Direction::from_name(name).and_then(Facing::new).expect("a facing");
        names.split_whitespace().map(direction).collect()
    }

    fn seen(relative: Relative, ahead: &str, on_board: &str) -> Option<Vec<Facing>> {
        relative.from(facing(ahead)[0], &facing(on_board)).map(|found| found.to_vec())
    }

    #[test]
    fn has_the_words_of_the_language() {
        let words = table().words_of("game.util.directions.AbsoluteDirection");
        let mut known: Vec<_> = words.iter().filter_map(|w| Direction::from_name(w)).collect();
        known.sort_unstable();
        assert_eq!(known, Direction::EVERY);
        for word in table().words_of("game.util.directions.RelativeDirection") {
            assert!(Relative::from_name(word).is_some(), "{word}");
        }
    }

    #[test]
    fn turns_within_each_family() {
        for &direction in Direction::EVERY {
            let Some(facing) = Facing::new(direction) else { continue };
            assert_eq!(facing.opposite().opposite(), facing);
            if !ROUND.iter().any(|row| row[0] == direction) {
                assert_eq!(facing.left().right(), facing);
            }
        }
        let turned = |name: &str| {
            let from = facing(name)[0];
            [from.left(), from.right(), from.leftward(), from.rightward(), from.opposite()]
        };
        assert_eq!(turned("N").to_vec(), facing("NNW NNE W E S"));
        assert_eq!(turned("Out").to_vec(), facing("CCW CW CCW CW In"));
        assert_eq!(turned("CW").to_vec(), facing("In In In In CCW"));
        assert_eq!(turned("UN").to_vec(), facing("UNW UNE UNW UNE DS"));
        assert_eq!(turned("D").to_vec(), facing("D D D D U"));
        assert_eq!(facing("DNW")[0].opposite(), facing("USE")[0]);
        assert_eq!(facing("DNW")[0].direction(), DSW);
    }

    #[test]
    fn sees_a_board_from_where_a_piece_faces() {
        let eight = "N NE E SE S SW W NW";
        assert_eq!(seen(Relative::Forward, "N", eight), Some(facing("N")));
        assert_eq!(seen(Relative::Forward, "NNE", eight), Some(vec![]));
        assert_eq!(seen(Relative::Forwards, "N", eight), Some(facing("NW N NE")));
        assert_eq!(seen(Relative::Backwards, "N", eight), Some(facing("SE S SW")));
        assert_eq!(seen(Relative::Rightwards, "N", eight), Some(facing("NE E SE")));
        assert_eq!(seen(Relative::Leftwards, "N", eight), Some(facing("NW W SW")));
        assert_eq!(seen(Relative::FR, "S", eight), Some(facing("SW")));
        assert_eq!(seen(Relative::BL, "N", eight), Some(facing("SE")));
        assert_eq!(seen(Relative::FLL, "N", "N E S W"), Some(facing("W")));
    }

    #[test]
    fn stops_turning_when_there_is_nothing_to_find() {
        assert_eq!(seen(Relative::FL, "N", "Out In"), None);
        assert_eq!(seen(Relative::Leftwards, "Out", "Out In CW CCW"), None);
        assert_eq!(seen(Relative::Rightwards, "UN", "UN"), None);
        assert_eq!(seen(Relative::Forwards, "UN", "UN"), Some(facing("UN")));
    }
}
