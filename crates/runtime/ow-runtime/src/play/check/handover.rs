//! The headless check of two servers sharing one map.
//!
//! Two servers, each with its own half of the coast, its own slow
//! network and a player of its own, all within sight of the edge:
//! everyone is shown everyone, whichever server has them. A third
//! player walks east out of the first server's half: the first server
//! hands them to the second and tells their client to move, the client
//! connects there, and they walk on from where they were with what they
//! had. They walk back and are handed back. A handover with the wrong
//! key is not taken.

use super::together::{Seat, Table, table};
use super::{expect, lock};
use crate::{Handovers, ServerKey};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::DVec3;
use ow_null::NetHub;
use ow_port_net::{Delivery, NetPort};
use ow_port_physics::PhysicsPort;
use ow_session::{Handover, Neighbour, PlayerActivity, ServerArea};

/// How far east of the first server's start the edge between the two
/// halves runs, in metres.
const EDGE_EAST_M: f64 = 15.0;
/// How far east of the first server's start the second server's own
/// start is, in metres.
const SECOND_START_EAST_M: f64 = 40.0;
/// How far each half reaches from the start, in radians: far more than
/// anyone walks.
const HALF_REACH_RAD: f64 = 0.01;
/// The key the two servers share.
const KEY: u64 = 0x5EED_0FAC_0A57;
/// The private number of the player who crosses.
const CROSSER: u64 = 77;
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
}

/// The two servers, the links that carry handovers between them, and
/// which of them the crossing player is on.
struct Pair {
    servers: [Table; 2],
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
    fn step(&mut self) {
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
            if !across.is_empty() && self.standing[to].is_none() {
                self.standing[to] = Some(Box::new(self.servers[to].hub.join()));
            }
            if let Some(link) = &mut self.standing[to] {
                for shown in across {
                    let _ = link.broadcast(Delivery::ReliableOrdered, shown.bytes);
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

    fn until(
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

    fn run(&mut self, seconds: f64) {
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

    fn set_heading(&self, heading_rad: f32, forward: f32) {
        if let Some((_, seat)) = self.crosser() {
            let mut shared = lock(&seat.shared);
            shared.input.heading_rad = heading_rad;
            shared.input.forward = forward;
        }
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
    fn cross(&mut self, to: usize, heading_rad: f32) -> Result<(f64, f64, f64), String> {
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

/// Runs the check of two servers on the given physics adapter.
pub fn check_handover(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<HandoverReport, String> {
    let mut halves: Option<(ServerArea, ServerArea)> = None;
    let mut first = table(physics(), |config| {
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
    let mut second = table(physics(), |config| {
        let frame = LocalFrame::at(config.start);
        let mut start =
            Geodetic::from_ecef(frame.to_world(DVec3::new(SECOND_START_EAST_M, 0.0, 0.0)));
        start.height_m = 0.0;
        config.start = start;
        config.area = Some(east);
        config.neighbours = vec![Neighbour {
            name: "West".to_owned(),
            address: "west".to_owned(),
            area: west,
        }];
    })?;
    first.server.world_mut().insert_resource(ServerKey(KEY));
    second.server.world_mut().insert_resource(ServerKey(KEY));
    // Positions are all measured from the first server's start.
    second.frame = first.frame;

    first.sit_as("Ada", CROSSER);
    first.sit_as("Cy", 78);
    second.sit_as("Ben", 79);
    let mut pair = Pair {
        servers: [first, second],
        links: Vec::new(),
        standing: [None, None],
        handovers: 0,
        across_apart_m: 0.0,
    };
    // Everyone is within sight of the edge, so each is shown the two
    // others whichever server has them.
    pair.until("everyone joining and seeing over the edge", 30.0, |pair| {
        pair.servers[0].everyone_sees(2) && pair.servers[1].everyone_sees(2)
    })?;
    pair.run(1.0);
    let money_before = pair.money().ok_or("the player has no status")?;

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
        handovers: pair.handovers,
        away_s,
        put_within_m,
        handed_east_m,
        money_cents: (money_before, money_after),
        carried_cents,
        across_apart_m: pair.across_apart_m,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_player_walks_from_one_server_to_the_next_and_back() {
        let report = check_handover(|| Box::new(ow_null::NullPhysics::new())).unwrap();
        assert_eq!(report.handovers, 2, "{report:?}");
        assert_eq!(report.carried_cents, CARRIED_CENTS, "{report:?}");
    }
}
