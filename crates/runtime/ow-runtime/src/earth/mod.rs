//! The Earth viewer: streamed terrain, buildings, roads and trees, place
//! names, a free camera from orbit to street level, a map view, and the sun
//! and sky for a moment in time.
//!
//! Everything here works through ports. Tiles come from the geodata port,
//! pictures are decoded by the codec port and the result is drawn through the
//! render port, so the same code runs on a desktop, in a browser and in tests
//! with null adapters.

mod aim;
mod air_show;
mod airliners;
mod almanac;
mod atlas;
mod bathers;
mod bay;
mod beacons;
mod blown;
mod bolts;
mod builder_layer;
#[cfg(test)]
pub(crate) use builder_layer::builder_words;
mod built;
mod burials;
mod camera;
mod characters;
mod city_lights;
mod clear_view;
mod climb_help;
mod clouds;
mod cranes;
mod crawlers;
mod cross;
mod curtains;
mod deep;
mod docks;
mod drains;
mod drive_help;
mod drives;
mod dust;
mod eelgrass;
mod escalators;
mod explore;
mod falling;
mod file_check;
mod finder;
mod fireball;
mod flags;
mod flames;
mod flora;
mod flyway;
mod footing;
mod friends;
mod garlands;
mod globe_clouds;
mod glow;
mod grills;
mod grunion;
mod guide;
mod hailstones;
mod headlights;
mod hearing;
mod heavens;
mod hidden;
mod hints;
mod holidays;
mod hoses;
mod inspect_layer;
mod kelp;
mod kerb_bins;
mod kites;
mod labels;
mod lamps;
mod landmarks;
mod lawn;
mod litter;
mod low_deck;
mod maker_layer;
mod marks;
mod materials;
mod outlines;
mod perchers;
mod photo;
mod pigeons;
mod pins;
mod plans;
mod puddles;
mod rain;
mod rainbow;
mod ribbons;
mod rides;
mod rim;
mod rips;
mod roam;
mod run_layer;
mod runoff;
mod scope;
mod seabed;
mod seek;
mod shade;

mod shoals;
mod signals;
mod skin_files;
mod skins;
mod skirting;
mod sky;
mod small;
mod sparks;
mod split_mesh;
mod spouts;
mod sprinklers;
mod squirrels;
mod standing;
mod studio;
mod surprises;
mod survey;
mod swash;
mod swimmers;
mod terrain;
mod tide_pools;
mod tiles;
mod to_do_map;
mod tour;
mod towers;
mod trodden;
mod viewer;
mod voyages;
mod waders;
mod wakes;
mod waterspouts;
mod welcome;
mod wheels;
mod whirls;
mod wisps;
mod wrack;

/// The name of the state every tileset has: the world as surveyed. Other
/// states, such as a scenario's aftermath, hold only the layers that differ
/// and fall back to this one for the rest.
pub const BASE_STATE: &str = "base";

pub use air_show::ShowSite;
#[cfg(test)]
pub(crate) use almanac::almanac_lines;
pub use atlas::AtlasLayer;
pub use built::{BUILT_LAYER, BuiltLayer};
pub(crate) use built::{put_cleared, read_cleared, street_things, town_errand, wares_of};
pub use camera::{CameraPose, FlyCamera};
pub use clouds::CloudLayer;
pub use eelgrass::EelgrassBed;
pub use file_check::{FilesSeen, look_into_files};
pub use flora::{FloraLayer, FloraStats};
pub(crate) use globe_clouds::cloud_strip;
pub(crate) use guide::streets_to;
pub use guide::{By, Guide, ShopSign, flat_distance_m, plan};
pub use heavens::HeavensStats;
pub use labels::{MAX_LABELS, place_labels, place_names, place_signs, project, visible_distance_m};
pub use landmarks::{LandmarkLayer, Moment};
pub use pins::{Pinned, Pins};
pub use rain::RainLayer;
pub use rides::{Lines, Ride, Takes};
pub use seek::PlaceSort;
pub use sky::SkyLayer;
#[cfg(test)]
pub(crate) use survey::survey_lines;
pub(crate) use terrain::ground_errand;
pub use terrain::{TerrainLayer, TerrainStats};
pub use tiles::{LayerStats, TileInbox};
pub use tour::{Tour, TourStop};
pub use viewer::{EarthViewer, EarthViewerConfig};
pub use welcome::{District, Newcomers, Outing, OutingKind};
pub use wheels::WheelLayer;
pub(crate) use wisps::wisps_picture;
