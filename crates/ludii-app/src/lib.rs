//! Sessions, saves and scenes shared by the website and the iPhone app.
//!
//! An app loads a game with [`load()`], plays it through a [`Session`] and paints the [`View`] that
//! every command returns. It never needs to know a rule.
//!
//! A program without a screen can play the game itself:
//!
//! ```
//! use ludii_app::chance::Dice;
//! use ludii_app::load::{Origin, load};
//! use ludii_core::budget::Budget;
//! use ludii_core::text::{Library, Selection, Source};
//!
//! let text = r#"(game "Placing" (players 2)
//!     (equipment {(board (square 3)) (piece "Disc" Each)})
//!     (rules (play (move Add (to (sites Empty)))) (end (if (is Full) (result Mover Win)))))"#;
//! let source = Source { name: "Placing.lud", text };
//! let origin = Origin::Pack("Placing".into());
//! let mut dice = Dice::new([7; 32]);
//! let budget = Budget::unlimited();
//!
//! let library = Library::new();
//! let loaded = load(origin, source, Selection::default(), &library, dice.split(), &budget)?;
//! let mut trial = loaded.game.start(&mut dice, &budget)?;
//! while !trial.is_over() {
//!     assert!(!trial.legal().is_empty());
//!     loaded.game.apply(&mut trial, 0, &mut dice, &budget)?;
//! }
//! assert_eq!(trial.standing().winners, [1]);
//! # Ok::<(), ludii_core::error::Error>(())
//! ```
//!
//! [`View`]: session::View

pub mod about;
pub mod chance;
pub mod engine;
pub mod load;
pub mod pack;
pub mod picker;
pub mod scene;
pub mod session;
#[cfg(feature = "testing")]
pub mod testing;
mod tutor;
pub mod words;

pub use load::{Loaded, load};
pub use session::Session;
