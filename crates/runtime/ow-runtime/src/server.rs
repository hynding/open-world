//! The server half: it owns the world and advances it in fixed ticks.

use crate::ServerPorts;
use crate::telling::{Listener, Told, tell_each};
use ow_entity::World;
use ow_port_net::{Delivery, NetEvent, PeerId};
use ow_port_telemetry::Severity;
use ow_session::{
    Agreement, LinePace, LineReport, MessageKind, NetIdAllocator, PeerView, PlayerInput, ViewRules,
    build_snapshot, message_kind,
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
    /// For how many ticks nothing has come from whoever plays over a line.
    silent: BTreeMap<PeerId, u32>,
}

/// How long controls are held on to when no more come, in seconds. A few that are
/// late or lost make no difference; after this the line has dropped, and nobody is
/// to walk or drive on with no one at the controls.
const HELD_ON_S: f64 = 0.6;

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

    /// Lets go of the controls of everyone from whom nothing has come for too long.
    /// To be called once a tick, of which there are so many a second.
    fn let_go_of_the_silent(&mut self, tick_hz: f64) {
        for (peer, silent) in &mut self.silent {
            *silent = silent.saturating_add(1);
            if f64::from(*silent) > HELD_ON_S * tick_hz
                && let Some(input) = self.latest.get_mut(peer)
            {
                *input = input.let_go();
            }
        }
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
                        self.silent.insert(*from, 0);
                        self.latest.insert(*from, input);
                    }
                }
                NetEvent::Disconnected(peer, _) => {
                    self.latest.remove(peer);
                    self.silent.remove(peer);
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

/// How many times in a row a part of what a client holds has to differ from what it was sent for
/// the log to say so: some ten seconds.
const DISAGREES_IN_A_ROW: u32 = 25;

/// How each client's line is doing, as a resource of the server's world. The
/// server keeps it by what the clients report.
#[derive(Debug, Clone, Default)]
pub struct Lines {
    paces: BTreeMap<PeerId, LinePace>,
    /// How many ticks pass between what each client is sent and the next. A
    /// client in this process is not listed.
    every: BTreeMap<PeerId, u64>,
    /// How often each client has held what it was sent and how often not.
    agreements: BTreeMap<PeerId, Agreement>,
}

impl Lines {
    /// How one client's line is doing, if it has one.
    pub fn of(&self, peer: PeerId) -> Option<&LinePace> {
        self.paces.get(&peer)
    }

    /// How often one client has said that it holds what the server believes it holds, and how
    /// often that it does not. A client in this process is not asked.
    pub fn agreement(&self, peer: PeerId) -> Option<Agreement> {
        self.agreements.get(&peer).copied()
    }

    /// Takes note of that, and says whether this client has just begun to disagree for so long
    /// that it cannot be for what is lost on the way.
    fn agrees(&mut self, peer: PeerId, now: Agreement) -> bool {
        let before = self.agreements.insert(peer, now).unwrap_or_default();
        before.row < DISAGREES_IN_A_ROW && now.row >= DISAGREES_IN_A_ROW
    }

    /// Whether what is told anew all the time is to be told to a client at a
    /// tick. It goes with the news of the world: each makes the other useful.
    pub fn is_due(&self, peer: PeerId, tick: Tick) -> bool {
        self.every
            .get(&peer)
            .is_none_or(|every| tick.0.is_multiple_of(*every))
    }

    /// Takes in what clients said at a tick.
    fn take(
        &mut self,
        events: &[NetEvent],
        views: &mut BTreeMap<PeerId, PeerView>,
        (tick, tick_hz): (Tick, f64),
        rules: &ViewRules,
    ) {
        for event in events {
            match event {
                NetEvent::Message { from, bytes, .. }
                    if message_kind(bytes) == Some(MessageKind::LineReport) =>
                {
                    if let (Some(pace), Ok(report)) =
                        (self.paces.get_mut(from), LineReport::decode(bytes))
                    {
                        pace.heard(&report, tick.0, tick_hz, rules);
                        if let Some(view) = views.get_mut(from) {
                            view.heard(&report.checks, tick.0, rules, tick_hz);
                        }
                    }
                }
                NetEvent::Disconnected(peer, _) => {
                    self.paces.remove(peer);
                    self.every.remove(peer);
                    self.agreements.remove(peer);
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
    let id = new_net_id(world);
    let entity = world.spawn_with(ow_session::Replicated { id });
    // The entity was spawned on the line above, so these cannot fail.
    let _ = world.insert(entity, transform);
    let _ = world.insert(entity, appearance);
    (entity, id)
}

/// A number that nothing has been known by yet.
fn new_net_id(world: &mut World) -> ow_session::NetId {
    if let Some(ids) = world.resource_mut::<NetIdAllocator>() {
        return ids.allocate();
    }
    let mut ids = NetIdAllocator::default();
    let id = ids.allocate();
    world.insert_resource(ids);
    id
}

/// How many numbers are tried at most for one that is right.
const NUMBERS_TRIED: u32 = 20_000;

/// Gives something that clients have not been told of yet another number, one that is right, for
/// what they show of a vehicle follows from its number. It keeps the one it has if that is right.
/// Returns what it is known by.
pub(crate) fn renumber(
    world: &mut World,
    entity: ow_entity::Entity,
    is_right: impl Fn(ow_session::NetId) -> bool,
) -> Option<ow_session::NetId> {
    let had = world.get::<ow_session::Replicated>(entity)?.id;
    let mut id = had;
    for _ in 0..NUMBERS_TRIED {
        if is_right(id) {
            break;
        }
        id = new_net_id(world);
    }
    if id != had {
        world.get_mut::<ow_session::Replicated>(entity)?.id = id;
    }
    Some(id)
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
        world.insert_resource(crate::InspectAsks::default());
        world.insert_resource(Lines::default());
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
        let tick_hz = 1.0 / clock.step_seconds();
        let view_rules = world.resource::<ViewRules>().copied().unwrap_or_default();
        if let Some(lines) = world.resource_mut::<Lines>() {
            lines.take(&events, views, (tick, tick_hz), &view_rules);
        }
        // Only members' controls count, and a member put out this tick
        // is gone as surely as one who left.
        let members = world.resource::<crate::Members>().cloned();
        world.insert_resource(crate::ChallengeAsks::of(&events, members.as_ref()));
        world.insert_resource(crate::PlaceAsks::of(&events, members.as_ref()));
        world.insert_resource(crate::mod_files::ModAsks::of(&events, members.as_ref()));
        world.insert_resource(crate::LawAsks::of(&events, members.as_ref()));
        world.insert_resource(crate::InspectAsks::of(&events, members.as_ref()));
        world.insert_resource(crate::guises::GuiseAsks::of(&events, members.as_ref()));
        if let Some(inputs) = world.resource_mut::<PlayerInputs>() {
            inputs.take(&events, members.as_ref());
            if ports.net.capabilities().remote {
                inputs.let_go_of_the_silent(tick_hz);
            }
            if let Some(members) = &members {
                for (peer, _) in members.left() {
                    inputs.silent.remove(peer);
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
        // A client in this process is told everything on every tick; one
        // across a network, what is near it and has changed, less often, and
        // no more than its line carries.
        let view_rules = world.resource::<ViewRules>().copied().unwrap_or_default();
        let mut lines = world.resource::<Lines>().cloned().unwrap_or_default();
        let mut due = Vec::new();
        for peer in &peers {
            let rules = if capabilities.remote {
                let pace = lines.paces.entry(*peer).or_default();
                pace.wait(tick.0, tick_hz, &view_rules);
                let rules = pace.rules(&view_rules);
                lines.every.insert(*peer, rules.send_every_ticks(tick_hz));
                rules
            } else {
                ViewRules::local(tick_hz)
            };
            if tick.0.is_multiple_of(rules.send_every_ticks(tick_hz)) {
                due.push((*peer, rules));
            }
        }
        if !due.is_empty() {
            let span = ports.telemetry.begin_span("views");
            let snapshot = build_snapshot(world, tick.0);
            let eyes = world.resource::<Eyes>();
            for (peer, _) in &due {
                let view = views.entry(*peer).or_default();
                view.set_own(eyes.and_then(|eyes| eyes.figure_of(*peer)));
                if capabilities.remote && lines.agrees(*peer, view.agreement()) {
                    ports.telemetry.log(
                        Severity::Warning,
                        "server",
                        &format!(
                            "peer {} does not hold what it was sent, and sending it again has \
                             not helped",
                            peer.0
                        ),
                    );
                }
            }
            let mut rules: BTreeMap<PeerId, ViewRules> = due.into_iter().collect();
            let listeners = views.iter_mut().filter_map(|(peer, view)| {
                Some(Listener {
                    peer: *peer,
                    rules: rules.remove(peer)?,
                    eye: eyes.and_then(|eyes| eyes.of(*peer)),
                    view,
                })
            });
            let max_bytes = capabilities.max_message_bytes.min(capabilities.whole_bytes);
            let mut sent_bytes = 0;
            for Told { peer, updates } in
                tell_each(&snapshot, tick_hz, max_bytes, listeners.collect())
            {
                let (count, mut bytes_to_peer) = (updates.len(), 0);
                for bytes in updates {
                    bytes_to_peer += bytes.len();
                    if let Err(error) = ports.net.send(peer, Delivery::Unreliable, bytes) {
                        ports.telemetry.log(
                            Severity::Warning,
                            "server",
                            &format!("update not sent to peer {}: {error}", peer.0),
                        );
                    }
                }
                if let Some(pace) = lines.paces.get_mut(&peer) {
                    pace.sent(tick.0, count, bytes_to_peer);
                }
                sent_bytes += bytes_to_peer;
            }
            ports.telemetry.end_span(span);
            ports
                .telemetry
                .gauge("server.update_bytes", sent_bytes as f64);
        }
        world.insert_resource(lines);
        ports
            .telemetry
            .gauge("server.entities", world.entity_count() as f64);
        // To whoever measures it, a step is to the world what a frame is to the client.
        ports.telemetry.frame_mark();
        tick
    }
}
