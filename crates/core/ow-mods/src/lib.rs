//! Mods: what people add to the world without changing its code.
//!
//! A mod is one text file, and beside it any models, pictures and sounds it
//! names. It says what it is and what it needs, and then
//! holds any of these:
//!
//! - rules, which change how the world behaves;
//! - items, in the format of the framework's own;
//! - models made of simple solids, read from files or taken from the [`kit`], the places
//!   they stand at, and what is heard there;
//! - people who stand about, and what they say;
//! - characters that players can choose to look like;
//! - happenings of its own, and panels to choose from;
//! - missions, which may follow from each other and from those the world has;
//! - models it borrows from another mod, and what it changes of one;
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
//! A mod that holds nothing but models, places and people is a place that somebody can lay
//! out while playing: that is what a [`Layout`] is for.
//!
//! Mods come from strangers. Everything in one is held to limits as it is
//! read, and a mod that breaks any is refused whole, with the line it is on.

mod bundle;
mod change;
mod digest;
mod event;
mod files;
mod items;
mod kit;
mod layout;
mod lines;
mod map;
mod mission;
mod parse;
mod permission;
mod rules;
mod set;
mod things;
mod words;

pub use bundle::{Bundle, BundleError, MOST_BUNDLE_BYTES};
pub use change::{Borrow, Change, Named};
pub use digest::FileDigest;
pub use event::{
    Event, LONGEST_PANEL_LINE, MOST_BUTTONS, MOST_EVENTS, MOST_PANEL_TEXTS, MOST_PANELS, Panel,
};
pub use files::{
    FileKind, FileNote, Files, MOST_FILE_BYTES, MOST_FILES, MOST_MOD_FILE_BYTES,
    MOST_WORLD_FILE_BYTES,
};
pub use items::MOST_ITEMS;
pub use kit::{KitGroup, KitModel, KitTheme, kit, kit_model};
pub use layout::{Content, Layout, LayoutError, Put, rounded_deg};
pub use lines::{LINES, LineForm, LineGroup, OTHER_BLOCKS};
pub use map::{MOST_ADDED, MOST_TAKEN};
pub use mission::MOST_MISSIONS;
pub use parse::{
    INTERFACE_VERSION, LONGEST_SCRIPT, LONGEST_TITLE, MOST_BYTES, Mod, ModError, Need, Version,
    fit_to_show,
};
pub use permission::Permission;
pub use rules::{MOST_TIMES, allowed_rules, may_be};
pub use set::{MOST_MODS, arrange, conflicts};
pub use things::{
    Character, Does, HEARD_M, LONGEST_LINE, MOST_CHARACTERS, MOST_LINES, MOST_MODELS, MOST_PEOPLE,
    MOST_PIECES, MOST_PLACE_SOUNDS, MOST_PLACES, MOST_SKINS, MOST_STANDING, MOST_THINGS_BYTES,
    Model, Offer, Person, Place, PlaceSound, RAISED_M, SIZED, Shows, Skin, Things,
};
