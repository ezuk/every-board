//! Boards that have a form of their own, and what that changes about where pieces go.

use ludii_core::board::{Board, BoardKind};
use ludii_core::game::Game;
use ludii_core::play::Place;
use ludii_core::site::SiteType;

use super::{boardless, hounds, lasca, mancala, puzzle, pyramid, rack, snakes, spiral, tables};
use crate::scene::frame::Frame;
use crate::scene::look::{BoardStyle, Look};
use crate::scene::marks::{Decor, line_width};
use crate::scene::piece::{self, Drawings};
use crate::scene::shape::{Path, Pos, Shape};
use crate::scene::{Panel, Sight, Sprite, drawn, solved};

/// How a board is laid out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Form {
    /// Lines or spaces as the graph gives them.
    Plain,
    /// Boxes for numbers with signs between them.
    Boxed,
    /// Pits and stores in a wooden body.
    Mancala,
    /// Two rows of points with a bar between the halves.
    Tables(tables::Points),
    /// A route that winds to the middle.
    Spiral,
    /// Numbered squares with snakes and ladders.
    Snakes,
    /// The peg board of Hounds and Jackals.
    Hounds,
    /// Round places for columns of pieces.
    Lasca,
    /// Balls that are stacked in a pyramid.
    Pyramid,
    /// A standing rack that pieces fall into, seen from the front.
    Rack,
    /// No board at all.
    Boardless,
    /// A tray next to the board.
    Tray {
        /// Whether it is for tiles, whose corners would hide parts of a ring.
        is_square: bool,
    },
}

impl Form {
    pub(crate) fn of(board: &Board, look: &Look) -> Self {
        if board.kind == BoardKind::Boardless {
            return Self::Boardless;
        }
        if board.topology.vertices.iter().any(|vertex| vertex.layer > 0) {
            return Self::Pyramid;
        }
        match look.board.style {
            Some(BoardStyle::Mancala) => Self::Mancala,
            Some(BoardStyle::Backgammon) if tables::fits(board) => {
                Self::Tables(tables::Points::Pointed)
            }
            Some(BoardStyle::Table) if tables::fits(board) => Self::Tables(tables::Points::Rounded),
            Some(BoardStyle::Spiral) => Self::Spiral,
            Some(BoardStyle::SnakesAndLadders) => Self::Snakes,
            Some(BoardStyle::HoundsAndJackals) => Self::Hounds,
            Some(BoardStyle::Connect4) => Self::Rack,
            Some(BoardStyle::Lasca) if board.default_site == SiteType::Vertex => Self::Lasca,
            Some(BoardStyle::Futoshiki) => Self::Boxed,
            None if board.kind == BoardKind::Mancala => Self::Mancala,
            _ => Self::Plain,
        }
    }

    /// Where the sites of the board are.
    pub(crate) fn frame(self, board: &Board, look: &Look) -> Frame {
        let mut frame = Frame::board(board, look);
        match self {
            Self::Mancala => mancala::arrange(board, look, &mut frame),
            Self::Tables(_) => tables::arrange(board, &mut frame),
            Self::Pyramid => pyramid::arrange(board, &mut frame),
            Self::Rack => rack::arrange(board, &mut frame),
            _ => {}
        }
        frame
    }

    /// The board as it is before anything is put on it.
    pub(crate) fn backdrop(
        self,
        game: &Game,
        frame: &Frame,
        look: &Look,
        decor: &Decor,
    ) -> Vec<Shape> {
        let board = &game.equipment.board;
        let mut shapes = match self {
            Self::Boardless => vec![],
            Self::Plain | Self::Boxed | Self::Tray { .. } => {
                return super::draw(game, frame, look, decor);
            }
            Self::Mancala => mancala::draw(frame, look),
            Self::Tables(points) => tables::draw(points, board, look),
            Self::Spiral => spiral::draw(board, frame, look),
            Self::Snakes => snakes::draw(&game.equipment, frame, look),
            Self::Hounds => hounds::draw(frame, look),
            Self::Lasca => lasca::draw(frame, look),
            Self::Pyramid => pyramid::draw(board, frame, look),
            Self::Rack => rack::draw(frame, look),
        };
        shapes.extend(decor.cells(frame, line_width(game, frame) / 2.0));
        shapes
    }

    /// Whether a site is a store at the end of the rows of a mancala board.
    pub(crate) fn is_store(self, frame: &Frame, kind: SiteType, site: i32) -> bool {
        self == Self::Mancala && mancala::is_store(frame, kind, site)
    }

    /// The pieces on one site, or what is drawn in place of them.
    pub(crate) fn pieces(
        self,
        sight: &Sight<'_>,
        drawings: &mut Drawings<'_>,
        frame: &Frame,
        place: Place,
        at: Pos,
    ) -> Vec<Sprite> {
        match self {
            Self::Mancala => mancala::seeds(sight, drawings, frame, place, at),
            Self::Tables(_) => tables::stack(sight, drawings, frame, place, at),
            Self::Pyramid => pyramid::ball(sight, drawings, frame, place, at),
            Self::Rack => rack::column(sight, drawings, frame, place, at),
            Self::Plain | Self::Boxed => solved::mark(sight, drawings, place, at, frame.radius)
                .or_else(|| drawn::mark(sight, drawings, frame, place))
                .unwrap_or_else(|| piece::on_site(sight, drawings, frame, place, at)),
            _ => piece::on_site(sight, drawings, frame, place, at),
        }
    }

    /// Where on a site a mark goes: on the piece that would be taken up, or where one would land.
    pub(crate) fn anchor(
        self,
        sight: &Sight<'_>,
        look: &Look,
        frame: &Frame,
        place: Place,
        at: Pos,
    ) -> Pos {
        match self {
            Self::Tables(_) => tables::top(sight, look, frame, place, at),
            Self::Rack => rack::landing(sight, place.kind, place.site, at, frame.radius),
            _ => at,
        }
    }

    /// Where on a site the mark of the last move goes: on the piece that is outermost.
    pub(crate) fn last(
        self,
        sight: &Sight<'_>,
        look: &Look,
        frame: &Frame,
        place: Place,
        at: Pos,
    ) -> Pos {
        match self {
            Self::Rack => rack::top(sight, place.kind, place.site, at, frame.radius),
            _ => self.anchor(sight, look, frame, place, at),
        }
    }

    /// Marks that belong to the position and lie under the pieces.
    pub(crate) fn under(self, sight: &Sight<'_>, frame: &Frame, look: &Look) -> Vec<Shape> {
        match self {
            Self::Mancala => mancala::owners(sight, frame, look),
            _ => vec![],
        }
    }

    /// The outline of a site for its marks, if it is another than that of the space or point.
    pub(crate) fn outline(self, frame: &Frame, place: Place, at: Pos) -> Option<Path> {
        match self {
            Self::Mancala => Some(mancala::hole(frame, place.kind, place.site, at)),
            Self::Boxed => Some(puzzle::number_box(at, frame.radius)),
            Self::Tray { is_square: true } => {
                let reach = frame.radius * 0.95;
                let corner = at.moved(-reach, -reach);
                Some(Path::rounded(corner, 2.0 * reach, 2.0 * reach, 0.3 * reach))
            }
            Self::Rack | Self::Tray { .. } => Some(Path::circle(at, frame.radius * 0.95)),
            _ => None,
        }
    }

    /// Changes a finished panel. The answer says how its positions relate to those of the frame.
    pub(crate) fn finish(
        self,
        sight: &Sight<'_>,
        frame: &Frame,
        corner: Pos,
        panel: &mut Panel,
    ) -> Option<boardless::Window> {
        (self == Self::Boardless).then(|| boardless::crop(sight, frame, corner, panel))
    }
}
