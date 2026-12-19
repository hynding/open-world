//! The client half: it receives snapshots and presents them.

use crate::{ClientPorts, OriginTracker, Presenter};
use ow_destruction::DamageBook;
use ow_port_net::{Delivery, NetEvent};
use ow_port_platform::{InputEvent, Viewport};
use ow_port_render::CameraDesc;
use ow_port_telemetry::Severity;
use ow_session::{
    ClientView, MessageKind, PlayerInput, PlayerStatus, Snapshot, Update, message_kind,
};

/// What a client module can reach during a frame.
pub struct ClientContext<'a> {
    /// The client's adapters.
    pub ports: &'a mut ClientPorts,
    /// The most recent snapshot received from the server.
    pub snapshot: &'a Snapshot,
    /// What the server last said about this player, once it has said anything.
    pub status: Option<&'a PlayerStatus>,
    /// Everything the server has said is not as built, and how many times
    /// it has said so: the count goes up with each new record.
    pub damage: (&'a DamageBook, u64),
    /// Input since the previous frame, in the order it happened.
    pub input: &'a [InputEvent],
    /// The size of the drawing area.
    pub viewport: Viewport,
    /// Real seconds since the previous frame.
    pub elapsed_seconds: f64,
    origin: &'a mut OriginTracker,
    exit_requested: &'a mut bool,
}

impl ClientContext<'_> {
    /// Sends this player's controls to the server. A message that is lost
    /// is replaced by the next frame's.
    pub fn send_input(&mut self, input: &PlayerInput) {
        let _ = self
            .ports
            .net
            .broadcast(Delivery::Unreliable, input.encode());
    }

    /// Sets the camera, moving the renderer's origin to stay near it.
    pub fn set_camera(&mut self, camera: CameraDesc) {
        if let Some(origin) = self.origin.update(camera.transform.translation) {
            self.ports.render.set_origin(origin);
        }
        self.ports.render.set_camera(camera);
    }

    /// Asks the application to close after this frame.
    pub fn request_exit(&mut self) {
        *self.exit_requested = true;
        self.ports.platform.request_exit();
    }
}

/// One system of the client, such as the camera or the interface. Modules run
/// in the order they were added.
pub trait ClientModule: Send {
    /// A short name for logs and profiling spans.
    fn name(&self) -> &str;
    /// Called once, before the first frame.
    fn start(&mut self, _context: &mut ClientContext<'_>) {}
    /// Called once per drawn frame.
    fn frame(&mut self, context: &mut ClientContext<'_>);
}

/// The client half of the simulation.
pub struct Client {
    ports: ClientPorts,
    modules: Vec<Box<dyn ClientModule>>,
    presenter: Presenter,
    origin: OriginTracker,
    snapshot: Snapshot,
    view: ClientView,
    status: Option<PlayerStatus>,
    damage: DamageBook,
    damage_news: u64,
    snapshots_received: u64,
    started: bool,
    exit_requested: bool,
}

impl Client {
    /// A client that has received nothing yet.
    pub fn new(ports: ClientPorts) -> Self {
        Self {
            ports,
            modules: Vec::new(),
            presenter: Presenter::new(),
            origin: OriginTracker::default(),
            snapshot: Snapshot::default(),
            view: ClientView::new(),
            status: None,
            damage: DamageBook::new(),
            damage_news: 0,
            snapshots_received: 0,
            started: false,
            exit_requested: false,
        }
    }

    /// Adds a module. It runs after those added before it.
    pub fn add_module(&mut self, module: Box<dyn ClientModule>) {
        self.modules.push(module);
    }

    /// The client's adapters.
    pub fn ports(&self) -> &ClientPorts {
        &self.ports
    }

    /// The client's adapters, for changing.
    pub fn ports_mut(&mut self) -> &mut ClientPorts {
        &mut self.ports
    }

    /// The most recent snapshot received.
    pub fn snapshot(&self) -> &Snapshot {
        &self.snapshot
    }

    /// The number of valid snapshots received so far.
    pub fn snapshots_received(&self) -> u64 {
        self.snapshots_received
    }

    /// True once a module has asked the application to close.
    pub fn exit_requested(&self) -> bool {
        self.exit_requested
    }

    fn receive(&mut self) {
        for event in self.ports.net.poll() {
            let NetEvent::Message { bytes, .. } = event else {
                continue;
            };
            let outcome: Result<(), String> = match message_kind(&bytes) {
                Some(MessageKind::Snapshot) => Snapshot::decode(&bytes)
                    .map(|snapshot| {
                        // Unreliable delivery can reorder; an older snapshot is dropped.
                        if snapshot.tick >= self.snapshot.tick {
                            self.snapshot = snapshot;
                            self.snapshots_received += 1;
                        }
                    })
                    .map_err(|error| error.to_string()),
                Some(MessageKind::Update) => Update::decode(&bytes)
                    .map(|update| {
                        self.view.apply(&update);
                        self.snapshots_received += 1;
                    })
                    .map_err(|error| error.to_string()),
                Some(MessageKind::Status) => PlayerStatus::decode(&bytes)
                    .map(|status| {
                        if self
                            .status
                            .as_ref()
                            .is_none_or(|held| status.tick >= held.tick)
                        {
                            self.status = Some(status);
                        }
                    })
                    .map_err(|error| error.to_string()),
                // The record is sent whole and in order, so the newest
                // replaces whatever was held.
                Some(MessageKind::Damage) => DamageBook::decode(&bytes)
                    .map(|book| {
                        self.damage = book;
                        self.damage_news += 1;
                    })
                    .map_err(|error| error.to_string()),
                // Not for a client, or not ours at all.
                Some(MessageKind::Input) | None => Ok(()),
            };
            if let Err(error) = outcome {
                self.ports.telemetry.log(
                    Severity::Warning,
                    "client",
                    &format!("message dropped: {error}"),
                );
            }
        }
    }

    /// What the server last said about this player.
    pub fn status(&self) -> Option<&PlayerStatus> {
        self.status.as_ref()
    }

    /// Everything the server has said is not as built.
    pub fn damage(&self) -> &DamageBook {
        &self.damage
    }

    /// Runs one frame: receive, present, then every module in order.
    pub fn frame(&mut self, elapsed_seconds: f64) {
        self.receive();
        if self.view.updates() > 0 {
            self.view.advance(elapsed_seconds);
            let own = self.status.as_ref().and_then(|status| status.follow);
            self.snapshot = self.view.snapshot(own);
        }
        if let Err(error) = self
            .presenter
            .sync(&self.snapshot, self.ports.render.as_mut())
        {
            self.ports.telemetry.log(
                Severity::Error,
                "client",
                &format!("scene not presented: {error}"),
            );
        }
        let input = self.ports.platform.poll_input();
        let viewport = self.ports.platform.viewport();
        let Self {
            ports,
            modules,
            origin,
            snapshot,
            status,
            damage,
            damage_news,
            started,
            exit_requested,
            ..
        } = self;
        let mut context = ClientContext {
            ports,
            snapshot,
            status: status.as_ref(),
            damage: (damage, *damage_news),
            input: &input,
            viewport,
            elapsed_seconds,
            origin,
            exit_requested,
        };
        if !*started {
            *started = true;
            for module in modules.iter_mut() {
                module.start(&mut context);
            }
        }
        for module in modules.iter_mut() {
            let span = context.ports.telemetry.begin_span(module.name());
            module.frame(&mut context);
            context.ports.telemetry.end_span(span);
        }
        context
            .ports
            .telemetry
            .gauge("client.frame_ms", elapsed_seconds * 1000.0);
        context.ports.telemetry.frame_mark();
    }
}
