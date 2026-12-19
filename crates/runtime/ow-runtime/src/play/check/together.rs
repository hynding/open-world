//! The headless check of several players in one session.
//!
//! One server and eight clients on an in-process network that is as
//! slow as a real one: every message takes 150 ms each way and one
//! unreliable message in fifty is lost. Everyone joins and sees the
//! other seven. Each walks their own way and is seen by the others
//! where the server has them. One leaves, one is cut off, and a new
//! player joins; each is seen to go or to come.

use super::{Coast, RATE_HZ, Scripted, Shared, expect, lock};
use crate::play::{PlayConfig, PlayServer};
use crate::{Client, ClientPorts, Server, ServerPorts};
use ow_geo::LocalFrame;
use ow_null::{LinkQuality, NetHub};
use ow_ocean::Ocean;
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
    /// How far each player walked, in metres, at least.
    pub walked_m: f64,
    /// What reached each client while everyone walked, in bytes per
    /// second, on average.
    pub bytes_per_second: f64,
    /// How many frames the session took.
    pub frames: u32,
}

/// One player's end of the session.
struct Seat {
    client: Client,
    shared: Arc<Mutex<Shared>>,
    peer: PeerId,
}

impl Seat {
    /// Where this player's own screen has them: metres east and north.
    fn own(&self, frame: &LocalFrame) -> Option<(f64, f64)> {
        let place = lock(&self.shared).followed?;
        let local = frame.to_local(place.to_ecef());
        Some((local.x, -local.z))
    }

    /// Where this player's screen has everyone else.
    fn others(&self, frame: &LocalFrame) -> Vec<(f64, f64)> {
        lock(&self.shared)
            .people
            .iter()
            .map(|place| {
                let local = frame.to_local(place.to_ecef());
                (local.x, -local.z)
            })
            .collect()
    }

    fn activity(&self) -> Option<PlayerActivity> {
        lock(&self.shared)
            .status
            .as_ref()
            .map(|status| status.activity)
    }
}

/// A server and its players on one hub.
struct Table {
    hub: NetHub,
    server: Server,
    seats: Vec<Seat>,
    frame: LocalFrame,
    frames: u32,
}

impl Table {
    fn sit(&mut self) {
        let net = self.hub.join();
        let peer = net.id();
        let mut ports = ClientPorts::null();
        ports.net = Box::new(net);
        let mut client = Client::new(ports);
        let shared = Arc::new(Mutex::new(Shared::default()));
        client.add_module(Box::new(Scripted(shared.clone())));
        self.seats.push(Seat {
            client,
            shared,
            peer,
        });
    }

    fn step(&mut self) {
        let dt = 1.0 / RATE_HZ;
        self.hub.advance(dt);
        self.server.tick();
        for seat in &mut self.seats {
            seat.client.frame(dt);
        }
        self.frames += 1;
    }

    fn run(&mut self, seconds: f64) {
        for _ in 0..(seconds * RATE_HZ) as u32 {
            self.step();
        }
    }

    fn until(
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

    fn everyone_sees(&self, others: usize) -> bool {
        self.seats.iter().all(|seat| {
            seat.activity() == Some(PlayerActivity::OnFoot)
                && lock(&seat.shared).people.len() == others
        })
    }
}

/// Runs a shared session on the adapter `physics` makes and reports how
/// it went, or says what went wrong.
pub fn check_together(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<TogetherReport, String> {
    let coast = Coast::new()?;
    let hub = NetHub::new(6);
    let mut server_ports = ServerPorts::null();
    server_ports.physics = physics();
    server_ports.geodata = Box::new(coast.geodata());
    server_ports.net = Box::new(hub.server());
    let mut server = Server::new(server_ports, RATE_HZ);
    let mut config = PlayConfig::free_play(coast.start, 0.0);
    config.ocean = Ocean::calm(0.0);
    server.add_module(Box::new(PlayServer::new(config)));
    let mut table = Table {
        hub,
        server,
        seats: Vec::new(),
        frame: LocalFrame::at(coast.start),
        frames: 0,
    };
    table.hub.set_quality(LinkQuality {
        delay_seconds: DELAY_SECONDS,
        loss: LOSS,
    });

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
    for _ in 0..(WALK_SECONDS * RATE_HZ) as u32 {
        table.step();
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
    expect(answered_after_s < 2.0 * DELAY_SECONDS + 0.25, || {
        format!("a player's own step took {answered_after_s:.2} s to show")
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

    Ok(TogetherReport {
        players: PLAYERS,
        answered_after_s,
        apart_walking_m,
        apart_standing_m,
        walked_m,
        bytes_per_second,
        frames: table.frames,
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
