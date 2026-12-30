//! Mods: what people add to the world without changing its code.
//!
//! A mod is one text file, and beside it any models, pictures and sounds it
//! names. It says what it is and what it needs, and then
//! holds any of these:
//!
//! - rules, which change how the world behaves;
//! - items, in the format of the framework's own;
//! - models made of simple solids or read from files, the places they stand at,
//!   and what is heard there;
//! - a script, which is called as things happen and may do no more than the
//!   file says it does.
//!
//! ```text
//! mod kite-stand
//! title Kite stand
//! version 1.0
//! for 1
//! may players
//! items
//! item kite
//! name Kite
//! mass 0.4
//! price 25
//! end items
//! model stand
//! piece box 0 0.5 0 2 1 1 0.8 0.3 0.2
//! end model
//! place stand stand 34.0101 -118.4965 230
//! use stand 3 take a kite
//! script
//! fn used(place) {
//!     give("kite");
//! }
//! end script
//! ```
//!
//! Mods come from strangers. Everything in one is held to limits as it is
//! read, and a mod that breaks any is refused whole, with the line it is on.

mod digest;
mod files;
mod items;
mod parse;
mod permission;
mod rules;
mod set;
mod things;
mod words;

pub use digest::FileDigest;
pub use files::{
    FileKind, FileNote, Files, MOST_FILE_BYTES, MOST_FILES, MOST_MOD_FILE_BYTES,
    MOST_WORLD_FILE_BYTES,
};
pub use items::MOST_ITEMS;
pub use parse::{
    INTERFACE_VERSION, LONGEST_SCRIPT, MOST_BYTES, Mod, ModError, Need, Version, fit_to_show,
};
pub use permission::Permission;
pub use rules::{MOST_TIMES, allowed_rules};
pub use set::{MOST_MODS, arrange, conflicts};
pub use things::{
    HEARD_M, MOST_MODELS, MOST_PIECES, MOST_PLACE_SOUNDS, MOST_PLACES, MOST_SKINS, MOST_STANDING,
    MOST_THINGS_BYTES, Model, Offer, Place, PlaceSound, Shows, Skin, Things,
};
