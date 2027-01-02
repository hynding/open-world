//! The conformance suite.
//!
//! Every adapter, null or real, is run through the checks for its port. A
//! check states one promise the core relies on, such as "a handle is usable as
//! soon as it is returned" or "an unknown handle is an error, not a crash".
//! Checks ask the adapter for its capabilities and skip what it does not claim
//! to do, so the same suite fits a headless adapter and a full one.
//!
//! Each function takes a freshly made adapter and returns a [`Report`]. A test
//! calls [`Report::into_result`] and unwraps it.

mod heard;
mod import;
mod io;
mod media;
mod models;
mod nav;
mod physics;
mod pictures;
mod render;
mod report;
mod system;
mod voice;

pub use heard::check_heard;
pub use import::check_import;
pub use io::{TileSamples, check_codec, check_geodata, check_net_pair, check_storage, check_tiles};
pub use media::{check_animation, check_audio, check_ui};
pub use models::{check_models, glb};
pub use nav::check_nav;
pub use physics::check_physics;
pub use pictures::check_pictures;
pub use render::check_render;
pub use report::{CheckResult, Report};
pub use system::{
    ScriptSamples, check_device, check_dialogue, check_files, check_platform, check_script,
    check_script_runs, check_task, check_telemetry,
};
pub use voice::{check_echo, check_microphone, check_narrator, check_voice_codec};
