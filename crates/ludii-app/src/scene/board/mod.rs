//! Boards without pieces, and the trays next to them. Each file draws one family of styles.

mod boardless;
mod form;
mod geometry;
mod goal;
mod graph;
mod grid;
mod ground;
mod hounds;
mod lasca;
mod mancala;
mod pen;
mod puzzle;
mod pyramid;
mod rack;
mod snakes;
mod spiral;
mod surakarta;
mod tables;
mod tray;
mod wood;

use ludii_core::board::BoardKind;
use ludii_core::game::Game;
use ludii_core::site::SiteType;

use super::frame::Frame;
use super::look::{BoardStyle, Look};
use super::marks::Decor;
use super::seen::is_puzzle;
use super::shape::Shape;
pub(crate) use boardless::Window;
pub(crate) use form::Form;
use pen::Surface;
pub(crate) use puzzle::clue;
pub(crate) use tray::{below, draw as tray, places, rows};

/// The board as it is before anything is put on it, unless it has a form of its own.
fn draw(game: &Game, frame: &Frame, look: &Look, decor: &Decor) -> Vec<Shape> {
    let board = &game.equipment.board;
    if board.kind == BoardKind::Boardless || look.board.hidden() {
        return vec![];
    }
    let surface = Surface { game, board, frame, look, decor };
    let style = look.board.style.unwrap_or_else(|| usual(game));
    let mut shapes = vec![];
    if on_paper(game, style) {
        shapes.extend(surface.sheet());
    }
    shapes.extend(ground::draw(&surface, false));
    shapes.extend(match style {
        BoardStyle::Tafl
        | BoardStyle::Go
        | BoardStyle::Shogi
        | BoardStyle::Xiangqi
        | BoardStyle::Janggi => wood::draw(&surface, style),
        BoardStyle::Surakarta => surakarta::draw(&surface),
        BoardStyle::Chess => grid::chess(&surface),
        BoardStyle::ConnectiveGoal => goal::draw(&surface),
        BoardStyle::Graph | BoardStyle::PenAndPaper => {
            let mut shapes = graph::draw(&surface, style == BoardStyle::Graph);
            shapes.extend(puzzle::clues_of(&surface));
            shapes
        }
        BoardStyle::Puzzle
        | BoardStyle::Sudoku
        | BoardStyle::Kakuro
        | BoardStyle::Futoshiki
        | BoardStyle::Hashi
        | BoardStyle::UltimateTicTacToe => puzzle::draw(&surface, style),
        _ => grid::plain(&surface),
    });
    shapes.extend(decor.cells(frame, surface.thin() / 2.0));
    shapes.extend(ground::draw(&surface, true));
    shapes
}

/// Whether a board is drawn on a sheet of paper as large as its lines. The other styles bring what
/// they lie on themselves, or are made of spaces.
fn on_paper(game: &Game, style: BoardStyle) -> bool {
    match style {
        BoardStyle::Tafl
        | BoardStyle::Go
        | BoardStyle::Shogi
        | BoardStyle::Xiangqi
        | BoardStyle::Janggi
        | BoardStyle::Surakarta => false,
        BoardStyle::Graph | BoardStyle::PenAndPaper | BoardStyle::Futoshiki | BoardStyle::Hashi => {
            true
        }
        _ => game.equipment.board.default_site != SiteType::Cell,
    }
}

/// The style of a board whose author names none.
fn usual(game: &Game) -> BoardStyle {
    if is_puzzle(game) {
        BoardStyle::Puzzle
    } else if game.equipment.board.default_site == SiteType::Cell {
        BoardStyle::Board
    } else {
        BoardStyle::Graph
    }
}
