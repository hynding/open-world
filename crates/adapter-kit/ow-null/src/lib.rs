//! A null adapter for every port.
//!
//! A null adapter keeps the bookkeeping a real adapter would (handles, counts,
//! queues) but talks to no device. Together they let the whole simulation run
//! headless: in tests, on a dedicated server, and in continuous integration.
//!
//! Three of them do real work with only the standard library, because a
//! headless run still needs it: [`LoopbackNet`] carries messages between the
//! server and client halves, [`MemoryStorage`] keeps blobs in memory, and
//! [`NullCodec`] reads and writes JSON.

mod animation;
mod audio;
mod codec;
mod device;
mod dialogue;
mod files;
mod geodata;
mod hub;
mod import;
mod json;
mod models;
mod nav;
mod net;
mod physics;
mod platform;
mod render;
mod script;
mod storage;
mod task;
mod telemetry;
mod ui;
mod voice;

pub use animation::NullAnimation;
pub use audio::NullAudio;
pub use codec::NullCodec;
pub use device::NullDevice;
pub use dialogue::{NullDialogue, ScriptedDialogue};
pub use files::MemoryFiles;
pub use geodata::NullGeodata;
pub use hub::{HubNet, LinkQuality, NetHub};
pub use import::{MemorySource, NullImport};
pub use models::NullModels;
pub use nav::NullNav;
pub use net::{LoopbackNet, NullNet};
pub use physics::NullPhysics;
pub use platform::{HeadlessHost, NullPlatform};
pub use render::NullRender;
pub use script::NullScript;
pub use storage::MemoryStorage;
pub use task::InlineTasks;
pub use telemetry::NullTelemetry;
pub use ui::NullUi;
pub use voice::{
    FedMicrophone, NullEcho, NullMicrophone, NullNarrator, PlainVoiceCodec, WritingNarrator,
};
