//! The headless checks for flying, falling, riding and boating.

use super::{Coast, Moment, Session, expect};
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, StandIn};
use std::f64::consts::{FRAC_PI_2, PI};

/// How many tiles the coast reaches from the start for the jump, which
/// covers a few kilometres.
const JUMP_RINGS: u32 = 10;
/// The height over the land at which the aeroplane turns back for the sea,
/// in metres.
const TURN_AT_M: f64 = 300.0;
/// The height over the sea at which the pilot jumps, in metres.
const JUMP_AT_M: f64 = 650.0;
/// The height over the sea at which the parachute is opened, in metres.
const OPEN_AT_M: f64 = 150.0;
/// The pull of gravity used to turn spent speed into height, in metres per
/// second squared.
const STANDARD_GRAVITY_M_S2: f64 = 9.806_65;

/// What the jump measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JumpReport {
    /// How far the aeroplane ran along the ground before it flew, in metres.
    pub takeoff_run_m: f64,
    /// The height over the sea the pilot jumped from, in metres.
    pub jumped_from_m: f64,
    /// The fastest the pilot fell before opening the wingsuit, in metres
    /// per second.
    pub fall_speed_m_s: f64,
    /// How far the wingsuit flew forward for each metre it came down.
    pub glide: f64,
    /// How fast the pilot came down under the open parachute, in metres
    /// per second.
    pub canopy_sink_m_s: f64,
    /// How far out to sea the pilot landed: metres south of the start.
    pub landed_south_m: f64,
    /// The pilot's health at the end, 0 to 1.
    pub health: f64,
    /// How deep the pilot then dived, in metres under the surface.
    pub dived_m: f64,
    /// How many frames the session took.
    pub frames: u32,
}

/// Fails unless the player, or what they ride, is drawn as `figure`.
pub(super) fn drawn_as(moment: &Moment, figure: StandIn) -> Result<(), String> {
    expect(moment.figure == Some(figure), || {
        format!("the player should be drawn as {figure:?}: {moment:?}")
    })
}

/// The gap between two compass directions, in radians, 0 to pi.
fn off_course(course: Option<f64>, wanted: f64) -> f64 {
    course.map_or(PI, |course| ow_math::wrap_angle(course - wanted).abs())
}

/// Plays one unbroken run on `physics`: walk to the aeroplane, take off,
/// climb, turn out over the sea, jump, fall, open the wingsuit and glide,
/// open the parachute, come down in the sea, and dive under it.
///
/// Everything else is a null adapter, and nothing in the run needs the
/// physics adapter, so it is the same on every one.
pub fn check_jump(physics: Box<dyn PhysicsPort>) -> Result<JumpReport, String> {
    use PlayerActivity::{Diving, Flying, Freefall, OnFoot, Parachute, Swimming, Wingsuit};
    let mut session = Session::start(physics, Coast::reaching(JUMP_RINGS)?, |_| {})?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;

    // The aeroplane is parked 30 m to the east.
    session.set(|input| {
        input.forward = 1.0;
        input.heading_rad = FRAC_PI_2 as f32;
    });
    session.until("walking to the aeroplane", 40.0, |m| m.east_m > 25.0)?;
    session.set(|input| {
        input.forward = 0.0;
        input.use_presses += 1;
    });
    let aboard = session.until("getting into the aeroplane", 5.0, |m| m.activity == Flying)?;
    drawn_as(&aboard, StandIn::Plane)?;
    expect(aboard.above_m < 0.5, || {
        format!("the aeroplane is not on its wheels: {aboard:?}")
    })?;

    // Full throttle and the stick back: along the ground, then up.
    session.set(|input| {
        input.forward = 1.0;
        input.jump = true;
    });
    let airborne = session.until("taking off", 60.0, |m| m.above_m > 2.0)?;
    let takeoff_run_m = airborne.distance_m(&aboard);
    expect((100.0..700.0).contains(&takeoff_run_m), || {
        format!("the take-off run was {takeoff_run_m} m: {airborne:?}")
    })?;
    session.until("climbing away", 180.0, |m| m.above_m > TURN_AT_M)?;

    // Turn right until heading south, then climb out over the sea.
    session.set(|input| input.right = 1.0);
    session.until("turning for the sea", 60.0, |m| {
        off_course(m.course_rad, PI) < 0.3
    })?;
    session.set(|input| input.right = 0.0);
    let high = session.until("climbing out over the sea", 400.0, |m| {
        m.above_m > JUMP_AT_M && m.north_m < -250.0
    })?;
    expect(high.activity == Flying && high.health > 0.99, || {
        format!("the flight went wrong: {high:?}")
    })?;

    // Out.
    session.set(|input| {
        input.forward = 0.0;
        input.jump = false;
        input.use_presses += 1;
    });
    session.until("jumping out", 2.0, |m| m.activity == Freefall)?;
    let falling = session.run("falling", 6.0)?;
    drawn_as(&falling, StandIn::Flier)?;
    expect(
        falling.activity == Freefall && falling.climb_m_s < -35.0,
        || format!("six seconds out, the fall is too slow: {falling:?}"),
    )?;

    // Wingsuit.
    session.set(|input| input.gear_presses += 1);
    session.until("opening the wingsuit", 2.0, |m| m.activity == Wingsuit)?;
    // The first seconds turn the fall into flight. The suit still carries
    // speed from the fall after that and spends it on distance, so the
    // glide is measured against the height lost plus the height that the
    // spent speed is worth.
    let settled = session.run("settling into the glide", 8.0)?;
    let low = session.until("gliding down to opening height", 120.0, |m| {
        m.above_m < OPEN_AT_M
    })?;
    drawn_as(&settled, StandIn::Wingsuit)?;
    let spent_m =
        (settled.speed_m_s.powi(2) - low.speed_m_s.powi(2)) / (2.0 * STANDARD_GRAVITY_M_S2);
    let down = settled.height_m - low.height_m + spent_m;
    let glide = low.distance_m(&settled) / down.max(1e-6);
    expect(
        low.activity == Wingsuit && down > 100.0 && (1.8..3.5).contains(&glide),
        || format!("the wingsuit glides {glide} to one: {settled:?} then {low:?}"),
    )?;
    expect(low.above_m > 80.0, || format!("too low to open: {low:?}"))?;

    // Parachute.
    session.set(|input| input.gear_presses += 1);
    session.until("opening the parachute", 2.0, |m| m.activity == Parachute)?;
    let under = session.run("settling under the canopy", 6.0)?;
    drawn_as(&under, StandIn::Parachutist)?;
    let canopy_sink_m_s = -under.climb_m_s;
    expect(
        under.activity == Parachute && (2.5..6.5).contains(&canopy_sink_m_s),
        || format!("under the canopy the descent is {canopy_sink_m_s} m/s: {under:?}"),
    )?;
    let wet = session.until("coming down in the sea", 240.0, |m| m.activity == Swimming)?;
    expect(wet.north_m < -100.0, || {
        format!("that is not the sea: {wet:?}")
    })?;
    expect(wet.health > 0.99, || format!("the landing hurt: {wet:?}"))?;
    drawn_as(&wet, StandIn::Swimming)?;
    expect((-2.2..0.3).contains(&wet.height_m), || {
        format!("the swimmer is not at the surface: {wet:?}")
    })?;

    // And under.
    session.set(|input| input.crouch = true);
    session.until("diving", 15.0, |m| m.activity == Diving)?;
    let deep = session.run("swimming down", 4.0)?;
    expect(
        deep.activity == Diving && deep.air < 0.99 && deep.height_m < -4.0,
        || format!("the dive did not go down: {deep:?}"),
    )?;
    session.set(|input| {
        input.crouch = false;
        input.jump = true;
    });
    let up = session.until("coming back up", 40.0, |m| m.activity == Swimming)?;
    session.set(|input| input.jump = false);
    let breathing = session.run("getting breath back", 12.0)?;
    expect(breathing.air > 0.99 && breathing.health > 0.99, || {
        format!("breath did not come back: {up:?} then {breathing:?}")
    })?;

    Ok(JumpReport {
        takeoff_run_m,
        jumped_from_m: high.above_m,
        fall_speed_m_s: -falling.climb_m_s,
        glide,
        canopy_sink_m_s,
        landed_south_m: -wet.north_m,
        health: breathing.health,
        // Feet to surface, less the swimmer's own height.
        dived_m: -deep.height_m - 1.8,
        frames: session.frames,
    })
}

/// What the gear check measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GearReport {
    /// How high the jetpack lifted the player, in metres.
    pub jetpack_height_m: f64,
    /// The share of the jetpack's fuel that was used.
    pub fuel_used: f64,
    /// The fastest the motorcycle went, in metres per second.
    pub bike_speed_m_s: f64,
    /// How high the grappling line lifted the player, in metres. `None` on
    /// an adapter without collisions, where there is no wall to hook.
    pub grapple_lift_m: Option<f64>,
    /// The fastest the boat went, in metres per second.
    pub boat_speed_m_s: f64,
    /// How many frames the session took.
    pub frames: u32,
}

/// Where a swimmer goes past the moored boat, in metres east and north of the start.
const ROUND_THE_BOAT_M: (f64, f64) = (24.0, -80.0);

/// Swims out past the boat, which lies straight out from the start and is in the way of
/// whoever wants to go further.
pub(super) fn swim_round_the_boat(session: &mut Session) -> Result<Moment, String> {
    walk_to(
        session,
        "swimming round the boat",
        ROUND_THE_BOAT_M,
        2.0,
        180.0,
    )
}

/// Walks toward a spot, steering each frame, until within `within_m` of it.
pub(super) fn walk_to(
    session: &mut Session,
    what: &str,
    (east_m, north_m): (f64, f64),
    within_m: f64,
    seconds: f64,
) -> Result<Moment, String> {
    session.set(|input| {
        input.forward = 1.0;
        input.sprint = true;
    });
    let frames = (seconds * super::RATE_HZ) as u32;
    let mut last = None;
    for _ in 0..frames {
        if let Some(moment) = session.step()? {
            let (east, north) = (east_m - moment.east_m, north_m - moment.north_m);
            if east.hypot(north) <= within_m {
                session.set(|input| {
                    input.forward = 0.0;
                    input.sprint = false;
                });
                return Ok(moment);
            }
            session.set(|input| input.heading_rad = east.atan2(north) as f32);
            last = Some(moment);
        }
    }
    Err(format!(
        "{what} did not happen within {seconds} s; last seen {last:?}"
    ))
}

/// Plays a second scripted session on `physics`: up and down on the
/// jetpack, a ride on the motorcycle, a pull on the grappling line where
/// there is a wall to hook, and out to sea in the boat.
pub fn check_gear(physics: Box<dyn PhysicsPort>) -> Result<GearReport, String> {
    use PlayerActivity::{Boating, Jetpack, OnFoot, Riding, Swimming, Swinging};
    let walls = physics.capabilities().shape_casts;
    let mut session = Session::start(physics, Coast::new()?, |_| {})?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;

    // Jetpack: up, along, down, off.
    session.set(|input| input.gear_presses += 1);
    session.until("starting the jetpack", 2.0, |m| m.activity == Jetpack)?;
    session.set(|input| input.jump = true);
    let up = session.until("rising on the jetpack", 15.0, |m| m.above_m > 8.0)?;
    session.set(|input| {
        input.jump = false;
        input.forward = 1.0;
        input.heading_rad = 0.0;
    });
    let along = session.run("flying north on the jetpack", 3.0)?;
    drawn_as(&along, StandIn::Jetpacker)?;
    expect(
        along.activity == Jetpack
            && along.north_m > up.north_m + 5.0
            && (along.above_m - up.above_m).abs() < 3.0,
        || format!("the jetpack did not fly level north: {up:?} then {along:?}"),
    )?;
    session.set(|input| {
        input.forward = 0.0;
        input.crouch = true;
    });
    let down = session.until("coming down on the jetpack", 30.0, |m| m.above_m < 0.3)?;
    session.set(|input| {
        input.crouch = false;
        input.gear_presses += 1;
    });
    let off = session.until("shutting the jetpack off", 5.0, |m| m.activity == OnFoot)?;
    expect(off.health > 0.99 && (0.0..1.0).contains(&down.fuel), || {
        format!("the jetpack flight went wrong: {down:?} then {off:?}")
    })?;

    // The motorcycle is parked just west of the start.
    walk_to(
        &mut session,
        "walking to the motorcycle",
        (-5.5, 2.0),
        3.0,
        60.0,
    )?;
    session.set(|input| input.use_presses += 1);
    session.until("getting on the motorcycle", 3.0, |m| m.activity == Riding)?;
    session.set(|input| input.forward = 1.0);
    let riding = session.run("riding north", 6.0)?;
    drawn_as(&riding, StandIn::Bike)?;
    expect(riding.activity == Riding && riding.speed_m_s > 15.0, || {
        format!("the motorcycle is slow: {riding:?}")
    })?;
    expect(riding.clearance_m.abs() < 0.3, || {
        format!("the motorcycle left the ground: {riding:?}")
    })?;
    session.set(|input| {
        input.forward = 0.0;
        input.jump = true;
    });
    session.until("braking to a stop", 15.0, |m| m.speed_m_s < 0.2)?;
    session.set(|input| {
        input.jump = false;
        input.use_presses += 1;
    });
    session.until("getting off the motorcycle", 3.0, |m| m.activity == OnFoot)?;

    // The grappling line, onto the south wall of the house, where the
    // adapter gives walls to hook.
    let grapple_lift_m = if walls {
        walk_to(
            &mut session,
            "walking round the house",
            (-15.0, 12.0),
            2.0,
            90.0,
        )?;
        let below = walk_to(
            &mut session,
            "walking up to the house",
            (-30.0, 10.0),
            1.0,
            60.0,
        )?;
        session.set(|input| {
            input.heading_rad = 0.0;
            input.pitch_rad = 0.45;
        });
        session.run("looking up at the wall", 0.5)?;
        session.set(|input| {
            input.grapple_presses += 1;
            input.jump = true;
        });
        session.until("hooking the wall", 2.0, |m| m.activity == Swinging)?;
        let lifted = session.run("reeling in", 0.4)?;
        expect(lifted.activity == Swinging, || {
            format!("the line let go by itself: {lifted:?}")
        })?;
        session.set(|input| {
            input.jump = false;
            input.grapple_presses += 1;
            input.pitch_rad = 0.0;
        });
        session.until("letting go and landing", 10.0, |m| m.activity == OnFoot)?;
        let lift = lifted.height_m - below.height_m;
        expect(lift > 0.5, || {
            format!("the line did not lift the player: {below:?} then {lifted:?}")
        })?;
        Some(lift)
    } else {
        None
    };

    // The boat lies off the beach, 80 m south of the start.
    walk_to(
        &mut session,
        "going down to the boat",
        (0.0, -78.0),
        2.5,
        180.0,
    )?;
    session.set(|input| input.use_presses += 1);
    let aboard = session.until("getting into the boat", 3.0, |m| m.activity == Boating)?;
    session.set(|input| input.forward = 1.0);
    let out = session.run("heading out to sea", 8.0)?;
    drawn_as(&out, StandIn::Boat)?;
    expect(
        out.activity == Boating && out.speed_m_s > 8.0 && out.north_m < aboard.north_m - 30.0,
        || format!("the boat did not head out: {aboard:?} then {out:?}"),
    )?;
    expect(out.height_m.abs() < 0.2, || {
        format!("the boat is not on the water: {out:?}")
    })?;
    // It will not let its driver off at speed.
    session.set(|input| {
        input.forward = 0.0;
        input.use_presses += 1;
    });
    let still_aboard = session.run("trying to get out at speed", 0.5)?;
    expect(still_aboard.activity == Boating, || {
        format!("the driver got out at speed: {still_aboard:?}")
    })?;
    session.until("drifting to a stop", 90.0, |m| m.speed_m_s < 2.0)?;
    session.set(|input| input.use_presses += 1);
    if walls {
        // Where things are solid the boat has a deck to stand on, and the
        // way into the water is over its side.
        session.until("standing up on the deck", 5.0, |m| m.activity == OnFoot)?;
        session.set(|input| {
            input.heading_rad = std::f32::consts::FRAC_PI_2;
            input.forward = 1.0;
        });
    }
    let overboard = session.until("getting out of the boat", 5.0, |m| m.activity == Swimming)?;
    expect(overboard.health > 0.99, || {
        format!("getting out of the boat hurt: {overboard:?}")
    })?;

    Ok(GearReport {
        jetpack_height_m: up.above_m,
        fuel_used: 1.0 - down.fuel,
        bike_speed_m_s: riding.speed_m_s,
        grapple_lift_m,
        boat_speed_m_s: out.speed_m_s,
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_pilot_jumps_glides_parachutes_into_the_sea_and_dives_on_the_null_adapter() {
        let report = check_jump(Box::new(NullPhysics::new())).unwrap();
        assert!(report.jumped_from_m > 600.0, "{report:?}");
        assert!(report.health > 0.99, "{report:?}");
    }

    #[test]
    fn the_jetpack_motorcycle_and_boat_work_on_the_null_adapter() {
        let report = check_gear(Box::new(NullPhysics::new())).unwrap();
        assert!(report.fuel_used > 0.0, "{report:?}");
        assert_eq!(report.grapple_lift_m, None, "the null adapter has no walls");
    }
}
