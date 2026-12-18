//! The server half: it owns the world and advances it in fixed ticks.

use crate::ServerPorts;
use ow_entity::World;
use ow_port_net::Delivery;
use ow_port_telemetry::Severity;
use ow_session::{NetIdAllocator, build_snapshot};
use ow_time::{SimClock, Tick};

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
        // Incoming messages are drained every tick so queues cannot grow
        // without bound. Player commands are handled here from phase 3.
        let _ = ports.net.poll();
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
