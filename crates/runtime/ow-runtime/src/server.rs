//! The server half: it owns the world and advances it in fixed ticks.

use crate::ServerPorts;
use ow_entity::World;
use ow_port_net::{Delivery, NetEvent, PeerId};
use ow_port_telemetry::Severity;
use ow_session::{
    MessageKind, NetIdAllocator, PeerView, PlayerInput, ViewRules, build_snapshot, message_kind,
};
use ow_time::{SimClock, Tick};
use std::collections::BTreeMap;

/// The latest controls from each connected player, kept as a resource of the
/// server's world. The server fills it from the network before the modules
/// run each tick.
#[derive(Debug, Clone, Default)]
pub struct PlayerInputs {
    latest: BTreeMap<PeerId, PlayerInput>,
    gone: Vec<PeerId>,
}

impl PlayerInputs {
    /// The latest controls from one player, if any have arrived.
    pub fn of(&self, peer: PeerId) -> Option<&PlayerInput> {
        self.latest.get(&peer)
    }

    /// The players who have sent controls and are still connected.
    pub fn peers(&self) -> impl Iterator<Item = PeerId> + '_ {
        self.latest.keys().copied()
    }

    /// The players who disconnected since the last tick.
    pub fn gone(&self) -> &[PeerId] {
        &self.gone
    }

    /// Records controls directly, as the network would.
    pub fn set(&mut self, peer: PeerId, input: PlayerInput) {
        self.latest.insert(peer, input);
    }

    fn take(&mut self, events: &[NetEvent], members: Option<&crate::Members>) {
        self.gone.clear();
        for event in events {
            match event {
                NetEvent::Message { from, bytes, .. }
                    if message_kind(bytes) == Some(MessageKind::Input)
                        && members.is_none_or(|members| members.of(*from).is_some()) =>
                {
                    let Ok(input) = PlayerInput::decode(bytes) else {
                        continue;
                    };
                    // A message that arrives after a newer one is dropped.
                    // The count wraps, so "newer" is judged over half its range.
                    let newer = self.latest.get(from).is_none_or(|held| {
                        input.sequence.wrapping_sub(held.sequence) < u32::MAX / 2
                    });
                    if newer {
                        self.latest.insert(*from, input);
                    }
                }
                NetEvent::Disconnected(peer, _) => {
                    self.latest.remove(peer);
                    self.gone.push(*peer);
                }
                _ => {}
            }
        }
    }
}

/// Where each connected player is, kept as a resource of the server's
/// world by whichever module places the players. A client is sent what
/// is near its player; one with no place here is sent everything.
#[derive(Debug, Clone, Default)]
pub struct Eyes {
    places: BTreeMap<PeerId, (ow_math::DVec3, Option<ow_session::NetId>)>,
    doing: BTreeMap<PeerId, ow_session::PlayerActivity>,
}

impl Eyes {
    /// Where one player is, in metres in the Earth's frame.
    pub fn of(&self, peer: PeerId) -> Option<ow_math::DVec3> {
        self.places.get(&peer).map(|(place, _)| *place)
    }

    /// The entity that is one player, as clients know it.
    pub fn figure_of(&self, peer: PeerId) -> Option<ow_session::NetId> {
        self.places.get(&peer).and_then(|(_, figure)| *figure)
    }

    /// Says where one player is, in metres in the Earth's frame, and
    /// which entity they are.
    pub fn set(
        &mut self,
        peer: PeerId,
        place_m: ow_math::DVec3,
        figure: Option<ow_session::NetId>,
    ) {
        self.places.insert(peer, (place_m, figure));
    }

    /// What one player is doing, once they are in the world.
    pub fn doing(&self, peer: PeerId) -> Option<ow_session::PlayerActivity> {
        self.doing.get(&peer).copied()
    }

    /// Says what one player is doing, or that they have yet to be in the world.
    pub fn set_doing(&mut self, peer: PeerId, activity: Option<ow_session::PlayerActivity>) {
        match activity {
            Some(activity) => self.doing.insert(peer, activity),
            None => self.doing.remove(&peer),
        };
    }

    /// Forgets a player who has gone.
    pub fn forget(&mut self, peer: PeerId) {
        self.places.remove(&peer);
        self.doing.remove(&peer);
    }
}

/// Spawns an entity that clients are told about, and returns it with the
/// identifier clients know it by.
pub fn spawn_replicated(
    world: &mut World,
    transform: ow_math::Transform,
    appearance: ow_session::Appearance,
) -> (ow_entity::Entity, ow_session::NetId) {
    let id = match world.resource_mut::<NetIdAllocator>() {
        Some(ids) => ids.allocate(),
        None => {
            let mut ids = NetIdAllocator::default();
            let id = ids.allocate();
            world.insert_resource(ids);
            id
        }
    };
    let entity = world.spawn_with(ow_session::Replicated { id });
    // The entity was spawned on the line above, so these cannot fail.
    let _ = world.insert(entity, transform);
    let _ = world.insert(entity, appearance);
    (entity, id)
}

/// What a server module can reach during a tick.
pub struct ServerContext<'a> {
    /// The authoritative world.
    pub world: &'a mut World,
    /// The simulation clock. It has already advanced to the tick being run.
    pub clock: &'a SimClock,
    /// The server's adapters.
    pub ports: &'a mut ServerPorts,
}

impl ServerContext<'_> {
    /// Does `work` inside a timing span, so a profiler can tell one part
    /// of a module from another.
    pub fn timed<T>(&mut self, name: &str, work: impl FnOnce(&mut Self) -> T) -> T {
        let span = self.ports.telemetry.begin_span(name);
        let done = work(self);
        self.ports.telemetry.end_span(span);
        done
    }
}

/// One system of the server, such as traffic or weather. Modules run in the
/// order they were added.
pub trait ServerModule: Send {
    /// A short name for logs and profiling spans.
    fn name(&self) -> &str;
    /// Called once, before the first tick.
    fn start(&mut self, _context: &mut ServerContext<'_>) {}
    /// Called once per fixed tick.
    fn tick(&mut self, context: &mut ServerContext<'_>);
}

/// The server half of the simulation.
pub struct Server {
    world: World,
    clock: SimClock,
    ports: ServerPorts,
    modules: Vec<Box<dyn ServerModule>>,
    /// What each client has been sent.
    views: BTreeMap<PeerId, PeerView>,
    lobby: crate::lobby::Lobby,
    started: bool,
}

impl Server {
    /// A server with an empty world that ticks `tick_rate_hz` times per second.
    pub fn new(ports: ServerPorts, tick_rate_hz: f64) -> Self {
        let mut world = World::new();
        world.insert_resource(NetIdAllocator::default());
        world.insert_resource(PlayerInputs::default());
        world.insert_resource(crate::ChallengeAsks::default());
        world.insert_resource(crate::PlaceAsks::default());
        world.insert_resource(crate::mod_files::ModAsks::default());
        world.insert_resource(crate::LawAsks::default());
        world.insert_resource(crate::guises::GuiseAsks::default());
        Self {
            world,
            clock: SimClock::new(tick_rate_hz),
            ports,
            modules: Vec::new(),
            views: BTreeMap::new(),
            lobby: crate::lobby::Lobby::default(),
            started: false,
        }
    }

    /// Adds a module. It runs after those added before it.
    pub fn add_module(&mut self, module: Box<dyn ServerModule>) {
        self.modules.push(module);
    }

    /// The authoritative world.
    pub fn world(&self) -> &World {
        &self.world
    }

    /// The server's world, for a tool or a check to leave a request in
    /// as a resource for a module to take up on its next tick.
    pub fn world_mut(&mut self) -> &mut World {
        &mut self.world
    }

    /// The simulation clock.
    pub fn clock(&self) -> &SimClock {
        &self.clock
    }

    /// The server's adapters.
    pub fn ports(&self) -> &ServerPorts {
        &self.ports
    }

    /// The server's adapters, for changing.
    pub fn ports_mut(&mut self) -> &mut ServerPorts {
        &mut self.ports
    }

    /// Ends the server and gives its adapters back.
    pub fn into_ports(self) -> ServerPorts {
        self.ports
    }

    /// Runs one fixed tick: every module, then physics, then what has
    /// changed near each connected client, to that client. Returns the tick that was run.
    pub fn tick(&mut self) -> Tick {
        let Self {
            world,
            clock,
            ports,
            modules,
            views,
            lobby,
            started,
        } = self;
        if !*started {
            *started = true;
            for module in modules.iter_mut() {
                module.start(&mut ServerContext {
                    world,
                    clock,
                    ports,
                });
            }
        }
        let tick = clock.advance();
        // What the players' controls say now, for the modules to act on.
        let events = ports.net.poll();
        lobby.take(
            &events,
            world,
            ports.net.as_mut(),
            ports.telemetry.as_mut(),
            clock.tick().0 as f64 * clock.step_seconds(),
        );
        // Only members' controls count, and a member put out this tick
        // is gone as surely as one who left.
        let members = world.resource::<crate::Members>().cloned();
        world.insert_resource(crate::ChallengeAsks::of(&events, members.as_ref()));
        world.insert_resource(crate::PlaceAsks::of(&events, members.as_ref()));
        world.insert_resource(crate::mod_files::ModAsks::of(&events, members.as_ref()));
        world.insert_resource(crate::LawAsks::of(&events, members.as_ref()));
        world.insert_resource(crate::guises::GuiseAsks::of(&events, members.as_ref()));
        if let Some(inputs) = world.resource_mut::<PlayerInputs>() {
            inputs.take(&events, members.as_ref());
            if let Some(members) = &members {
                for (peer, _) in members.left() {
                    if inputs.latest.remove(peer).is_some() || !inputs.gone.contains(peer) {
                        inputs.gone.push(*peer);
                    }
                }
                inputs.gone.dedup();
            }
        }
        for module in modules.iter_mut() {
            let span = ports.telemetry.begin_span(module.name());
            module.tick(&mut ServerContext {
                world,
                clock,
                ports,
            });
            ports.telemetry.end_span(span);
        }
        let span = ports.telemetry.begin_span("physics");
        ports.physics.step(clock.scaled_step_seconds() as f32);
        ports.telemetry.end_span(span);
        let peers = ports.net.peers();
        views.retain(|peer, _| peers.contains(peer));
        let capabilities = ports.net.capabilities();
        let tick_hz = 1.0 / clock.step_seconds();
        // A client in this process is told everything on every tick; one
        // across a network, what is near it and has changed, less often.
        let rules = if capabilities.remote {
            world.resource::<ViewRules>().copied().unwrap_or_default()
        } else {
            ViewRules::local(tick_hz)
        };
        if !peers.is_empty() && tick.0.is_multiple_of(rules.send_every_ticks(tick_hz)) {
            let span = ports.telemetry.begin_span("views");
            let snapshot = build_snapshot(world, tick.0);
            let mut sent_bytes = 0;
            for peer in peers {
                let eye = world.resource::<Eyes>().and_then(|eyes| eyes.of(peer));
                let own = world
                    .resource::<Eyes>()
                    .and_then(|eyes| eyes.figure_of(peer));
                let view = views.entry(peer).or_default();
                view.set_own(own);
                for update in view.updates(
                    &snapshot,
                    eye,
                    &rules,
                    tick_hz,
                    capabilities.max_message_bytes,
                ) {
                    let bytes = update.encode();
                    sent_bytes += bytes.len();
                    if let Err(error) = ports.net.send(peer, Delivery::Unreliable, bytes) {
                        ports.telemetry.log(
                            Severity::Warning,
                            "server",
                            &format!("update not sent to peer {}: {error}", peer.0),
                        );
                    }
                }
            }
            ports.telemetry.end_span(span);
            ports
                .telemetry
                .gauge("server.update_bytes", sent_bytes as f64);
        }
        ports
            .telemetry
            .gauge("server.entities", world.entity_count() as f64);
        tick
    }
}
