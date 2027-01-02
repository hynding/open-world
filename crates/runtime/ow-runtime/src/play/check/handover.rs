//! The headless check of two servers sharing one map.
//!
//! Two servers, each with its own half of the coast, its own slow
//! network and a player of its own, all within sight of the edge:
//! everyone is shown everyone, whichever server has them. A third
//! player walks east out of the first server's half: the first server
//! hands them to the second and tells their client to move, the client
//! connects there, and they walk on from where they were with what they
//! had. They walk back and are handed back. Then they drive the first
//! server's car over the edge and reverse it back: the car goes with
//! them each time, still moving, and the server they left has it no
//! more. They ride a motorcycle over, and fly the second server's
//! aeroplane back over the edge in the air. A handover with the wrong
//! key is not taken.

use super::together::{Seat, Table, table_on};
use super::{Coast, expect, lock};
use crate::play::PlayConfig;
use crate::{Handovers, ServerKey};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::DVec3;
use ow_null::NetHub;
use ow_port_net::{Delivery, NetPort};
use ow_port_physics::PhysicsPort;
use ow_session::{Appearance, Handover, Neighbour, PlayerActivity, ServerArea, StandIn};

/// How far east of the first server's start the edge between the two
/// halves runs, in metres.
pub(super) const EDGE_EAST_M: f64 = 15.0;
/// How far east of the first server's start the second server's own
/// start is, in metres.
const SECOND_START_EAST_M: f64 = 40.0;
/// How far each half reaches from the start, in radians: far more than
/// anyone walks.
const HALF_REACH_RAD: f64 = 0.01;
/// The key the two servers share.
const KEY: u64 = 0x5EED_0FAC_0A57;
/// The private number of the player who crosses.
pub(super) const CROSSER: u64 = 77;
/// The money of a player handed over in the last part of the check, in
/// cents: not what anyone starts with.
const CARRIED_CENTS: i64 = 12_345;
/// The most the crossing player may be away, between being told to
/// move and standing on the other server, in seconds.
const AWAY_MOST_S: f64 = 3.0;
/// The furthest the other server may put the player from where the
/// first had them, in metres: what they walked while the word
/// travelled.
const PUT_WITHIN_M: f64 = 1.5;

/// The furthest a player walking up to the edge may be shown, on the
/// other server, from where their own screen has them, in metres: the
/// delay to their own server, on to the other, and out to its players,
/// at a walk that their own screen leads.
const ACROSS_APART_MOST_M: f64 = 3.0;

/// Where the first server's car is parked, in metres east and north of
/// its start.
const CAR_AT_M: (f64, f64) = (3.5, 7.0);
/// Where the first server's motorcycle is parked, in metres east and
/// north of its start.
const BIKE_AT_M: (f64, f64) = (-5.5, 2.0);
/// The most a driver may be away, between being told to move and
/// being at the wheel on the other server, in seconds.
const DRIVEN_AWAY_MOST_S: f64 = 3.0;
/// The least share of its speed a car handed over must still have when
/// its driver is first told of it on the other server.
const SPEED_KEPT_LEAST: f32 = 0.5;
/// Where the second server's aeroplane is parked, in metres east and
/// north of the first server's start.
const PLANE_AT_M: (f64, f64) = (SECOND_START_EAST_M + 30.0, 0.0);
/// How high above the ground the aeroplane climbs before it is turned
/// for the edge, in metres.
const FLY_TURN_AT_M: f32 = 80.0;
/// The least height above the ground an aeroplane handed over in the
/// air must arrive with, in metres.
const FLOWN_ABOVE_LEAST_M: f32 = 40.0;
/// The private number of the player who stays on the first server.
pub(super) const CY: u64 = 78;
/// The private number of the player who stays on the second server.
pub(super) const BEN: u64 = 79;
/// How far ahead of the first server's clock the second's starts, in
/// seconds.
const CLOCKS_START_APART_S: f64 = 1_800.0;
/// The furthest apart the two servers' clocks may be once they have
/// heard from each other, in seconds of the world's time.
const CLOCKS_APART_MOST_S: f64 = 2.0;
/// The slowest a car may be going when handed over for its speed to be
/// compared, in metres per second.
const SPEED_WORTH_COMPARING_M_S: f32 = 2.0;

/// What the check of two servers measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HandoverReport {
    /// How many times the player was handed from one server to the
    /// other.
    pub handovers: u32,
    /// The longest the player was away between being told to move and
    /// standing on the other server, in seconds.
    pub away_s: f64,
    /// The furthest a server put the player from where the other had
    /// them, in metres.
    pub put_within_m: f64,
    /// How far east of the first server's start the player was when
    /// first handed over, in metres.
    pub handed_east_m: f64,
    /// The player's money on each server, in cents.
    pub money_cents: (i64, i64),
    /// What a player handed over with other than the starting money
    /// arrived with, in cents.
    pub carried_cents: i64,
    /// The furthest a player walking up to the edge was shown, to the
    /// players of the server on the other side, from where their own
    /// screen had them, in metres.
    pub across_apart_m: f64,
    /// How many times the player was handed over at the wheel.
    pub driven_handovers: u32,
    /// The longest the driver was away between being told to move and
    /// being at the wheel on the other server, in seconds.
    pub driven_away_s: f64,
    /// The least share of its speed the car still had when its driver
    /// was first told of it on the other server.
    pub speed_kept: f32,
    /// How many times the player was handed over riding a motorcycle.
    pub ridden_handovers: u32,
    /// How long the rider was away between being told to move and
    /// being on the motorcycle on the other server, in seconds.
    pub ridden_away_s: f64,
    /// The share of its speed the motorcycle still had when its rider
    /// was first told of it on the other server.
    pub ridden_speed_kept: f32,
    /// How many times the player was handed over flying an aeroplane.
    pub flown_handovers: u32,
    /// How long the pilot was away between being told to move and
    /// flying on the other server, in seconds.
    pub flown_away_s: f64,
    /// The share of its speed the aeroplane still had when its pilot was
    /// first told of it on the other server.
    pub flown_speed_kept: f32,
    /// How high above the ground the aeroplane was when its pilot was
    /// first told of it on the other server, in metres.
    pub flown_above_m: f32,
    /// How far apart the two servers' clocks were once they had heard
    /// from each other, in seconds of the world's time. They start half
    /// an hour apart.
    pub clocks_apart_s: f64,
}

/// The two servers, the links that carry handovers between them, and
/// which of them the crossing player is on.
pub(super) struct Pair {
    pub(super) servers: [Table; 2],
    /// Connections from one server's host to the other server, kept
    /// until what they carry has arrived.
    links: Vec<Box<dyn NetPort>>,
    /// The standing connection to each server from the other's host,
    /// over which each shows the other what is near the edge.
    standing: [Option<Box<dyn NetPort>>; 2],
    handovers: u32,
    /// The furthest a walker was shown, on the other server, from
    /// where their own screen had them, in metres.
    across_apart_m: f64,
}

impl Pair {
    /// Which server the crossing player's client is connected to, and
    /// its seat there.
    fn crosser(&self) -> Option<(usize, &Seat)> {
        self.servers.iter().enumerate().find_map(|(index, table)| {
            table
                .seats
                .iter()
                .find(|seat| seat.token == CROSSER)
                .map(|seat| (index, seat))
        })
    }

    /// One frame of both servers and everyone on them, and of the
    /// host's part: carrying handovers across and moving the clients
    /// that were told to move.
    pub(super) fn step(&mut self) {
        for table in &mut self.servers {
            table.step();
        }
        for from in 0..2 {
            let to = 1 - from;
            let outgoing = self.servers[from]
                .server
                .world_mut()
                .resource_mut::<Handovers>()
                .map(|handovers| std::mem::take(&mut handovers.outgoing))
                .unwrap_or_default();
            for handover in outgoing {
                // To the other server's own door, like any message.
                let mut link = self.servers[to].hub.join();
                let _ = link.broadcast(Delivery::ReliableOrdered, handover.bytes);
                self.links.push(Box::new(link));
                self.handovers += 1;
            }
            // What this server shows the other of its side of the edge.
            let across = self.servers[from]
                .server
                .world_mut()
                .resource_mut::<Handovers>()
                .map(|handovers| std::mem::take(&mut handovers.across))
                .unwrap_or_default();
            let speech = self.servers[from]
                .server
                .world_mut()
                .resource_mut::<Handovers>()
                .map(|handovers| std::mem::take(&mut handovers.speech))
                .unwrap_or_default();
            if !across.is_empty() && self.standing[to].is_none() {
                self.standing[to] = Some(Box::new(self.servers[to].hub.join()));
            }
            if let Some(link) = &mut self.standing[to] {
                for shown in across {
                    let _ = link.broadcast(Delivery::ReliableOrdered, shown.bytes);
                }
                for said in speech {
                    let _ = link.broadcast(Delivery::Unreliable, said.bytes);
                }
            }
            let told: Vec<usize> = self.servers[from]
                .seats
                .iter()
                .enumerate()
                .filter(|(_, seat)| seat.client.session().move_to.is_some())
                .map(|(index, _)| index)
                .collect();
            for index in told.into_iter().rev() {
                let mut seat = self.servers[from].seats.remove(index);
                seat.client.ports_mut().net.disconnect(NetHub::SERVER);
                let net = self.servers[to].hub.join();
                seat.peer = net.id();
                seat.client.move_to_server(Box::new(net));
                self.servers[to].seats.push(seat);
            }
        }
        for link in self
            .links
            .iter_mut()
            .chain(self.standing.iter_mut().flatten())
        {
            let _ = link.poll();
        }
    }

    pub(super) fn until(
        &mut self,
        what: &str,
        seconds: f64,
        mut done: impl FnMut(&Self) -> bool,
    ) -> Result<f64, String> {
        let frames = (seconds * super::RATE_HZ) as u32;
        for frame in 0..frames {
            self.step();
            if done(self) {
                return Ok(f64::from(frame + 1) / super::RATE_HZ);
            }
        }
        Err(format!("{what} did not happen within {seconds} s"))
    }

    pub(super) fn run(&mut self, seconds: f64) {
        for _ in 0..(seconds * super::RATE_HZ) as u32 {
            self.step();
        }
    }

    /// Where the crossing player's own screen has them, in metres east
    /// and north of the first server's start, when they are on foot on
    /// the given server.
    fn crosser_on(&self, server: usize) -> Option<(f64, f64)> {
        let (index, seat) = self.crosser()?;
        (index == server && seat.activity() == Some(PlayerActivity::OnFoot))
            .then(|| seat.own(&self.servers[0].frame))
            .flatten()
    }

    pub(super) fn set_heading(&self, heading_rad: f32, forward: f32) {
        if let Some((_, seat)) = self.crosser() {
            let mut shared = lock(&seat.shared);
            shared.input.heading_rad = heading_rad;
            shared.input.forward = forward;
        }
    }

    /// The crossing player's activity and speed in metres per second,
    /// as their client was last told, when they are on the given
    /// server.
    fn told_on(&self, server: usize) -> Option<(PlayerActivity, f32)> {
        let (index, seat) = self.crosser()?;
        if index != server {
            return None;
        }
        lock(&seat.shared)
            .status
            .as_ref()
            .map(|status| (status.activity, status.speed_m_s))
    }

    /// How many cars a server has in its world, its own and those its
    /// neighbour shows it.
    fn cars_on(&self, server: usize) -> usize {
        self.servers[server]
            .server
            .world()
            .iter::<Appearance>()
            .filter(|(_, appearance)| {
                matches!(
                    appearance,
                    Appearance::Figure {
                        kind: StandIn::Car,
                        ..
                    }
                )
            })
            .count()
    }

    fn press_use(&self) {
        if let Some((_, seat)) = self.crosser() {
            lock(&seat.shared).input.use_presses += 1;
        }
    }

    /// Gets the crossing player, standing by a car on the given
    /// server, to its wheel.
    pub(super) fn get_in(&mut self, server: usize) -> Result<(), String> {
        self.get_on(server, PlayerActivity::Driving)
    }

    /// Gets the crossing player, standing by a vehicle on the given
    /// server, into or onto it, so that they are `doing` what its
    /// riders do.
    fn get_on(&mut self, server: usize, doing: PlayerActivity) -> Result<(), String> {
        self.press_use();
        self.until("getting into or onto the vehicle", 3.0, |pair| {
            pair.told_on(server)
                .is_some_and(|(activity, _)| activity == doing)
        })
        .map_err(|error| {
            let status = self
                .crosser()
                .and_then(|(_, seat)| lock(&seat.shared).status.clone());
            format!(
                "{error}: they are told {:?}, {:?}",
                self.told_on(server),
                status.map(|status| status.prompt)
            )
        })
        .map(|_| ())
    }

    /// How many motorcycles and bicycles a server has in its world, its
    /// own and those its neighbour shows it.
    fn bikes_on(&self, server: usize) -> usize {
        self.servers[server]
            .server
            .world()
            .iter::<Appearance>()
            .filter(|(_, appearance)| {
                matches!(
                    appearance,
                    Appearance::Figure {
                        kind: StandIn::Bike,
                        ..
                    }
                )
            })
            .count()
    }

    /// Stops the car the crossing player drives on the given server
    /// and gets them out of it.
    pub(super) fn stop_and_get_out(&mut self, server: usize) -> Result<(), String> {
        if let Some((_, seat)) = self.crosser() {
            let mut shared = lock(&seat.shared);
            shared.input.forward = 0.0;
            shared.input.right = 0.0;
            shared.input.jump = true;
        }
        self.until("the car stopping", 30.0, |pair| {
            pair.told_on(server)
                .is_some_and(|(_, speed)| speed.abs() < 0.2)
        })?;
        if let Some((_, seat)) = self.crosser() {
            lock(&seat.shared).input.jump = false;
        }
        self.run(0.5);
        self.press_use();
        self.until("getting out of the car", 3.0, |pair| {
            pair.told_on(server)
                .is_some_and(|(activity, _)| activity == PlayerActivity::OnFoot)
        })
        .map(|_| ())
    }

    /// Drives the crossing player's car until the other server has
    /// them at its wheel: forwards and steered to the east, or straight
    /// back in reverse. Returns how long they were away, in seconds,
    /// and the share of its speed the car still had on arrival.
    pub(super) fn drive_across(&mut self, to: usize, reverse: bool) -> Result<(f64, f32), String> {
        self.go_across(to, reverse, PlayerActivity::Driving)
    }

    /// The same for any vehicle that goes over the edge with whoever
    /// is `doing` what its riders do.
    fn go_across(
        &mut self,
        to: usize,
        reverse: bool,
        doing: PlayerActivity,
    ) -> Result<(f64, f32), String> {
        let from = 1 - to;
        let frame = self.servers[0].frame;
        let mut before: Option<(f64, f64)> = None;
        let mut left_at_m_s = 0.0_f32;
        let mut frames = 0_u32;
        self.until("the driver being told to move", 60.0, |pair| {
            let Some((index, seat)) = pair.crosser() else {
                return false;
            };
            if index == to {
                return true;
            }
            if let Some((_, speed)) = pair.told_on(from) {
                left_at_m_s = speed;
            }
            // Steer by the way the car is seen to go, a few times a
            // second.
            frames += 1;
            let mut right = None;
            if !reverse && frames.is_multiple_of(6) {
                let here = seat.own(&frame);
                if let (Some(was), Some(now)) = (before, here) {
                    let (east, north) = (now.0 - was.0, now.1 - was.1);
                    right = Some(if east.hypot(north) < 0.05 {
                        1.0
                    } else {
                        // East is a quarter turn clockwise from north.
                        let off = std::f64::consts::FRAC_PI_2 - east.atan2(north);
                        (off * 1.5).clamp(-1.0, 1.0) as f32
                    });
                }
                before = here;
            }
            let mut shared = lock(&seat.shared);
            shared.input.forward = if reverse { -1.0 } else { 0.6 };
            if let Some(right) = right {
                shared.input.right = right;
            }
            false
        })?;
        let mut arrived_at_m_s = None;
        let away_s = self.until(
            "the driver being at the wheel again",
            20.0,
            |pair| match pair.told_on(to) {
                Some((activity, speed)) if activity == doing => {
                    arrived_at_m_s = Some(speed);
                    true
                }
                _ => false,
            },
        )?;
        let arrived_at_m_s = arrived_at_m_s.ok_or("the driver arrived without a speed")?;
        let kept = if left_at_m_s.abs() < SPEED_WORTH_COMPARING_M_S {
            1.0
        } else {
            arrived_at_m_s / left_at_m_s
        };
        Ok((away_s, kept))
    }

    /// The crossing player's height above the ground in metres, as
    /// their client was last told, when they are on the given server.
    fn above_on(&self, server: usize) -> Option<f32> {
        let (index, seat) = self.crosser()?;
        if index != server {
            return None;
        }
        lock(&seat.shared)
            .status
            .as_ref()
            .map(|status| status.above_m)
    }

    /// Takes the second server's aeroplane off with the crossing player
    /// in it, climbs, turns west and flies over the edge. Returns how
    /// long the pilot was away, in seconds, the share of its speed the
    /// aeroplane kept, and how high above the ground it arrived, in
    /// metres.
    fn fly_west(&mut self) -> Result<(f64, f32, f32), String> {
        let frame = self.servers[0].frame;
        if let Some((_, seat)) = self.crosser() {
            let mut shared = lock(&seat.shared);
            shared.input.forward = 1.0;
            shared.input.right = 0.0;
            shared.input.jump = true;
        }
        self.until("the aeroplane climbing away", 300.0, |pair| {
            pair.above_on(1).is_some_and(|above| above > FLY_TURN_AT_M)
        })?;
        // Bank left until it is seen to go west.
        if let Some((_, seat)) = self.crosser() {
            lock(&seat.shared).input.right = -1.0;
        }
        let mut before: Option<(f64, f64)> = None;
        let mut frames = 0_u32;
        self.until("the aeroplane turning west", 120.0, |pair| {
            frames += 1;
            if !frames.is_multiple_of(6) {
                return false;
            }
            let here = pair.crosser().and_then(|(_, seat)| seat.own(&frame));
            let was = std::mem::replace(&mut before, here);
            match (was, here) {
                (Some(was), Some(now)) => {
                    let course = (now.0 - was.0).atan2(now.1 - was.1);
                    ow_math::wrap_angle(course + std::f64::consts::FRAC_PI_2).abs() < 0.3
                }
                _ => false,
            }
        })?;
        if let Some((_, seat)) = self.crosser() {
            lock(&seat.shared).input.right = 0.0;
        }
        let mut left_at_m_s = 0.0_f32;
        self.until("the pilot being told to move", 180.0, |pair| {
            if let Some((_, speed)) = pair.told_on(1) {
                left_at_m_s = speed;
            }
            pair.crosser().is_some_and(|(index, _)| index == 0)
        })?;
        let mut arrived = None;
        // Until the first server has them they are told nothing new,
        // and what it first tells them must be that they fly: not that
        // they stand or fall where the aeroplane was.
        let mut otherwise = None;
        let away_s = self.until("the pilot flying again", 20.0, |pair| {
            match (pair.told_on(0), pair.above_on(0)) {
                (Some((PlayerActivity::Flying, speed)), Some(above)) => {
                    arrived = Some((speed, above));
                    true
                }
                (Some((activity, _)), _) if activity != PlayerActivity::Waiting => {
                    otherwise = otherwise.or(Some(activity));
                    false
                }
                _ => false,
            }
        });
        let away_s = away_s.map_err(|error| {
            format!(
                "{error}: they are told {:?}, {:?} m up, after {otherwise:?}",
                self.told_on(0),
                self.above_on(0)
            )
        })?;
        if let Some(activity) = otherwise {
            return Err(format!(
                "the pilot was told they were {activity:?} before they were flying again"
            ));
        }
        let (speed, above_m) = arrived.ok_or("the pilot arrived without a speed")?;
        let kept = if left_at_m_s.abs() < SPEED_WORTH_COMPARING_M_S {
            1.0
        } else {
            speed / left_at_m_s
        };
        Ok((away_s, kept, above_m))
    }

    /// Walks the crossing player to a place, in metres east and north
    /// of the first server's start.
    pub(super) fn walk_to(&mut self, place: (f64, f64), within_m: f64) -> Result<(), String> {
        let frame = self.servers[0].frame;
        self.until("walking to the car", 30.0, |pair| {
            let Some((_, seat)) = pair.crosser() else {
                return false;
            };
            let Some(own) = seat.own(&frame) else {
                return false;
            };
            let (east, north) = (place.0 - own.0, place.1 - own.1);
            let mut shared = lock(&seat.shared);
            if east.hypot(north) <= within_m {
                shared.input.forward = 0.0;
                return true;
            }
            shared.input.heading_rad = east.atan2(north) as f32;
            shared.input.forward = 1.0;
            false
        })
        .map(|_| ())
    }

    /// The moment in a server's world as it last told one of its
    /// players, in seconds since the start of 1970.
    fn world_seconds(&self, server: usize) -> Option<f64> {
        self.servers.get(server)?.seats.iter().find_map(|seat| {
            lock(&seat.shared)
                .status
                .as_ref()
                .map(|status| status.world_seconds)
        })
    }

    /// The names the player with this private number is told of on
    /// neighbouring servers, of those their screen has a figure for, in
    /// order.
    fn named_across(&self, token: u64) -> Vec<String> {
        let Some(seat) = self
            .servers
            .iter()
            .flat_map(|table| table.seats.iter())
            .find(|seat| seat.token == token)
        else {
            return Vec::new();
        };
        let snapshot = seat.client.snapshot();
        let mut names: Vec<String> = seat
            .client
            .session()
            .roster
            .across
            .iter()
            .filter(|(_, _, figure)| snapshot.entities.iter().any(|entity| entity.id == *figure))
            .map(|(name, _, _)| name.clone())
            .collect();
        names.sort();
        names
    }

    /// Waits until each of the three players is told the names of
    /// exactly those on the other server.
    fn until_named(&mut self, ada: &[&str], cy: &[&str], ben: &[&str]) -> Result<(), String> {
        let told = |pair: &Pair| {
            [
                pair.named_across(CROSSER),
                pair.named_across(CY),
                pair.named_across(BEN),
            ]
        };
        self.until("names being shown over the edge", 5.0, |pair| {
            let [a, c, b] = told(pair);
            a == ada && c == cy && b == ben
        })
        .map(|_| ())
        .map_err(|error| {
            let [a, c, b] = told(self);
            format!("{error}: Ada is told of {a:?}, Cy of {c:?} and Ben of {b:?}")
        })
    }

    fn money(&self) -> Option<i64> {
        let (_, seat) = self.crosser()?;
        lock(&seat.shared)
            .status
            .as_ref()
            .map(|status| status.money_cents)
    }

    /// Walks the crossing player until the other server has them.
    /// Returns how long they were away, in seconds, how far the new
    /// server put them from where the old one had them, in metres, and
    /// how far east they were when handed over, in metres.
    pub(super) fn cross(&mut self, to: usize, heading_rad: f32) -> Result<(f64, f64, f64), String> {
        self.set_heading(heading_rad, 1.0);
        let mut last = None;
        let mut across_apart_m: f64 = 0.0;
        self.until("the player being told to move", 30.0, |pair| {
            match pair.crosser() {
                Some((index, _)) if index == to => true,
                _ => {
                    last = pair.crosser_on(1 - to).or(last);
                    // Where the other server's players are shown the
                    // walker, against where the walker's own screen
                    // has them.
                    if let Some(own) = last {
                        for seat in &pair.servers[to].seats {
                            let nearest = seat
                                .others(&pair.servers[0].frame)
                                .iter()
                                .map(|at| (at.0 - own.0).hypot(at.1 - own.1))
                                .fold(f64::INFINITY, f64::min);
                            across_apart_m = across_apart_m.max(nearest);
                        }
                    }
                    false
                }
            }
        })?;
        self.across_apart_m = self.across_apart_m.max(across_apart_m);
        let from = last.ok_or("the player was never seen before the edge")?;
        let away_s = self.until("the player standing on the other server", 20.0, |pair| {
            pair.crosser_on(to).is_some()
        })?;
        let at = self
            .crosser_on(to)
            .ok_or("the player was lost on the way")?;
        Ok((away_s, (at.0 - from.0).hypot(at.1 - from.1), from.0))
    }
}

/// Two servers side by side on a coast, with nobody on them: the first
/// has everything west of the edge, the second everything east of it.
/// Returns them and the second's area.
pub(super) fn pair_on(
    coast: &Coast,
    physics: impl Fn() -> Box<dyn PhysicsPort>,
    adjust: impl Fn(&mut PlayConfig),
) -> Result<(Pair, ServerArea), String> {
    let mut halves: Option<(ServerArea, ServerArea)> = None;
    let mut first = table_on(coast, physics(), |config| {
        adjust(config);
        let frame = LocalFrame::at(config.start);
        let edge = Geodetic::from_ecef(frame.to_world(DVec3::new(EDGE_EAST_M, 0.0, 0.0)));
        let west = ServerArea {
            south_rad: config.start.latitude_rad - HALF_REACH_RAD,
            north_rad: config.start.latitude_rad + HALF_REACH_RAD,
            west_rad: config.start.longitude_rad - HALF_REACH_RAD,
            east_rad: edge.longitude_rad,
        };
        let east = ServerArea {
            west_rad: edge.longitude_rad,
            east_rad: config.start.longitude_rad + HALF_REACH_RAD,
            ..west
        };
        halves = Some((west, east));
        config.area = Some(west);
        config.neighbours = vec![Neighbour {
            name: "East".to_owned(),
            address: "east".to_owned(),
            area: east,
        }];
    })?;
    let (west, east) = halves.ok_or("the first server was not set up")?;
    let mut second = table_on(coast, physics(), |config| {
        adjust(config);
        let frame = LocalFrame::at(config.start);
        let mut start =
            Geodetic::from_ecef(frame.to_world(DVec3::new(SECOND_START_EAST_M, 0.0, 0.0)));
        start.height_m = 0.0;
        config.start = start;
        // This server's clock starts ahead of the other's.
        config.start_time = config.start_time.plus_seconds(CLOCKS_START_APART_S);
        config.area = Some(east);
        config.neighbours = vec![Neighbour {
            name: "West".to_owned(),
            address: "west".to_owned(),
            area: west,
        }];
    })?;
    first.server.world_mut().insert_resource(ServerKey(KEY));
    for (table, name) in [(&mut first, "West"), (&mut second, "East")] {
        table
            .server
            .world_mut()
            .insert_resource(crate::ServerName(name.to_owned()));
    }
    second.server.world_mut().insert_resource(ServerKey(KEY));
    // Positions are all measured from the first server's start.
    second.frame = first.frame;
    Ok((
        Pair {
            servers: [first, second],
            links: Vec::new(),
            standing: [None, None],
            handovers: 0,
            across_apart_m: 0.0,
        },
        east,
    ))
}

/// Runs the check of two servers on the given physics adapter.
pub fn check_handover(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<HandoverReport, String> {
    let (mut pair, east) = pair_on(&Coast::new()?, physics, |_| {})?;
    pair.servers[0].sit_as("Ada", CROSSER);
    pair.servers[0].sit_as("Cy", CY);
    pair.servers[1].sit_as("Ben", BEN);
    // Everyone is within sight of the edge, so each is shown the two
    // others whichever server has them.
    pair.until("everyone joining and seeing over the edge", 30.0, |pair| {
        pair.servers[0].everyone_sees(2) && pair.servers[1].everyone_sees(2)
    })?;
    pair.run(1.0);
    let money_before = pair.money().ok_or("the player has no status")?;
    // The servers started half an hour apart and now keep one clock,
    // which is the one that was ahead.
    let clocks_apart_s = match (pair.world_seconds(0), pair.world_seconds(1)) {
        (Some(west), Some(east)) => (west - east).abs(),
        _ => return Err("a server did not tell its players the time".to_owned()),
    };
    expect(clocks_apart_s < CLOCKS_APART_MOST_S, || {
        format!("the two servers' clocks were {clocks_apart_s:.1} s apart")
    })?;
    // Each is told who the figures over the edge are.
    pair.until_named(&["Ben"], &["Ben"], &["Ada", "Cy"])?;

    // East, over the edge.
    let (away_out_s, put_out_m, handed_east_m) = pair.cross(1, std::f32::consts::FRAC_PI_2)?;
    pair.set_heading(std::f32::consts::FRAC_PI_2, 0.0);
    pair.until("the two servers' players settling", 10.0, |pair| {
        pair.servers[1].everyone_sees(2) && pair.servers[0].everyone_sees(2)
    })
    .map_err(|error| format!("after the handover east: {error}"))?;
    let money_after = pair
        .money()
        .ok_or("the player has no status after moving")?;
    expect(pair.handovers == 1, || {
        format!("{} handovers were made for one crossing", pair.handovers)
    })?;
    expect(handed_east_m > EDGE_EAST_M, || {
        format!("the player was handed over {handed_east_m:.1} m east, before the edge")
    })?;
    expect(money_after == money_before, || {
        format!("the player had {money_before} cents and arrived with {money_after}")
    })?;
    let welcomed = pair
        .crosser()
        .and_then(|(_, seat)| seat.client.session().welcome.clone())
        .ok_or("the other server did not welcome the player")?;
    expect(welcomed.name == "Ada", || {
        format!("the player arrived as {:?}", welcomed.name)
    })?;
    // Ada is a member here now, and someone over the edge to Cy.
    pair.until_named(&["Cy"], &["Ada", "Ben"], &["Cy"])?;

    // And back west.
    let (away_back_s, put_back_m, _) = pair.cross(0, -std::f32::consts::FRAC_PI_2)?;
    pair.set_heading(-std::f32::consts::FRAC_PI_2, 0.0);
    pair.until("the first server's players settling", 10.0, |pair| {
        pair.servers[0].everyone_sees(2) && pair.servers[1].everyone_sees(2)
    })
    .map_err(|error| format!("after the handover back: {error}"))?;
    expect(pair.handovers == 2, || {
        format!("{} handovers were made for there and back", pair.handovers)
    })?;

    // Someone standing a little past the edge is not passed to and fro.
    pair.run(3.0);
    expect(pair.handovers == 2, || {
        format!(
            "{} handovers: a player who stood still was passed on",
            pair.handovers
        )
    })?;

    // At the wheel: east over the edge in the first server's car, which
    // goes too. Each server has a car of its own, stands it where both
    // servers' players see it, and shows the other its own: two cars on
    // each, however they are shared out. A car that stayed behind when
    // its driver was handed over would be a third.
    expect(pair.cars_on(0) == 2 && pair.cars_on(1) == 2, || {
        format!(
            "the servers began with {} and {} cars",
            pair.cars_on(0),
            pair.cars_on(1)
        )
    })?;
    pair.walk_to(CAR_AT_M, 2.0)?;
    pair.get_in(0)?;
    let (driven_out_s, kept_out) = pair
        .drive_across(1, false)
        .map_err(|error| format!("driving east: {error}"))?;
    expect(pair.handovers == 3, || {
        format!("{} handovers after driving over the edge", pair.handovers)
    })?;
    pair.stop_and_get_out(1)?;
    pair.run(1.5);
    expect(pair.cars_on(0) == 2 && pair.cars_on(1) == 2, || {
        format!(
            "after a car was driven east the servers have {} and {} cars",
            pair.cars_on(0),
            pair.cars_on(1)
        )
    })?;
    let money_driven = pair.money().ok_or("the driver has no status")?;
    expect(money_driven == money_before, || {
        format!("the driver had {money_before} cents and arrived with {money_driven}")
    })?;

    // And back, in reverse.
    pair.get_in(1)?;
    let (driven_back_s, kept_back) = pair
        .drive_across(0, true)
        .map_err(|error| format!("reversing west: {error}"))?;
    expect(pair.handovers == 4, || {
        format!("{} handovers after reversing back", pair.handovers)
    })?;
    pair.stop_and_get_out(0)?;
    pair.run(1.5);
    expect(pair.cars_on(0) == 2 && pair.cars_on(1) == 2, || {
        format!(
            "after the car was driven back the servers have {} and {} cars",
            pair.cars_on(0),
            pair.cars_on(1)
        )
    })?;
    let driven_away_s = driven_out_s.max(driven_back_s);
    let speed_kept = kept_out.min(kept_back);
    expect(driven_away_s < DRIVEN_AWAY_MOST_S, || {
        format!("the driver was away {driven_away_s:.2} s between the servers")
    })?;
    expect(speed_kept >= SPEED_KEPT_LEAST, || {
        format!("a car handed over kept {speed_kept:.2} of its speed")
    })?;

    // Riding: east over the edge on the first server's motorcycle, which
    // goes too. Each server begins with a motorcycle and a bicycle.
    let handovers = pair.handovers;
    let bikes = (pair.bikes_on(0), pair.bikes_on(1));
    expect(bikes.0 >= 1, || {
        "the first server has no motorcycle to ride".to_owned()
    })?;
    pair.walk_to(BIKE_AT_M, 1.5)?;
    pair.get_on(0, PlayerActivity::Riding)?;
    let (ridden_away_s, ridden_speed_kept) = pair
        .go_across(1, false, PlayerActivity::Riding)
        .map_err(|error| format!("riding east: {error}"))?;
    let ridden_handovers = pair.handovers - handovers;
    expect(ridden_handovers == 1, || {
        format!("{ridden_handovers} handovers after riding over the edge")
    })?;
    pair.stop_and_get_out(1)?;
    pair.run(1.5);
    expect(
        pair.bikes_on(0) == bikes.0 && pair.bikes_on(1) == bikes.1 && bikes.0 == bikes.1,
        || {
            format!(
                "the servers had {} and {} motorcycles and bicycles; after one was ridden east they have {} and {}",
                bikes.0,
                bikes.1,
                pair.bikes_on(0),
                pair.bikes_on(1)
            )
        },
    )?;
    expect(ridden_away_s < DRIVEN_AWAY_MOST_S, || {
        format!("the rider was away {ridden_away_s:.2} s between the servers")
    })?;
    expect(ridden_speed_kept >= SPEED_KEPT_LEAST, || {
        format!("a motorcycle handed over kept {ridden_speed_kept:.2} of its speed")
    })?;
    let money_ridden = pair.money().ok_or("the rider has no status")?;
    expect(money_ridden == money_before, || {
        format!("the rider had {money_before} cents and arrived with {money_ridden}")
    })?;

    // A handover without the key is not taken: the player it names
    // starts as anyone new does.
    let forged = Handover {
        token: 99,
        name: "Eve".to_owned(),
        latitude_rad: pair.servers[1]
            .server
            .world()
            .resource::<crate::Eyes>()
            .and_then(|eyes| eyes.of(pair.servers[1].seats.first()?.peer))
            .map_or(0.0, |place| Geodetic::from_ecef(place).latitude_rad)
            + 5.0e-6,
        longitude_rad: east.west_rad + 1.0e-5,
        facing_rad: 0.0,
        health: 1.0,
        money_cents: 99_999,
        belongings: Vec::new(),
        stolen: Vec::new(),
        in_use: Vec::new(),
        errand: None,
        work: ow_session::KeptWork::default(),
        regard: Vec::new(),
        met: Vec::new(),
        stunts: ow_session::KeptStunts::default(),
        homes: Vec::new(),
        company: Vec::new(),
        missions: ow_session::KeptMissions::default(),
        car: None,
        ride: None,
        group: None,
        rides_with: 0,
        unheard: ow_session::Unheard::default(),
    };
    let mut link = pair.servers[1].hub.join();
    let _ = link.broadcast(Delivery::ReliableOrdered, forged.encode(KEY + 1));
    pair.links.push(Box::new(link));
    pair.run(1.0);
    pair.servers[1].sit_as("Eve", 99);
    pair.until("the forger joining", 20.0, |pair| {
        pair.servers[1].everyone_sees(3) && pair.servers[0].everyone_sees(3)
    })?;
    pair.run(1.0);
    let forger_money = pair.servers[1]
        .seats
        .iter()
        .find(|seat| seat.token == 99)
        .and_then(|seat| lock(&seat.shared).status.as_ref().map(|s| s.money_cents))
        .ok_or("the forger has no status")?;
    expect(forger_money == money_before, || {
        format!("a handover with the wrong key was taken: {forger_money} cents")
    })?;

    // One with the key is: the player it names arrives with the money
    // it says, not what a new player starts with.
    let rich = Handover {
        token: 98,
        name: "Dee".to_owned(),
        money_cents: CARRIED_CENTS,
        ..forged.clone()
    };
    let mut link = pair.servers[1].hub.join();
    let _ = link.broadcast(Delivery::ReliableOrdered, rich.encode(KEY));
    pair.links.push(Box::new(link));
    pair.run(1.0);
    pair.servers[1].sit_as("Dee", 98);
    pair.until("the handed player joining", 20.0, |pair| {
        pair.servers[1].everyone_sees(4) && pair.servers[0].everyone_sees(4)
    })?;
    pair.run(1.0);
    let carried_cents = pair.servers[1]
        .seats
        .iter()
        .find(|seat| seat.token == 98)
        .and_then(|seat| lock(&seat.shared).status.as_ref().map(|s| s.money_cents))
        .ok_or("the handed player has no status")?;
    expect(carried_cents == CARRIED_CENTS, || {
        format!("a player handed over with {CARRIED_CENTS} cents arrived with {carried_cents}")
    })?;

    // Flying: the second server's aeroplane takes off, turns and goes
    // west over the edge in the air. It arrives flying, as high and as
    // fast as it left.
    let before_flight = pair.handovers;
    pair.walk_to(PLANE_AT_M, 4.0)?;
    pair.get_on(1, PlayerActivity::Flying)?;
    let (flown_away_s, flown_speed_kept, flown_above_m) = pair
        .fly_west()
        .map_err(|error| format!("flying west: {error}"))?;
    let flown_handovers = pair.handovers - before_flight;
    expect(flown_handovers == 1, || {
        format!("{flown_handovers} handovers after flying over the edge")
    })?;
    expect(flown_away_s < DRIVEN_AWAY_MOST_S, || {
        format!("the pilot was away {flown_away_s:.2} s between the servers")
    })?;
    expect(flown_speed_kept >= SPEED_KEPT_LEAST, || {
        format!("an aeroplane handed over kept {flown_speed_kept:.2} of its speed")
    })?;
    expect(flown_above_m >= FLOWN_ABOVE_LEAST_M, || {
        format!("an aeroplane handed over in the air arrived {flown_above_m:.1} m up")
    })?;
    // It flies on.
    pair.run(3.0);
    expect(
        pair.told_on(0)
            .is_some_and(|(activity, _)| activity == PlayerActivity::Flying)
            && pair
                .above_on(0)
                .is_some_and(|above| above >= FLOWN_ABOVE_LEAST_M),
        || {
            format!(
                "three seconds after it was handed over the aeroplane was {:?}, {:?} m up",
                pair.told_on(0),
                pair.above_on(0)
            )
        },
    )?;

    let away_s = away_out_s.max(away_back_s);
    let put_within_m = put_out_m.max(put_back_m);
    expect(away_s < AWAY_MOST_S, || {
        format!("the player was away {away_s:.2} s between the servers")
    })?;
    expect(put_within_m < PUT_WITHIN_M, || {
        format!("a server put the player {put_within_m:.2} m from where the other had them")
    })?;
    expect(pair.across_apart_m < ACROSS_APART_MOST_M, || {
        format!(
            "a walker was shown {:.2} m from where they were to the players over the edge",
            pair.across_apart_m
        )
    })?;
    Ok(HandoverReport {
        handovers,
        away_s,
        put_within_m,
        handed_east_m,
        money_cents: (money_before, money_after),
        carried_cents,
        across_apart_m: pair.across_apart_m,
        driven_handovers: handovers - 2,
        ridden_handovers,
        ridden_away_s,
        ridden_speed_kept,
        flown_handovers,
        flown_away_s,
        flown_speed_kept,
        flown_above_m,
        driven_away_s,
        speed_kept,
        clocks_apart_s,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_player_walks_from_one_server_to_the_next_and_back() {
        let report = check_handover(|| Box::new(ow_null::NullPhysics::new())).unwrap();
        assert_eq!(report.handovers, 4, "{report:?}");
        assert_eq!(report.driven_handovers, 2, "{report:?}");
        assert_eq!(report.ridden_handovers, 1, "{report:?}");
        assert_eq!(report.flown_handovers, 1, "{report:?}");
        assert_eq!(report.carried_cents, CARRIED_CENTS, "{report:?}");
    }
}
