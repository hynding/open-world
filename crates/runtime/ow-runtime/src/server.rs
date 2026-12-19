//! The server half: it owns the world and advances it in fixed ticks.

use crate::ServerPorts;
use ow_entity::World;
use ow_port_net::{Delivery, NetEvent, PeerId};
use ow_port_telemetry::Severity;
use ow_session::{MessageKind, NetIdAllocator, PlayerInput, build_snapshot, message_kind};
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

    fn take(&mut self, events: &[NetEvent]) {
        self.gone.clear();
        for event in events {
            match event {
                NetEvent::Message { from, bytes, .. }
                    if message_kind(bytes) == Some(MessageKind::Input) =>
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
    started: bool,
}

impl Server {
    /// A server with an empty world that ticks `tick_rate_hz` times per second.
    pub fn new(ports: ServerPorts, tick_rate_hz: f64) -> Self {
        let mut world = World::new();
        world.insert_resource(NetIdAllocator::default());
        world.insert_resource(PlayerInputs::default());
        Self {
            world,
            clock: SimClock::new(tick_rate_hz),
            ports,
            modules: Vec::new(),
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

    /// Runs one fixed tick: every module, then physics, then a snapshot to
    /// every connected client. Returns the tick that was run.
    pub fn tick(&mut self) -> Tick {
        let Self {
            world,
            clock,
            ports,
            modules,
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
        if let Some(inputs) = world.resource_mut::<PlayerInputs>() {
            inputs.take(&events);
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
        ports.physics.step(clock.scaled_step_seconds() as f32);
        if !ports.net.peers().is_empty() {
            let bytes = build_snapshot(world, tick.0).encode();
            if let Err(error) = ports.net.broadcast(Delivery::Unreliable, bytes) {
                ports.telemetry.log(
                    Severity::Warning,
                    "server",
                    &format!("snapshot not sent: {error}"),
                );
            }
        }
        ports
            .telemetry
            .gauge("server.entities", world.entity_count() as f64);
        tick
    }
}
