//! The headless check of two players in one building of flats.
//!
//! Ada and Bo take its lift together and press for different floors: the doors stand open on the
//! first of them for long enough that Ada gets out, and then it takes Bo on to his. Bo leaves the
//! game up there and is back on his floor a moment later. Then both leave, the building shuts
//! behind them, and the server is started anew from what it kept: each comes back on the floor
//! they left from. It takes an engine on which a building is solid.

use super::sharing::{ADA, BO, Two};
use super::{Coast, TOWER_HALF_M, expect, lock};
use crate::play::{FlatsWatch, Lasting, OpenFlats, PlayConfig};
use ow_math::DVec3;
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity::OnFoot, SaveGame};

/// How far north of the start the middle of the tower is, in metres.
const TOWER_NORTH_M: f64 = 40.0;
/// The storeys the two ride to, counted from the street from 1.
const RIDE_TO: [usize; 2] = [3, 5];
/// How far to each side of the middle of the cabin they stand, in metres.
const ASIDE_M: f64 = 0.4;
/// How far off a floor somebody who stands on it may be, in metres.
const ON_FLOOR_M: f64 = 0.15;
/// The longest a lift, or coming back, may take, in seconds.
const RIDES_S: f64 = 40.0;
const COMES_BACK_S: f64 = 30.0;
/// How long the two are away, for the building to shut, in seconds.
const AWAY_S: f64 = 6.0;
const DEVICES: [u64; 2] = [31, 32];
const NAMES: [&str; 2] = ["Ada", "Bo"];

/// What the check of two in one building of flats measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlatsTogetherReport {
    /// How long the doors stood open where the first of them got out, in seconds.
    pub let_out_s: f64,
    /// How far from where they were either came back after the server was started anew, at
    /// worst, in metres.
    pub back_within_m: f64,
    /// How many frames the first session took.
    pub frames: u32,
}

fn rules(config: &mut PlayConfig) {
    config.lasting = Lasting::ForAll;
    for (rule, value) in [
        ("time.fixed_hour", 14.0),
        ("traffic.density", 0.0),
        ("traffic.parked_share", 0.0),
        ("lift.sticks_share", 0.0),
        ("daily.homes", 0.0),
    ] {
        let _ = config.rules.set(rule, value);
    }
}

fn building(two: &Two) -> Option<OpenFlats> {
    let world = two.table.server.world();
    world.resource::<FlatsWatch>()?.blocks.first().cloned()
}

/// Where a place is, in metres east and north of the start.
fn spot(two: &Two, at: DVec3) -> (f64, f64) {
    let local = two.table.frame.to_local(at);
    (local.x, -local.z)
}

fn height_m(two: &Two, seat: usize) -> f64 {
    let followed = lock(&two.table.seats[seat].shared).followed;
    followed.map_or(f64::NAN, |at| at.height_m)
}

fn is_on(two: &Two, seat: usize, floor_m: f64) -> bool {
    (height_m(two, seat) - floor_m).abs() < ON_FLOOR_M
}

/// Waits until somebody stands on a floor.
fn comes_to(two: &mut Two, seat: usize, floor_m: f64, seconds: f64) -> Result<(), String> {
    for _ in 0..(seconds * 10.0) as u32 {
        if is_on(two, seat, floor_m) && two.status(seat).activity == OnFoot {
            return Ok(());
        }
        two.run(0.1);
    }
    Err(format!(
        "{} is at {:.2} m and not on the floor at {floor_m:.2} m: {:?}, {:?}",
        NAMES[seat],
        height_m(two, seat),
        two.status(seat).activity,
        building(two).map(|building| building.lift)
    ))
}

/// Has two players share a building of flats on the adapter `physics` makes. Reports how it went,
/// or says what went wrong.
pub fn check_flats_together(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<FlatsTogetherReport, String> {
    let mut coast = Coast::new()?;
    coast.tower_north_m = Some(TOWER_NORTH_M);
    coast.tower_is_flats = true;
    let mut two = Two::strangers(&coast, physics(), rules)?;
    let before_wall_m = TOWER_NORTH_M - TOWER_HALF_M - 1.0;
    two.walk(ADA, (0.0, before_wall_m), 0.3)?;
    two.walk(BO, (0.0, before_wall_m - 1.5), 0.3)?;
    two.uses(ADA, "Press E at the door of these flats")?;
    two.says(ADA, "Go in")?;
    two.run(1.5);
    let inside = building(&two).ok_or("the street door is shut")?.inside;
    let lowest = inside.storeys.first().ok_or("no storey")?;
    let floors = RIDE_TO.map(|storey| {
        let storey = inside.storeys.get(storey - 1);
        storey.map_or(0.0, |storey| storey.floor_m)
    });
    for seat in [ADA, BO] {
        two.walk(seat, spot(&two, lowest.middle), 0.5)?;
        two.walk(seat, spot(&two, lowest.before_lift), 0.4)?;
        if seat == ADA {
            two.uses(ADA, "Press E to call the lift")?;
            two.run(1.5);
        }
        let (east, north) = spot(&two, lowest.cabin);
        let aside_m = if seat == ADA { -ASIDE_M } else { ASIDE_M };
        two.walk(seat, (east + aside_m, north), 0.15)?;
    }
    for (seat, storey) in [(ADA, RIDE_TO[0]), (BO, RIDE_TO[1])] {
        two.uses(seat, "Press E to choose a floor")?;
        two.says(seat, &format!("Floor {storey}"))?;
    }
    // Ada gets out, as quickly as somebody does who has to see first that it has arrived.
    comes_to(&mut two, ADA, floors[0], RIDES_S)?;
    let arrived = two.table.frames;
    two.run(2.0);
    let storey = &inside.storeys[RIDE_TO[0] - 1];
    two.walk(ADA, spot(&two, storey.cabin), 0.3)?;
    two.walk(ADA, spot(&two, storey.before_lift), 0.4)?;
    two.walk(ADA, spot(&two, storey.middle), 0.5)?;
    while building(&two).is_some_and(|it| it.lift.0 == RIDE_TO[0] - 1 && it.lift.1 > 0.0) {
        two.run(0.1);
        expect(two.table.frames - arrived < 2_000, || {
            "the lift does not go on".to_owned()
        })?;
    }
    let let_out_s = f64::from(two.table.frames - arrived) / super::RATE_HZ;
    comes_to(&mut two, BO, floors[1], RIDES_S)?;
    expect(is_on(&two, ADA, floors[0]), || {
        format!(
            "Ada did not get out: she is at {:.2} m",
            height_m(&two, ADA)
        )
    })?;

    // Bo's line drops while he is in the cabin, and the lift is called away.
    two.table.leave(BO);
    two.run(2.0);
    two.table.sit_as(NAMES[BO], DEVICES[BO]);
    two.doing("Bo coming back", BO, COMES_BACK_S, OnFoot)?;
    two.run(1.0);
    comes_to(&mut two, BO, floors[1], 1.0)?;

    // Everybody goes, and the server is started anew.
    let stood = [ADA, BO].map(|seat| two.at(seat));
    two.run(1.0);
    two.table.leave(BO);
    two.table.leave(ADA);
    two.run(AWAY_S);
    let save = two.table.server.world().resource::<SaveGame>().cloned();
    let save = save.ok_or("the server keeps no world")?;
    let frames = two.table.frames;
    drop(two);
    let mut table = super::together::table_on(&coast, physics(), |config| {
        rules(config);
        config.load = Some(save);
    })?;
    for seat in [ADA, BO] {
        table.sit_as(NAMES[seat], DEVICES[seat]);
    }
    let mut two = Two { table };
    let mut back_within_m: f64 = 0.0;
    for seat in [ADA, BO] {
        two.doing("coming back to a new server", seat, COMES_BACK_S, OnFoot)?;
    }
    two.run(3.0);
    for seat in [ADA, BO] {
        comes_to(&mut two, seat, floors[seat], 1.0)?;
        let at = two.at(seat);
        let off_m = (at.0 - stood[seat].0).hypot(at.1 - stood[seat].1);
        back_within_m = back_within_m.max(off_m);
    }
    Ok(FlatsTogetherReport {
        let_out_s,
        back_within_m,
        frames,
    })
}
