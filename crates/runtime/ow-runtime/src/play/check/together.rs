//! The headless check of several players in one session.
//!
//! One server and eight clients on an in-process network that is as
//! slow as a real one: every message takes 150 ms each way and one
//! unreliable message in fifty is lost. Everyone joins and sees the
//! other seven. Each walks their own way and is seen by the others
//! where the server has them. One leaves, one is cut off, and a new
//! player joins; each is seen to go or to come. Then two players with
//! a short reach of interest: one walks out of the other's and is no
//! longer sent, and comes back.

use super::{Coast, RATE_HZ, Scripted, Shared, expect, lock};
use crate::play::{PlayConfig, PlayServer};
use crate::{Client, ClientPorts, Server, ServerPorts};
use ow_geo::LocalFrame;
use ow_null::{LinkQuality, NetHub};
use ow_port_net::PeerId;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;
use std::sync::{Arc, Mutex};

/// How many players share the session.
pub const PLAYERS: usize = 8;
/// How long a message takes each way, in seconds.
pub const DELAY_SECONDS: f64 = 0.15;
/// The share of unreliable messages lost.
const LOSS: f64 = 0.02;
/// The most a client may be sent while eight walk, in bytes a second.
const BYTES_PER_SECOND_MOST: f64 = 24_000.0;
/// The farthest a walking player may move on a screen between two
/// frames, in metres: a walk covers 0.07 m in one.
pub(super) const STEP_MOST_M: f64 = 0.25;
/// The furthest a walking player may be drawn from where the server has
/// them at that moment, in metres: a little more than the delay one way
/// at a run.
pub(super) const OWN_AHEAD_MOST_M: f64 = 1.0;
/// The reach of interest in the last part of the check, in metres.
const REACH_M: f64 = 10.0;
/// How high somebody leaps to land on another, in metres.
const LEAPS_M: f64 = 2.7;
/// How long everyone walks, in seconds.
const WALK_SECONDS: f64 = 5.0;

/// What the check of a shared session measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TogetherReport {
    /// How many players shared the session.
    pub players: usize,
    /// How long after pressing forward a player saw themselves move, in
    /// seconds, at worst.
    pub answered_after_s: f64,
    /// How far a walking player was, on another's screen, from where
    /// their own screen had them, in metres, at worst.
    pub apart_walking_m: f64,
    /// The same once everyone had stood still for a second, in metres.
    pub apart_standing_m: f64,
    /// The furthest any walking player's own screen had them from where
    /// the server had them at that moment, in metres.
    pub own_from_server_m: f64,
    /// The furthest a walking player's own figure moved between two of
    /// their frames, in metres.
    pub own_largest_step_m: f64,
    /// How far each player walked, in metres, at least.
    pub walked_m: f64,
    /// What reached each client while everyone walked, in bytes per
    /// second, on average.
    pub bytes_per_second: f64,
    /// The farthest another player moved on anyone's screen from one
    /// frame to the next while walking, in metres.
    pub largest_step_m: f64,
    /// How far apart two players were when one was no longer sent to
    /// the other, with a reach of interest of 10 m, in metres.
    pub lost_sight_at_m: f64,
    /// How many frames the session took.
    pub frames: u32,
}

/// One player's end of the session.
pub(super) struct Seat {
    pub(super) client: Client,
    pub(super) shared: Arc<Mutex<Shared>>,
    pub(super) peer: PeerId,
    /// The private number the client says hello with; 0 for none.
    pub(super) token: u64,
}

impl Seat {
    /// Where this player's own screen has them: metres east and north.
    pub(super) fn own(&self, frame: &LocalFrame) -> Option<(f64, f64)> {
        let place = lock(&self.shared).followed?;
        let local = frame.to_local(place.to_ecef());
        Some((local.x, -local.z))
    }

    /// Where this player's screen has everyone else.
    pub(super) fn others(&self, frame: &LocalFrame) -> Vec<(f64, f64)> {
        lock(&self.shared)
            .people
            .iter()
            .map(|place| {
                let local = frame.to_local(place.to_ecef());
                (local.x, -local.z)
            })
            .collect()
    }

    /// Says something to everyone, as the player would.
    pub(super) fn say(&mut self, text: &str) {
        let chat = ow_session::Chat {
            from: String::new(),
            text: text.to_owned(),
            to_group: false,
        };
        let _ = self
            .client
            .ports_mut()
            .net
            .broadcast(ow_port_net::Delivery::ReliableOrdered, chat.encode());
    }

    pub(super) fn activity(&self) -> Option<PlayerActivity> {
        lock(&self.shared)
            .status
            .as_ref()
            .map(|status| status.activity)
    }
}

/// A server and its players on one hub.
pub(super) struct Table {
    pub(super) hub: NetHub,
    pub(super) server: Server,
    pub(super) seats: Vec<Seat>,
    pub(super) frame: LocalFrame,
    pub(super) frames: u32,
    /// The host's clock, in seconds, when the server's ticks are to be
    /// timed. A check reads no clock of its own.
    pub(super) clock: Option<Box<dyn FnMut() -> f64>>,
    /// The time the server's ticks have taken since this was last
    /// cleared, by the host's clock: the sum and the longest, in
    /// seconds, and how many ticks.
    pub(super) ticked: (f64, f64, u32),
}

impl Table {
    pub(super) fn sit(&mut self) {
        let next = self.seats.len() as u64 + 1;
        self.sit_named(Some((&format!("Player {next}"), 1_000 + next)));
    }

    /// Seats a player who says hello by this name, with this private
    /// number.
    pub(super) fn sit_as(&mut self, name: &str, token: u64) {
        self.sit_named(Some((name, token)));
    }

    /// Seats a client that connects and sends its controls but never
    /// says hello.
    pub(super) fn sit_silent(&mut self) {
        self.sit_named(None);
    }

    /// Has the player in a seat leave, and takes the seat away.
    pub(super) fn leave(&mut self, seat: usize) {
        if seat < self.seats.len() {
            let mut seat = self.seats.remove(seat);
            seat.client.ports_mut().net.disconnect(NetHub::SERVER);
        }
    }

    fn sit_named(&mut self, identity: Option<(&str, u64)>) {
        let net = self.hub.join();
        let peer = net.id();
        let mut ports = ClientPorts::null();
        ports.net = Box::new(net);
        let mut client = Client::new(ports);
        if let Some((name, token)) = identity {
            client.set_identity(name, token);
        }
        let shared = Arc::new(Mutex::new(Shared::default()));
        client.add_module(Box::new(Scripted(shared.clone())));
        self.seats.push(Seat {
            client,
            shared,
            peer,
            token: identity.map_or(0, |(_, token)| token),
        });
    }

    pub(super) fn step(&mut self) {
        let dt = 1.0 / RATE_HZ;
        self.hub.advance(dt);
        match &mut self.clock {
            Some(clock) => {
                let before = clock();
                self.server.tick();
                let took = (clock() - before).max(0.0);
                self.ticked = (
                    self.ticked.0 + took,
                    self.ticked.1.max(took),
                    self.ticked.2 + 1,
                );
            }
            None => {
                self.server.tick();
            }
        }
        for seat in &mut self.seats {
            seat.client.frame(dt);
        }
        self.frames += 1;
    }

    pub(super) fn run(&mut self, seconds: f64) {
        for _ in 0..(seconds * RATE_HZ) as u32 {
            self.step();
        }
    }

    pub(super) fn until(
        &mut self,
        what: &str,
        seconds: f64,
        mut done: impl FnMut(&Self) -> bool,
    ) -> Result<f64, String> {
        let frames = (seconds * RATE_HZ) as u32;
        for frame in 0..frames {
            self.step();
            if done(self) {
                return Ok(f64::from(frame + 1) / RATE_HZ);
            }
        }
        Err(format!("{what} did not happen within {seconds} s"))
    }

    /// How far, at worst, any player is on another's screen from where
    /// their own screen has them, in metres.
    fn apart_m(&self) -> Option<f64> {
        let mut worst: f64 = 0.0;
        for seat in &self.seats {
            let own = seat.own(&self.frame)?;
            for other in &self.seats {
                if other.peer == seat.peer {
                    continue;
                }
                let nearest = other
                    .others(&self.frame)
                    .iter()
                    .map(|(east, north)| (east - own.0).hypot(north - own.1))
                    .fold(f64::INFINITY, f64::min);
                worst = worst.max(nearest);
            }
        }
        Some(worst)
    }

    /// How far, at worst, any player's own screen has them from where
    /// the server has them at this moment, in metres.
    pub(super) fn own_from_server_m(&self) -> f64 {
        let Some(eyes) = self.server.world().resource::<crate::Eyes>() else {
            return 0.0;
        };
        self.seats
            .iter()
            .filter_map(|seat| {
                let own = seat.own(&self.frame)?;
                let local = self.frame.to_local(eyes.of(seat.peer)?);
                Some((own.0 - local.x).hypot(own.1 + local.z))
            })
            .fold(0.0, f64::max)
    }

    /// Whether everyone but the player in one seat is on foot and
    /// sees this many others.
    pub(super) fn everyone_but(&self, seat: usize, others: usize) -> bool {
        self.seats.iter().enumerate().all(|(index, held)| {
            index == seat
                || (held.activity() == Some(PlayerActivity::OnFoot)
                    && lock(&held.shared).people.len() == others)
        })
    }

    pub(super) fn everyone_sees(&self, others: usize) -> bool {
        self.seats.iter().all(|seat| {
            seat.activity() == Some(PlayerActivity::OnFoot)
                && lock(&seat.shared).people.len() == others
        })
    }
}

/// Has the player in a seat press the use control.
pub(super) fn press(table: &mut Table, seat: usize) {
    lock(&table.seats[seat].shared).input.use_presses += 1;
}

/// Has the player in a seat walk straight to a place, in metres east and north of the start.
pub(super) fn walks(table: &mut Table, seat: usize, to: (f64, f64)) -> Result<(), String> {
    table.until("walking there", 40.0, |table| {
        let Some(at) = table.seats[seat].own(&table.frame) else {
            return false;
        };
        let (east, north) = (to.0 - at.0, to.1 - at.1);
        let far_m = east.hypot(north);
        let mut shared = lock(&table.seats[seat].shared);
        shared.input.heading_rad = east.atan2(north) as f32;
        shared.input.forward = if far_m < 0.3 { 0.0 } else { 0.6 };
        far_m < 0.3
    })?;
    table.run(0.8);
    Ok(())
}

pub(super) fn table(
    physics: Box<dyn PhysicsPort>,
    adjust: impl FnOnce(&mut PlayConfig),
) -> Result<Table, String> {
    table_on(&Coast::new()?, physics, adjust)
}

/// The same on a coast of the caller's choosing.
pub(super) fn table_on(
    coast: &Coast,
    physics: Box<dyn PhysicsPort>,
    adjust: impl FnOnce(&mut PlayConfig),
) -> Result<Table, String> {
    let mut server_ports = ServerPorts::null();
    server_ports.physics = physics;
    server_ports.geodata = Box::new(coast.geodata());
    let mut config = PlayConfig::free_play(coast.start, 0.0);
    let _ = config.rules.set("sea.waves", 0.0);
    adjust(&mut config);
    Ok(table_of(server_ports, config, LocalFrame::at(coast.start)))
}

/// The same on a set of server adapters, whose net is the table's own, for a session as
/// configured. Places are told from the middle of `frame`.
pub(super) fn table_of(
    mut server_ports: ServerPorts,
    config: PlayConfig,
    frame: LocalFrame,
) -> Table {
    let hub = NetHub::new(6);
    server_ports.net = Box::new(hub.server());
    let mut server = Server::new(server_ports, RATE_HZ);
    server.add_module(Box::new(PlayServer::new(config)));
    hub.set_quality(LinkQuality {
        delay_seconds: DELAY_SECONDS,
        loss: LOSS,
        ..LinkQuality::PERFECT
    });
    Table {
        hub,
        server,
        seats: Vec::new(),
        frame,
        frames: 0,
        clock: None,
        ticked: (0.0, 0.0, 0),
    }
}

/// Two players with a reach of interest of 10 m: one walks away until
/// the other is sent them no more, and comes back. Returns how far
/// apart they were when sight was lost.
fn out_of_reach(physics: Box<dyn PhysicsPort>) -> Result<(f64, u32), String> {
    let mut table = table(physics, |config| {
        let _ = config.rules.set("net.interest_m", REACH_M);
    })?;
    table.sit();
    table.sit();
    table.until("two players seeing each other", 30.0, |table| {
        table.everyone_sees(1)
    })?;
    lock(&table.seats[1].shared).input.forward = 1.0;
    table.until("one walking out of the other's reach", 20.0, |table| {
        table.everyone_sees(0)
    })?;
    let apart = match (
        table.seats[0].own(&table.frame),
        table.seats[1].own(&table.frame),
    ) {
        (Some(a), Some(b)) => (a.0 - b.0).hypot(a.1 - b.1),
        _ => return Err("someone lost sight of themselves".to_owned()),
    };
    {
        let mut shared = lock(&table.seats[1].shared);
        shared.input.heading_rad = std::f32::consts::PI;
    }
    table.until("their coming back into reach", 20.0, |table| {
        table.everyone_sees(1)
    })?;
    Ok((apart, table.frames))
}

/// Two players, one of whom leaps onto the other's head: they do not stay there. Returns the
/// frames it took. Nothing is solid on some adapters, and there nobody lands on anybody.
fn off_a_head(physics: Box<dyn PhysicsPort>) -> Result<u32, String> {
    if !physics.capabilities().collisions {
        return Ok(0);
    }
    let mut table = table(physics, |config| {
        let _ = config.rules.set("character.jump_height_m", LEAPS_M);
    })?;
    table.sit();
    table.sit();
    table.until("two players seeing each other", 30.0, |table| {
        table.everyone_sees(1)
    })?;
    table.run(1.0);
    // Where the server has a player in the frame.
    let at = |table: &Table, seat: usize| {
        let eyes = table.server.world().resource::<crate::Eyes>()?;
        Some(table.frame.to_local(eyes.of(table.seats[seat].peer)?))
    };
    let over = |table: &Table| {
        let (under, leaps) = (at(table, 0)?, at(table, 1)?);
        Some((
            leaps.y - under.y,
            (leaps.x - under.x).hypot(leaps.z - under.z),
        ))
    };
    {
        let mut shared = lock(&table.seats[1].shared);
        shared.input.forward = 1.0;
        shared.input.jump = true;
    }
    table.until("getting over somebody", 3.0, |table| {
        over(table).is_some_and(|(up_m, aside_m)| up_m > 1.0 && aside_m < 0.35)
    })?;
    {
        let mut shared = lock(&table.seats[1].shared);
        shared.input.forward = 0.0;
        shared.input.jump = false;
    }
    let mut stood_on = false;
    for _ in 0..(4.0 * RATE_HZ) as u32 {
        table.step();
        let is_on = over(&table).is_some_and(|(up_m, _)| (1.5..2.0).contains(&up_m));
        stood_on |= is_on && table.seats[1].activity() == Some(PlayerActivity::OnFoot);
    }
    let (up_m, aside_m) = over(&table).ok_or("someone lost sight of themselves")?;
    expect(stood_on && up_m.abs() < 0.3, || {
        format!("landed: {stood_on}; at the end {up_m:.1} m over them, {aside_m:.1} m aside")
    })?;
    Ok(table.frames)
}

/// Runs a shared session on the adapter `physics` makes and reports how
/// it went, or says what went wrong.
pub fn check_together(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<TogetherReport, String> {
    let mut table = table(physics(), |_| {})?;

    // Everyone joins and sees the other seven.
    for _ in 0..PLAYERS {
        table.sit();
    }
    table.until("everyone joining and seeing everyone else", 30.0, |table| {
        table.everyone_sees(PLAYERS - 1)
    })?;
    table.run(1.0);
    let began: Vec<(f64, f64)> = table
        .seats
        .iter()
        .filter_map(|seat| seat.own(&table.frame))
        .collect();
    expect(began.len() == PLAYERS, || {
        "a player does not know where they are".to_owned()
    })?;
    for (index, place) in began.iter().enumerate() {
        let alone = began
            .iter()
            .enumerate()
            .all(|(other, at)| other == index || (at.0 - place.0).hypot(at.1 - place.1) > 0.5);
        expect(alone, || {
            format!("two players began in the same place: {began:?}")
        })?;
    }
    let standing = table.apart_m().ok_or("someone lost sight of themselves")?;
    expect(standing < 0.05, || {
        format!("standing players are shown {standing:.2} m from where they are")
    })?;

    // Each walks their own way, north through east to south-east, and
    // is seen where they are.
    let carried_before: Vec<u64> = table
        .seats
        .iter()
        .map(|seat| table.hub.carried_bytes(seat.peer))
        .collect();
    for (index, seat) in table.seats.iter().enumerate() {
        let mut shared = lock(&seat.shared);
        shared.input.heading_rad = (index as f32 - 3.5) * 0.35;
        shared.input.forward = 1.0;
    }
    let answered_after_s = table.until("everyone seeing themselves move", 3.0, |table| {
        table.seats.iter().zip(&began).all(|(seat, from)| {
            seat.own(&table.frame)
                .is_some_and(|at| (at.0 - from.0).hypot(at.1 - from.1) > 0.05)
        })
    })?;
    let mut apart_walking_m: f64 = 0.0;
    let mut largest_step_m: f64 = 0.0;
    let mut before = table.seats[0].others(&table.frame);
    let mut own_from_server_m: f64 = 0.0;
    let mut own_largest_step_m: f64 = 0.0;
    let mut own_before = table.seats[0].own(&table.frame);
    for _ in 0..(WALK_SECONDS * RATE_HZ) as u32 {
        table.step();
        own_from_server_m = own_from_server_m.max(table.own_from_server_m());
        let own_now = table.seats[0].own(&table.frame);
        if let (Some(at), Some(was)) = (own_now, own_before) {
            own_largest_step_m = own_largest_step_m.max((at.0 - was.0).hypot(at.1 - was.1));
        }
        own_before = own_now;
        let now = table.seats[0].others(&table.frame);
        for (at, was) in now.iter().zip(&before) {
            largest_step_m = largest_step_m.max((at.0 - was.0).hypot(at.1 - was.1));
        }
        before = now;
        apart_walking_m =
            apart_walking_m.max(table.apart_m().ok_or("someone lost sight of themselves")?);
    }
    let bytes_per_second = table
        .seats
        .iter()
        .zip(&carried_before)
        .map(|(seat, before)| (table.hub.carried_bytes(seat.peer) - before) as f64)
        .sum::<f64>()
        / PLAYERS as f64
        / (WALK_SECONDS + answered_after_s);
    for seat in &table.seats {
        lock(&seat.shared).input.forward = 0.0;
    }
    table.run(1.5);
    let apart_standing_m = table.apart_m().ok_or("someone lost sight of themselves")?;
    let walked_m = table
        .seats
        .iter()
        .zip(&began)
        .filter_map(|(seat, from)| {
            seat.own(&table.frame)
                .map(|at| (at.0 - from.0).hypot(at.1 - from.1))
        })
        .fold(f64::INFINITY, f64::min);
    expect(walked_m > 4.0, || {
        format!("a player walked only {walked_m:.1} m in {WALK_SECONDS} s")
    })?;
    // Twice the delay at a walk is how far behind a player may be shown.
    expect(apart_walking_m < 2.5, || {
        format!("walking players were shown {apart_walking_m:.2} m from where they were")
    })?;
    expect(apart_standing_m < 0.05, || {
        format!("players who had stopped were shown {apart_standing_m:.2} m from where they were")
    })?;
    // A player's own step shows before the server can have answered,
    // their own figure stays near where the server has it, and it moves
    // without jumps.
    expect(answered_after_s < DELAY_SECONDS + 0.05, || {
        format!("a player's own step took {answered_after_s:.2} s to show")
    })?;
    expect(own_from_server_m < OWN_AHEAD_MOST_M, || {
        format!(
            "a walking player was shown {own_from_server_m:.2} m from where the server had them"
        )
    })?;
    expect(own_largest_step_m < STEP_MOST_M, || {
        format!("a player's own figure jumped {own_largest_step_m:.2} m between two frames")
    })?;

    // What reaches a client is a fraction of the whole world every tick,
    // and nobody is seen to jump although updates are lost.
    expect(bytes_per_second < BYTES_PER_SECOND_MOST, || {
        format!("each client was sent {bytes_per_second:.0} bytes a second")
    })?;
    expect(largest_step_m < STEP_MOST_M, || {
        format!("a walking player jumped {largest_step_m:.2} m between two frames")
    })?;

    // One leaves and one is cut off: the other six see five others.
    if let Some(mut seat) = table.seats.pop() {
        seat.client.ports_mut().net.disconnect(NetHub::SERVER);
    }
    if let Some(seat) = table.seats.pop() {
        table.hub.cut(seat.peer);
    }
    table.until("two players being seen to go", 5.0, |table| {
        table.everyone_sees(PLAYERS - 3)
    })?;

    // Someone new joins and is seen by all, and sees all.
    table.sit();
    table.until("a late player joining", 30.0, |table| {
        table.everyone_sees(PLAYERS - 2)
    })?;

    let (lost_sight_at_m, frames) = out_of_reach(physics())?;
    expect(
        lost_sight_at_m > REACH_M - 1.0 && lost_sight_at_m < REACH_M + 4.0,
        || format!("sight was lost {lost_sight_at_m:.1} m apart with a reach of {REACH_M} m"),
    )?;

    let on_a_head = off_a_head(physics())?;

    Ok(TogetherReport {
        players: PLAYERS,
        answered_after_s,
        apart_walking_m,
        own_from_server_m,
        own_largest_step_m,
        apart_standing_m,
        walked_m,
        bytes_per_second,
        largest_step_m,
        lost_sight_at_m,
        frames: table.frames + frames + on_a_head,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn eight_players_share_a_session_on_a_slow_link() {
        let report = check_together(|| Box::new(NullPhysics::new())).unwrap();
        assert_eq!(report.players, PLAYERS);
        assert!(report.bytes_per_second > 0.0, "{report:?}");
    }
}
