//! Building by hand: panels of lumber that lock into one another as floors, walls and
//! ramps, and which of them stand.
//!
//! A structure lies on a grid of its own, which begins where its first panel was put up.
//! What a panel rests on follows from the corners it shares: with the ground, or with a
//! panel that stands. Nothing here knows the world: whoever runs it says how high the
//! ground is, and where the grid lies.

mod piece;
mod structure;

pub use piece::{CELL_M, KINDS, Lies, PANEL_KG, PANEL_THICK_M, Piece, PieceKind, STEP_M, aimed_at};
pub use structure::{CarpentryRules, Unfit, fits, standing};
