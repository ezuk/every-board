//! Checks a game file for its author, who may be a person or a language model.
//!
//! It answers these questions, in the order in which an author needs them:
//!
//! 1. Does it read? [`reading`] finds every mistake that can be found in one go.
//! 2. What does it mean? [`meaning`] sums up the players, the board, the pieces and the opening.
//! 3. How does it play? [`games`] plays it many times, and [`coverage`] lists the rules that never
//!    came into effect.
//!    [`puzzle`] looks for the solutions of a puzzle instead.
//! 4. Is it the game that was meant? [`scenario`] tries positions and moves that the author wrote down.
//! 5. Do two files play the same game? [`compare`] plays them side by side.
//! 6. How does it look? [`picture`] draws a position.
//!
//! [`command`] ties them together for the command lines of the native tool and of the Node package.

pub mod command;
pub mod compare;
pub mod coverage;
pub mod forms;
pub mod games;
pub mod meaning;
pub mod names;
pub mod picture;
pub mod playing;
pub mod position;
pub mod puzzle;
mod raster;
pub mod reading;
pub mod scenario;
mod synonyms;
