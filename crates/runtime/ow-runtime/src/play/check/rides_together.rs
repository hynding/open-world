//! The headless check of two players at what only one can have, and of whoever leaves the game
//! on the way.
//!
//! Ada and Bo sit in one tree, each on a branch of their own. They reach for the controls of one
//! tram at the same moment, and one of them drives. Bo leaves the game from a branch, from the
//! cab of a tram that goes on without him and from the top of a big wheel, and each time comes
//! back standing beside it, on the ground. Two friends bring a lost walker back and both are
//! thanked for it; when the one who leads runs off, the walker sits down and the other takes
//! over.

use super::sharing::{ADA, BO, Two};
use super::wheel::put_wheel;
use super::{Coast, HOUSE_EAST_M, HOUSE_NORTH_M, TRACKS_NORTH_M, TRAM_STOPS_EAST_M, expect, lock};
use crate::play::PlayConfig;
use crate::play::server::{Surprise, SurpriseWatch};
use ow_geo::Geodetic;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity::{DrivingTrain, InTree, OnFoot, OnWheel};
use ow_weather::WeatherKind;

/// Where the tree stands and where the two take hold of it, in metres east and north of the
/// start.
const TREE_AT_M: (f64, f64) = (0.0, 6.0);
const HOLDS_FROM_M: f64 = 0.8;
/// The least two in one tree sit apart, in metres.
const SIT_APART_M: f64 = 0.7;
/// Where the door of the cab is at the front of a tram of two cars that stands at its stop: how
/// far along the track from the stop, and beside the track, in metres.
const CAB_DOOR_M: (f64, f64) = (26.0, 2.4);
/// How far Bo drives before he leaves, in metres: the tram goes on then.
const DRIVES_M: f64 = 12.0;
/// How far from the middle of a track a tram does not touch anybody, in metres.
const CLEAR_OF_TRAM_M: f64 = 1.6;
/// How far from the foot of the wheel somebody may stand who comes back, in metres.
const BY_WHEEL_M: f64 = 8.0;
/// Where somebody asks for a car of the wheel, as far east and north of its foot, in metres.
const ASKS_FROM_M: (f64, f64) = (0.0, -2.5);
/// How high over the ground somebody is who is up, in metres, and who stands on it.
const UP_M: f64 = 12.0;
const ON_GROUND_M: f64 = 0.6;
/// How far north the trail runs that somebody waits on, and where the two look for a walker
/// from, in metres.
const TRAIL_NORTH_M: f64 = 170.0;
const WILD_AT_M: (f64, f64) = (40.0, 102.0);
/// How far whoever leads runs off, in metres.
const RUNS_OFF_M: f64 = 180.0;
/// The longest a tram, a car of the wheel or coming back may take, in seconds.
const WAITS_S: f64 = 150.0;
const COMES_BACK_S: f64 = 30.0;
/// The number of Bo's device.
const BOS_DEVICE: u64 = 32;

/// What the check of rides and things for one measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RidesTogetherReport {
    /// How far apart the two sat in the tree, in metres.
    pub sat_apart_m: f64,
    /// How far from the middle of the track Bo stood when he came back from a tram, in metres.
    pub off_track_m: f64,
    /// How far from the foot of the wheel he did from that, in metres.
    pub by_wheel_m: f64,
    /// What each of two friends was given for the walker they brought back, in cents.
    pub rewards_cents: [i64; 2],
    /// How many frames the sessions took.
    pub frames: u32,
}

/// Where the server has whoever sits in a seat.
fn place(two: &Two, seat: usize) -> Result<Geodetic, String> {
    let shared = lock(&two.table.seats[seat].shared);
    shared.followed.ok_or_else(|| "nobody is there".to_owned())
}

/// How high over the ground of the coast somebody is, in metres.
fn over_ground_m(two: &Two, seat: usize) -> Result<f64, String> {
    let (_, north_m) = two.at(seat);
    Ok(place(two, seat)?.height_m - super::coast_height_m(north_m))
}

/// Has Bo leave the game and come back a while later, standing on the ground.
fn leaves_and_comes_back(two: &mut Two, away_s: f64) -> Result<(), String> {
    two.table.leave(BO);
    two.run(away_s);
    two.table.sit_as("Bo", BOS_DEVICE);
    two.doing("Bo coming back", BO, COMES_BACK_S, OnFoot)?;
    let up_m = over_ground_m(two, BO)?;
    two.run(1.0);
    let (told, up_later_m) = (two.status(BO), over_ground_m(two, BO)?);
    expect(
        told.activity == OnFoot
            && told.health > 0.99
            && up_m.abs() < ON_GROUND_M
            && up_later_m.abs() < ON_GROUND_M,
        || {
            format!(
                "Bo came back {up_m:.1} m and then {up_later_m:.1} m over the ground at {:?}, {:?} \
                 with {} of his health",
                two.at(BO),
                told.activity,
                told.health
            )
        },
    )
}

fn quiet(config: &mut PlayConfig) {
    for (rule, value) in [
        ("weather.fixed", f64::from(WeatherKind::Clear.number())),
        ("time.fixed_hour", 12.0),
        ("traffic.density", 0.0),
        ("traffic.parked_share", 0.0),
        ("conflict.enabled", 0.0),
        ("wildlife.density", 0.0),
        ("trams.every_s", 60.0),
    ] {
        let _ = config.rules.set(rule, value);
    }
}

fn climbs(two: &mut Two, seat: usize) -> Result<(), String> {
    two.walk(seat, (TREE_AT_M.0, TREE_AT_M.1 - HOLDS_FROM_M), 0.25)?;
    two.uses(seat, "Press E to climb the tree, then hold forward")?;
    two.set(seat, |input| {
        (input.heading_rad, input.forward) = (0.0, 1.0)
    });
    let sits = "Press E to sit on a branch";
    let offered = two.until("a branch being offered", seat, 15.0, |told| {
        told.prompt == sits
    });
    two.set(seat, |input| input.forward = 0.0);
    offered?;
    two.press(seat);
    two.doing("sitting down on a branch", seat, 2.0, InTree)?;
    Ok(())
}

/// Returns how far apart the two sat, in metres, and how many frames it took.
fn in_one_tree(physics: Box<dyn PhysicsPort>) -> Result<(f64, u32), String> {
    let mut coast = Coast::new()?;
    coast.spreading_tree_m = Some(TREE_AT_M);
    let mut two = Two::strangers(&coast, physics, quiet)?;
    climbs(&mut two, ADA)?;
    climbs(&mut two, BO)?;
    let (ada, bo) = (place(&two, ADA)?, place(&two, BO)?);
    let apart_m = ada.to_ecef().distance(bo.to_ecef());
    expect(apart_m > SIT_APART_M, || {
        format!("the two sit {apart_m:.2} m apart in one tree")
    })?;
    leaves_and_comes_back(&mut two, 2.0)?;
    Ok((apart_m, two.table.frames))
}

/// Returns how far from the middle of the track Bo stood when he was back, in metres, and how
/// many frames it took.
fn in_one_cab(physics: Box<dyn PhysicsPort>) -> Result<(f64, u32), String> {
    let mut coast = Coast::new()?;
    coast.tram_tracks = true;
    let mut two = Two::strangers(&coast, physics, quiet)?;
    let door = (
        TRAM_STOPS_EAST_M[0] + CAB_DOOR_M.0,
        TRACKS_NORTH_M.0 - CAB_DOOR_M.1,
    );
    two.walk(BO, door, 0.4)?;
    two.walk(ADA, (door.0 - 0.8, door.1), 0.4)?;
    let offers = "Press E to drive the tram";
    two.table
        .until("a tram to drive for both", WAITS_S, |table| {
            let mut seats = table.seats.iter();
            seats.all(|seat| {
                let shared = lock(&seat.shared);
                let status = shared.status.as_ref();
                status.is_some_and(|status| status.prompt == offers)
            })
        })?;
    for seat in [ADA, BO] {
        two.set(seat, |input| input.use_presses += 1);
    }
    two.run(1.0);
    let drive = [ADA, BO].map(|seat| two.status(seat).activity == DrivingTrain);
    expect(drive[0] != drive[1], || {
        format!("of two who reached for the controls these drive: {drive:?}")
    })?;
    // Whoever it was gets out again, so that it is Bo who drives off.
    if drive[ADA] {
        two.press(ADA);
        two.doing("Ada getting out", ADA, 4.0, OnFoot)?;
        two.uses(BO, offers)?;
        two.doing("Bo taking over", BO, 4.0, DrivingTrain)?;
    }
    let from = two.at(BO);
    two.set(BO, |input| input.forward = 1.0);
    for _ in 0..60 {
        two.run(0.5);
        if (two.at(BO).0 - from.0).abs() > DRIVES_M {
            break;
        }
    }
    let went_m = (two.at(BO).0 - from.0).abs();
    expect(went_m > DRIVES_M, || {
        format!("Bo drove {went_m:.0} m: {:?}", two.status(BO))
    })?;
    leaves_and_comes_back(&mut two, 2.0)?;
    let at = two.at(BO);
    let tracks = [TRACKS_NORTH_M.0, TRACKS_NORTH_M.1];
    let off_m = tracks.map(|track| (at.1 - track).abs());
    let off_m = off_m[0].min(off_m[1]);
    expect(off_m > CLEAR_OF_TRAM_M, || {
        format!("Bo came back {off_m:.2} m from the middle of a track, at {at:?}")
    })?;
    Ok((off_m, two.table.frames))
}

/// Returns how far from the foot of the wheel Bo stood when he was back, in metres, and how many
/// frames it took.
fn off_the_wheel(physics: Box<dyn PhysicsPort>) -> Result<(f64, u32), String> {
    let coast = Coast::new()?;
    let mut two = Two::strangers(&coast, physics, |config| {
        quiet(config);
        put_wheel(config, &coast);
    })?;
    let asks = (HOUSE_EAST_M + ASKS_FROM_M.0, HOUSE_NORTH_M + ASKS_FROM_M.1);
    two.walk(BO, asks, 0.6)?;
    two.uses(BO, "Press E to ride the Test Wheel")?;
    two.doing("Bo getting a car", BO, WAITS_S, OnWheel)?;
    for _ in 0..200 {
        two.run(0.25);
        if over_ground_m(&two, BO)? > UP_M {
            break;
        }
    }
    let up_m = over_ground_m(&two, BO)?;
    expect(up_m > UP_M, || format!("Bo is {up_m:.1} m up"))?;
    leaves_and_comes_back(&mut two, 2.0)?;
    let at = two.at(BO);
    let away_m = (at.0 - HOUSE_EAST_M).hypot(at.1 - HOUSE_NORTH_M);
    expect(away_m < BY_WHEEL_M, || {
        format!("Bo came back {away_m:.1} m from the wheel")
    })?;
    Ok((away_m, two.table.frames))
}

fn news(two: &Two) -> SurpriseWatch {
    let world = two.table.server.world();
    let watch = world.resource::<SurpriseWatch>();
    watch.cloned().unwrap_or_default()
}

fn spot(two: &Two, at: Option<Geodetic>) -> Result<(f64, f64), String> {
    let at = at.ok_or("the search is over")?;
    let local = two.table.frame.to_local(at.to_ecef());
    Ok((local.x, -local.z))
}

/// Returns what the two were given, in cents, and how many frames it took.
fn a_walker_found(physics: Box<dyn PhysicsPort>) -> Result<([i64; 2], u32), String> {
    let mut coast = Coast::new()?;
    coast.footpath_north_m = Some(TRAIL_NORTH_M);
    let mut two = Two::friends(&coast, physics, |config| {
        quiet(config);
        for (rule, value) in [
            ("lost_hiker.every_s", 0.0),
            ("lost_hiker.least_away_m", 60.0),
            ("lost_hiker.most_away_m", 110.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    for seat in [ADA, BO] {
        two.set(seat, |input| input.sprint = true);
    }
    two.walk(ADA, WILD_AT_M, 2.0)?;
    two.walk(BO, (WILD_AT_M.0 - 4.0, WILD_AT_M.1), 2.0)?;
    let world = two.table.server.world_mut();
    world.insert_resource(Surprise::LostHiker);
    for _ in 0..240 {
        two.run(0.25);
        if news(&two).hiker.is_some() {
            break;
        }
    }
    let lost = spot(&two, news(&two).hiker).map_err(|_| "nobody is missing")?;
    let helps = "Press E to help them up";
    two.walk(ADA, lost, 1.6)?;
    two.uses(ADA, helps)?;
    expect(news(&two).hiker_follows, || {
        "the walker follows nobody".to_owned()
    })?;
    // Ada runs off, away from whoever waits for them, and Bo finds them sitting where she left them.
    let friend = spot(&two, news(&two).friend)?;
    let (sin, cos) = (lost.0 - friend.0).atan2(lost.1 - friend.1).sin_cos();
    two.walk(
        ADA,
        (lost.0 + sin * RUNS_OFF_M, lost.1 + cos * RUNS_OFF_M),
        2.0,
    )?;
    expect(!news(&two).hiker_follows, || {
        format!("the walker still follows Ada, who is at {:?}", two.at(ADA))
    })?;
    let left = spot(&two, news(&two).hiker)?;
    two.walk(BO, left, 1.6)?;
    two.uses(BO, helps)?;
    let had = [ADA, BO].map(|seat| two.status(seat).money_cents);
    // Ada comes along this time.
    two.walk(ADA, (left.0 + 1.5, left.1), 2.0)?;
    for _ in 0..400 {
        let watch = news(&two);
        if watch.hikers_back.0 > 0 {
            break;
        }
        let (bo, hiker) = (two.at(BO), spot(&two, watch.hiker)?);
        let way = (friend.0 - bo.0, friend.1 - bo.1);
        let goes = (hiker.0 - bo.0).hypot(hiker.1 - bo.1) < 5.0 && way.0.hypot(way.1) > 1.5;
        for seat in [ADA, BO] {
            two.set(seat, |input| {
                input.sprint = false;
                input.heading_rad = way.0.atan2(way.1) as f32;
                input.forward = if goes { 1.0 } else { 0.0 };
            });
        }
        two.run(0.25);
    }
    two.run(1.0);
    let given = [ADA, BO].map(|seat| two.status(seat).money_cents - had[seat]);
    expect(given[0] > 0 && given[0] == given[1], || {
        format!(
            "the two were given {given:?} cents for the walker: {:?}",
            news(&two)
        )
    })?;
    Ok((given, two.table.frames))
}

/// Has two players share a tree, a tram, a wheel and a walker on the adapter `physics` makes.
/// Reports how it went, or says what went wrong.
pub fn check_rides_together(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<RidesTogetherReport, String> {
    let (sat_apart_m, first) = in_one_tree(physics())?;
    let (off_track_m, second) = in_one_cab(physics())?;
    let (by_wheel_m, third) = off_the_wheel(physics())?;
    let (rewards_cents, fourth) = a_walker_found(physics())?;
    Ok(RidesTogetherReport {
        sat_apart_m,
        off_track_m,
        by_wheel_m,
        rewards_cents,
        frames: first + second + third + fourth,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    fn null() -> Box<dyn PhysicsPort> {
        Box::new(NullPhysics::new())
    }

    #[test]
    fn two_in_one_tree_sit_on_branches_of_their_own() {
        in_one_tree(null()).unwrap();
    }

    #[test]
    fn one_of_two_drives_a_tram_and_comes_back_beside_it() {
        in_one_cab(null()).unwrap();
    }

    #[test]
    fn whoever_left_from_the_top_of_a_wheel_stands_at_its_foot() {
        off_the_wheel(null()).unwrap();
    }

    #[test]
    fn two_friends_bring_a_walker_back() {
        a_walker_found(null()).unwrap();
    }
}
