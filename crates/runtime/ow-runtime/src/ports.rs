//! The sets of ports each half of the simulation uses.

use ow_null::{
    InlineTasks, MemoryStorage, NullAnimation, NullAudio, NullCodec, NullDialogue, NullEcho,
    NullGeodata, NullMicrophone, NullModels, NullNarrator, NullNav, NullNet, NullPhysics,
    NullPlatform, NullRender, NullScript, NullTelemetry, NullUi, PlainVoiceCodec,
};
use ow_port_animation::AnimationPort;
use ow_port_audio::AudioPort;
use ow_port_codec::CodecPort;
use ow_port_dialogue::DialoguePort;
use ow_port_geodata::GeodataPort;
use ow_port_models::ModelPort;
use ow_port_nav::NavPort;
use ow_port_net::NetPort;
use ow_port_physics::PhysicsPort;
use ow_port_platform::PlatformPort;
use ow_port_render::RenderPort;
use ow_port_script::ScriptPort;
use ow_port_storage::StoragePort;
use ow_port_task::TaskPort;
use ow_port_telemetry::{SpanId, TelemetryPort};
use ow_port_ui::UiPort;
use ow_port_voice::{EchoPort, MicrophonePort, NarratorPort, VoiceCodecPort};
use std::sync::Arc;

/// The adapters the server half uses. Each field is public so an app can
/// start from [`ServerPorts::null`] and replace only what it has.
pub struct ServerPorts {
    /// Rigid bodies and collision.
    pub physics: Box<dyn PhysicsPort>,
    /// The server's network endpoint.
    pub net: Box<dyn NetPort>,
    /// Scenario and package scripts.
    pub script: Box<dyn ScriptPort>,
    /// Saves and server-side content.
    pub storage: Box<dyn StoragePort>,
    /// Background jobs.
    pub task: Box<dyn TaskPort>,
    /// Walkable meshes and paths.
    pub nav: Box<dyn NavPort>,
    /// Profiling and logs.
    pub telemetry: Box<dyn TelemetryPort>,
    /// Structured data decoding.
    pub codec: Box<dyn CodecPort>,
    /// Map tiles, for collision and navigation.
    pub geodata: Box<dyn GeodataPort>,
    /// Optional generated dialogue.
    pub dialogue: Box<dyn DialoguePort>,
}

impl ServerPorts {
    /// A full set of null adapters, with a network endpoint connected to nobody.
    pub fn null() -> Self {
        Self {
            physics: Box::new(NullPhysics::new()),
            net: Box::new(NullNet),
            script: Box::new(NullScript::new()),
            storage: Box::new(MemoryStorage::new()),
            task: Box::new(InlineTasks::new()),
            nav: Box::new(NullNav::new()),
            telemetry: Box::new(NullTelemetry::new()),
            codec: Box::new(NullCodec),
            geodata: Box::new(NullGeodata::new()),
            dialogue: Box::new(NullDialogue::new()),
        }
    }
}

/// The adapters the client half uses. Each field is public so an app can
/// start from [`ClientPorts::null`] and replace only what it has.
pub struct ClientPorts {
    /// Drawing.
    pub render: Box<dyn RenderPort>,
    /// Sound.
    pub audio: Box<dyn AudioPort>,
    /// The interface drawn over the scene.
    pub ui: Box<dyn UiPort>,
    /// The window and input devices.
    pub platform: Box<dyn PlatformPort>,
    /// The client's network endpoint.
    pub net: Box<dyn NetPort>,
    /// Model decoding, shared with the jobs that decode.
    pub models: Arc<dyn ModelPort>,
    /// Skeletal animation.
    pub animation: Box<dyn AnimationPort>,
    /// Cached tiles, settings and packages.
    pub storage: Box<dyn StoragePort>,
    /// Background jobs.
    pub task: Box<dyn TaskPort>,
    /// Profiling and logs.
    pub telemetry: Box<dyn TelemetryPort>,
    /// Structured data and image decoding, shared with the jobs that decode.
    pub codec: Arc<dyn CodecPort>,
    /// Map tiles, for drawing.
    pub geodata: Box<dyn GeodataPort>,
    /// What the player says.
    pub microphone: Box<dyn MicrophonePort>,
    /// What takes the echo of the loudspeakers out of it.
    pub echo: Box<dyn EchoPort>,
    /// What reads aloud to a player who asks for it.
    pub narrator: Box<dyn NarratorPort>,
    /// Packing of speech.
    pub voice_codec: Box<dyn VoiceCodecPort>,
}

impl ClientPorts {
    /// Does `work` inside a timing span, so a profiler can tell one part
    /// of a module from another.
    pub fn timed<T>(&mut self, name: &str, work: impl FnOnce(&mut Self) -> T) -> T {
        let span = self.telemetry.begin_span(name);
        let done = work(self);
        self.telemetry.end_span(span);
        done
    }

    /// Ends the timing span that is open, if one is, and begins the next, for work that is
    /// told apart by where one part of it ends and another begins.
    pub(crate) fn next_span(&mut self, open: &mut Option<SpanId>, name: &str) {
        self.end_spans(open);
        *open = Some(self.telemetry.begin_span(name));
    }

    /// Ends the timing span that is open, if one is.
    pub(crate) fn end_spans(&mut self, open: &mut Option<SpanId>) {
        if let Some(span) = open.take() {
            self.telemetry.end_span(span);
        }
    }

    /// A full set of null adapters, with a network endpoint connected to nobody.
    pub fn null() -> Self {
        Self {
            render: Box::new(NullRender::new()),
            audio: Box::new(NullAudio::new()),
            ui: Box::new(NullUi::new()),
            platform: Box::new(NullPlatform::new()),
            net: Box::new(NullNet),
            models: Arc::new(NullModels),
            animation: Box::new(NullAnimation::new()),
            storage: Box::new(MemoryStorage::new()),
            task: Box::new(InlineTasks::new()),
            telemetry: Box::new(NullTelemetry::new()),
            codec: Arc::new(NullCodec),
            geodata: Box::new(NullGeodata::new()),
            microphone: Box::new(NullMicrophone::new()),
            echo: Box::new(NullEcho),
            narrator: Box::new(NullNarrator),
            voice_codec: Box::new(PlainVoiceCodec),
        }
    }
}
