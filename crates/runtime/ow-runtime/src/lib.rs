//! The runtime: the core wired to a set of adapters.
//!
//! An app builds a [`ServerPorts`] and a [`ClientPorts`] from whichever
//! adapters it wants, hands them to a [`Simulation`], and gives that to a host
//! to call once per frame. The simulation always runs as a [`Server`] half
//! that owns the world and a [`Client`] half that draws it. The two talk only
//! through the network port, so single player, a dedicated server and a remote
//! client are the same code with different adapters.

mod again;
mod airliners;
mod apart;
mod beasts;
mod bike_mesh;
mod bin_mesh;
mod blocks;
mod body;
mod breaker_mesh;
mod bridge_piece_mesh;
mod bus_sign;
mod car_carrier_mesh;
mod car_loads;
mod car_mesh;
mod carried;
mod challenges;
mod chess_mesh;
mod cleaners_mesh;
mod client;
mod cone_mesh;
mod dates;
mod deeds;
mod dents;
mod devices;
mod dirt_bike_mesh;
mod doable;
mod drain_mesh;
pub mod earth;
mod errands;
mod fairground;
mod film_set_mesh;
mod fire_engine_mesh;
mod fireworks;
mod first_steps;
mod garbage_truck_mesh;
mod garland_mesh;
mod golf_cart_mesh;
mod groups;
mod guises;
mod handbook;
mod health;
mod heavy_helicopter_mesh;
mod helicopter_mesh;
mod horse_mesh;
mod ice_cream_truck_mesh;
mod inspect;
mod jet_mesh;
mod jet_ski_mesh;
mod kayak_mesh;
mod landmarks;
mod laws;
mod lifter_mesh;
mod light_player;
mod lobby;
mod loft;
mod machine_mesh;
mod mail_truck_mesh;
mod mod_files;
mod mods;
mod narrator;
mod occasion_mesh;
mod opening;
mod origin;
mod paraglider_mesh;
mod paving;
mod pieces;
mod pier_stands;
mod places;
mod plane_mesh;
pub mod play;
mod ports;
mod presentation;
mod primitives;
mod race_arch_mesh;
mod rejoin;
mod rigging_mesh;
mod ring_mesh;
mod sail_mesh;
mod saves;
mod screen_mesh;
mod sea;
mod seats;
mod server;
mod server_board;
mod settings;
mod sewer_mesh;
mod ship_mesh;
mod signal_mesh;
mod simulation;
mod sky_mesh;
mod slide_mesh;
mod snake_mesh;
mod speed_page;
mod stage_mesh;
mod stall_mesh;
mod stands;
mod steps;
mod surfboard_mesh;
mod surprise_mesh;
mod sweeper_mesh;
mod telescope_mesh;
mod telling;
pub mod test_scene;
mod tow_truck_mesh;
mod trailer_mesh;
mod train_mesh;
mod truck_mesh;
mod tube;
mod van_mesh;
mod voice_relay;
mod voyages;
mod wild;
mod wind_board_mesh;
mod works_mesh;
mod yard_sale_mesh;

pub use airliners::{AirRoute, AirSort};
pub use challenges::{ChallengeAsks, SharedChallenges};
pub use client::{
    Client, ClientContext, ClientModule, DoorRequest, DoorStands, Entry, INVITATION_GAP, ModSound,
    ModsHere, PlaceUp, SeaLaws, SessionNews,
};
pub use devices::{Alphabet, Device, Devices, Lever, Part, Rig, Rigs, Spelling, Steering};
pub use errands::{Meshes, Shapes, Tools, run_errand};
pub use fairground::PlacedWheel;
pub use groups::{Groups, HouseInvitation, KnownDevices, SECRETS_KEPT, Secrets};
pub use inspect::InspectAsks;
pub use landmarks::{Cleared, Flag, FlagKind, LandmarkModel, PlacedLandmark, Room, RoomLight};
pub use laws::LawAsks;
pub use light_player::{LightMeasures, LightPlayer};
pub(crate) use lobby::UnheardHere;
pub use lobby::{
    AdminRequest, AdminRequests, Bans, Greeting, Handovers, LobbyRules, Member, Members,
    Moderators, OutgoingHandover, Reports, SafeHere, SeenAcross, ServerKey, ServerName, WallClock,
    Watchers,
};
pub use mod_files::FilesHere;
pub use origin::OriginTracker;
pub use ow_games::PierGameKind;
pub use pier_stands::{GameSpot, GameStand};
pub use places::{PlaceAsks, PutUpPlaces};
pub use ports::{ClientPorts, ServerPorts};
pub use presentation::Presenter;
pub use primitives::{
    club_mesh, cuboid_mesh, detector_mesh, figure_mesh, plane_mesh, racket_mesh, spade_mesh,
    sphere_mesh,
};
pub use rejoin::Rejoin;
pub use saves::{
    AUTOSAVE_EVERY_S, AUTOSAVES, FoundSave, REQUESTED_SAVE, SAVES_APART, SaveAtHand, SaveKeeper,
    SaveNews, SaveSlot, SaveWish, SavedGames, StoredGame, Unreadable, saved_games,
};
pub(crate) use server::renumber;
pub use server::{
    Eyes, Lines, PlayerInputs, Server, ServerContext, ServerModule, spawn_replicated,
};
pub use server_board::{MAX_SERVERS, Reach, Reached, ServerBoard};
pub use settings::{
    ACTIONS, ButtonMap, Curve, Fate, Framing, Hands, KeyMap, Language, Menu, OwnWorld, PadHand,
    PadProfile, Pads, Phrasebooks, Pressed, SETTINGS_NAME, Settings, Steadiness, Tilting,
    TouchProfile,
};
pub use simulation::{Simulation, WorldMaker};
pub use voice_relay::VoiceRules;
pub use voyages::{SeaRoute, SeaSort};
