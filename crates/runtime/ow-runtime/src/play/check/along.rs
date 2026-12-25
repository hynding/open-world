//! The headless check that people who are hired go wherever the player goes.
//!
//! A session carried on from a save has the two who were along in it, and
//! keeps them in its own save. One of them gets on a motorcycle behind the
//! player and the other is left standing; both go out in the boat, and come
//! ashore with the player. Both take the bus with the player, who pays for
//! three, and get off with them. Last, one crosses to a neighbouring server
//! in the player's car, with what the player holds seen from there first, and the server they left has them no more.

use super::handover::{CROSSER, EDGE_EAST_M, pair_on};
use super::strike::resource;
use super::traversal::walk_to;
use super::{BUS_ROAD_EAST_M, BUS_ROAD_WIDTH_M, BUS_STOPS_NORTH_M, Coast, Session, expect};
use crate::play::CompanyWatch;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity::{Boating, OnBus, OnFoot, Riding};
use ow_session::{Appearance, KeptCompanion, Replicated, SaveGame};

/// Who is along in the save: two numbers that nobody on the streets has.
const IDS: [u64; 2] = [0x0A11_0A11, 0x0B0B_0B0B];
/// How much longer they are paid for in the save, in seconds.
const LEFT_S: f32 = 1_800.0;
/// The money the player has in the save, in cents.
const MONEY_CENTS: i64 = 50_000;
/// Where the motorcycle is, in metres east and north of the start.
const BIKE_AT_M: (f64, f64) = (-5.5, 2.0);
/// Where the boat is, in metres east and north of the start.
const BOAT_AT_M: (f64, f64) = (0.0, -78.0);
/// Where the first server's car is, in metres east and north of its start.
const CAR_AT_M: (f64, f64) = (3.5, 7.0);
/// The longest a bus may be in coming, in seconds.
const WAIT_SECONDS: f64 = 240.0;
/// The longest a ride from one stop to the next may take, in seconds.
const RIDE_SECONDS: f64 = 90.0;
/// How near the player everyone who gets out with them is, in metres.
const GETS_OUT_WITHIN_M: f64 = 6.0;

/// What the check of company on the way measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AlongReport {
    /// What the bus cost for everyone, in cents.
    pub fares_cents: i64,
    /// How far from the player the last to get off the bus was, in metres.
    pub got_off_m: f64,
    /// How much of the time paid for was left at the end of the bus ride, in
    /// seconds.
    pub left_s: f32,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// A save with company in it.
fn save_with_company(
    physics: Box<dyn PhysicsPort>,
    ids: &[u64],
) -> Result<(SaveGame, u32), String> {
    let mut session = Session::start(physics, Coast::new()?, |_| {})?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    session.run("the game being kept", 3.0)?;
    let mut save: SaveGame = resource(&session);
    save.money_cents = MONEY_CENTS;
    save.company = ids
        .iter()
        .map(|id| KeptCompanion {
            id: *id,
            left_s: LEFT_S,
        })
        .collect();
    Ok((save, session.frames))
}

/// How many are along on foot, and how many sit in what a player rides.
fn counts(session: &Session) -> (usize, usize) {
    let seen: CompanyWatch = resource(session);
    (seen.along.len(), seen.in_cars)
}

fn expect_counts(session: &Session, when: &str, wanted: (usize, usize)) -> Result<(), String> {
    let seen = counts(session);
    expect(seen == wanted, || {
        format!("{when} {seen:?} were on foot and aboard, not {wanted:?}")
    })
}

/// On the motorcycle and in the boat.
fn ride_and_sail(session: &mut Session) -> Result<(), String> {
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    session.run("whoever was along being there", 1.0)?;
    expect_counts(session, "carried on from the save", (2, 0))?;
    walk_to(session, "walking to the motorcycle", BIKE_AT_M, 2.0, 60.0)?;
    session.run("them catching up", 2.0)?;
    session.set(|input| input.use_presses += 1);
    session.until("getting on the motorcycle", 3.0, |m| m.activity == Riding)?;
    session.run("one of them getting on", 0.5)?;
    expect_counts(session, "on the motorcycle", (1, 1))?;
    session.set(|input| input.use_presses += 1);
    session.until("getting off", 3.0, |m| m.activity == OnFoot)?;
    session.run("them getting off", 0.5)?;
    expect_counts(session, "off the motorcycle", (2, 0))?;

    walk_to(session, "going down to the boat", BOAT_AT_M, 2.5, 180.0)?;
    session.run("them catching up", 3.0)?;
    session.set(|input| input.use_presses += 1);
    session.until("getting into the boat", 3.0, |m| m.activity == Boating)?;
    session.run("them getting in", 0.5)?;
    expect_counts(session, "in the boat", (0, 2))?;
    // Overboard they are with the player still, and ashore they stand by.
    session.set(|input| input.use_presses += 1);
    session.until("getting out of the boat", 5.0, |m| m.activity != Boating)?;
    walk_to(session, "coming ashore", (0.0, -40.0), 2.5, 180.0)?;
    session.until("standing on the beach", 20.0, |m| m.activity == OnFoot)?;
    session.run("them coming ashore", 1.0)?;
    expect_counts(session, "ashore", (2, 0))
}

/// From one bus stop to the next. Returns what it cost in cents, and how far
/// from the player the last of them got off, in metres.
fn take_the_bus(session: &mut Session) -> Result<(i64, f64), String> {
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    let edge_m = BUS_ROAD_EAST_M + f64::from(BUS_ROAD_WIDTH_M) * 0.5;
    let stop = (edge_m + 1.0, BUS_STOPS_NORTH_M[0] - 1.0);
    walk_to(session, "walking to the bus stop", stop, 0.5, 60.0)?;
    let mut waited_s = 0.0;
    while !session.status().prompt.contains("get on the bus") {
        expect(waited_s < WAIT_SECONDS, || "no bus came".to_owned())?;
        session.run("waiting for a bus", 0.5)?;
        waited_s += 0.5;
    }
    let had_cents = session.status().money_cents;
    session.set(|input| input.use_presses += 1);
    let on = session.until("getting on the bus", 1.0, |m| m.activity == OnBus)?;
    session.run("them getting on", 0.5)?;
    expect_counts(session, "on the bus", (0, 2))?;
    let cost_cents = had_cents - session.status().money_cents;
    session.until("the bus setting off", 30.0, |m| m.distance_m(&on) > 20.0)?;
    session.set(|input| input.use_presses += 1);
    session.until("riding to the next stop", RIDE_SECONDS, |m| {
        m.activity == OnFoot
    })?;
    let at = session.run("them getting off", 0.5)?;
    expect_counts(session, "off the bus", (2, 0))?;
    let farthest_m = resource::<CompanyWatch>(session)
        .along
        .iter()
        .map(|place| {
            let local = session.frame.to_local(place.to_ecef());
            (local.x - at.east_m).hypot(-local.z - at.north_m)
        })
        .fold(0.0, f64::max);
    Ok((cost_cents, farthest_m))
}

/// Takes people who are hired about on `physics` and reports how it went, or
/// says what went wrong. `physics` is asked for an adapter five times.
pub fn check_along(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<AlongReport, String> {
    let (save, mut frames) = save_with_company(physics(), &IDS)?;
    let mut session = Session::start(physics(), Coast::new()?, |config| {
        config.load = Some(save.clone());
    })?;
    ride_and_sail(&mut session)?;
    frames += session.frames;
    drop(session);

    let mut coast = Coast::new()?;
    coast.bus_road = true;
    let mut session = Session::start(physics(), coast, |config| {
        config.set_local_hour(12.0);
        config.load = Some(save.clone());
        for (rule, value) in [
            ("time.fixed_hour", 12.0),
            ("traffic.density", 1.0),
            ("traffic.stops_per_bus", 1.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    let (fares_cents, got_off_m) = take_the_bus(&mut session)?;
    expect(fares_cents > 0 && fares_cents % 3 == 0, || {
        format!("three people paid {fares_cents} cents")
    })?;
    expect(got_off_m < GETS_OUT_WITHIN_M, || {
        format!("someone got off {got_off_m:.1} m from the player")
    })?;
    session.run("the game being kept", 3.0)?;
    let kept: SaveGame = resource(&session);
    let left_s = kept.company.iter().map(|c| c.left_s).fold(LEFT_S, f32::min);
    expect(
        kept.company.len() == 2
            && kept.company.iter().all(|c| IDS.contains(&c.id))
            && left_s < LEFT_S - 20.0,
        || format!("the save has the wrong company: {:?}", kept.company),
    )?;
    frames += session.frames;
    drop(session);

    // Over the edge in the car. Only the first of the two servers carries on
    // from the save.
    let first = std::cell::Cell::new(true);
    let (mut pair, _) = pair_on(&Coast::new()?, physics, |config| {
        if !first.replace(false) {
            return;
        }
        let mut save = save.clone();
        save.company.truncate(1);
        save.belongings = vec![("bat".to_owned(), 1)];
        save.in_use = vec!["bat".to_owned()];
        config.load = Some(save);
    })?;
    pair.servers[0].sit_as("Ada", CROSSER);
    let along = |pair: &super::handover::Pair, server: usize| {
        let world = pair.servers[server].server.world();
        world
            .resource::<CompanyWatch>()
            .map_or((0, 0), |seen| (seen.along.len(), seen.in_cars))
    };
    pair.until("someone being along", 30.0, |pair| along(pair, 0) == (1, 0))?;
    // The bat in the player's hand is seen from over the edge, in the hand of
    // the figure that is the player there.
    pair.until(
        "what the player holds being seen over the edge",
        5.0,
        |pair| {
            let world = pair.servers[1].server.world();
            let holder = world
                .iter::<Appearance>()
                .find_map(|(_, looks)| match looks {
                    Appearance::Carried { by, .. } => Some(*by),
                    _ => None,
                });
            world.iter::<Replicated>().any(|(entity, known)| {
                Some(known.id) == holder
                    && matches!(
                        world.get::<Appearance>(entity),
                        Some(Appearance::Figure { .. })
                    )
            })
        },
    )?;
    pair.walk_to(CAR_AT_M, 2.0)?;
    pair.run(2.0);
    pair.get_in(0)?;
    pair.until("them getting into the car", 3.0, |pair| {
        along(pair, 0) == (0, 1)
    })?;
    pair.drive_across(1, false)?;
    pair.until("them being in the car over the edge", 3.0, |pair| {
        along(pair, 1) == (0, 1)
    })?;
    expect(along(&pair, 0) == (0, 0), || {
        format!("they are still {EDGE_EAST_M} m back on the server they left")
    })?;
    pair.stop_and_get_out(1)?;
    pair.until("them getting out of the car", 3.0, |pair| {
        along(pair, 1) == (1, 0)
    })?;
    Ok(AlongReport {
        fares_cents,
        got_off_m,
        left_s,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn whoever_is_along_rides_sails_takes_the_bus_and_crosses_over() {
        let report = check_along(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.left_s > 0.0, "{report:?}");
    }
}
