//! The headless check of the jet.
//!
//! A player gets into a jet that waits on an airfield, finds its wheels held while it stands
//! on them, takes off with the flaps down, takes in flaps and wheels and is the faster for
//! it, lets both down again and lands. Another lands with the wheels up: the jet slides on
//! its belly and is wrecked, and they get out.

use super::strike::heard;
use super::traversal::{drawn_as, walk_to};
use super::{Coast, Moment, Session, expect};
use crate::play::{Yard, YardKind};
use ow_port_physics::PhysicsPort;
use ow_session::{FlownRigging, PlayerActivity, StandIn};
use ow_sound::NoiseKind;

/// Where the jet waits, in metres east and north of the start, and which way it faces, in
/// radians clockwise from north.
const WAITS_AT_M: (f64, f64) = (45.0, 110.0);
const FACES_RAD: f64 = std::f64::consts::FRAC_PI_2;
/// How far around the start the world reaches, in tiles.
const RINGS: u32 = 14;
/// How high it climbs, in metres.
const CLIMBS_M: f64 = 60.0;
/// From how high it is held off for landing, in metres.
const FLARES_FROM_M: f64 = 9.0;
/// How fast it comes in, in metres per second.
const APPROACH_M_S: f64 = 56.0;
/// How fast it goes while the wheels and flaps are tried, in metres per second.
const TRIES_AT_M_S: f64 = 85.0;
/// How far inland, north of the start, it is led before it comes down, in metres.
const INLAND_M: f64 = 1_200.0;
/// How often a way down is looked at, ten times a second.
const LOOKS: u32 = 1_200;

/// What the check of the jet measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JetReport {
    /// How far it ran before it flew, in metres.
    pub takeoff_run_m: f64,
    /// How much faster it got in ten seconds with everything taken in than with wheels and
    /// flaps down, in metres per second.
    pub gained_m_s: f64,
    /// How fast it still went when it was down on its wheels, in metres per second.
    pub landed_at_m_s: f64,
    /// How far it slid on its belly, in metres.
    pub slid_m: f64,
    /// How much of their health the pilot lost by that, 0 to 1.
    pub hurt: f64,
}

/// How the jet is rigged by what its pilot is told.
fn rigging(session: &Session) -> Result<FlownRigging, String> {
    session
        .status()
        .rigging
        .ok_or_else(|| "nobody tells how the jet is rigged".to_owned())
}

/// Flies on for so many tenths of a second and keeps the climb near `climb_m_s`, at a
/// throttle of `forward`, for as long as `on` says so.
fn fly(
    session: &mut Session,
    (what, tenths): (&str, u32),
    wanted: impl Fn(&Moment) -> (f64, f32),
    on: impl Fn(&Moment) -> bool,
) -> Result<Moment, String> {
    let mut now = session.run(what, 0.1)?;
    for _ in 0..tenths {
        if !on(&now) {
            break;
        }
        let (climb_m_s, forward) = wanted(&now);
        let over = now.climb_m_s - climb_m_s;
        session.set(|input| {
            (input.jump, input.crouch) = (over < -0.4, over > 0.6);
            input.forward = forward;
        });
        now = session.run(what, 0.1)?;
    }
    Ok(now)
}

/// Turns to fly back over the start, at the height it is at.
fn turn_back(session: &mut Session) -> Result<(), String> {
    turn_to(session, |m| (-m.east_m).atan2(-m.north_m))
}

/// Turns to the course `wanted_rad` gives, in radians clockwise from north, at the height it
/// is at.
fn turn_to(session: &mut Session, wanted_rad: impl Fn(&Moment) -> f64) -> Result<(), String> {
    for _ in 0..600 {
        let now = session.run("turning back", 0.1)?;
        let off = ow_math::wrap_angle(wanted_rad(&now) - session.facing_rad());
        let is_round = off.abs() < 0.05;
        session.set(|input| {
            (input.jump, input.crouch) = (now.climb_m_s < -0.4, now.climb_m_s > 0.6);
            input.forward = if now.speed_m_s < TRIES_AT_M_S {
                1.0
            } else {
                -1.0
            };
            input.right = if is_round {
                0.0
            } else {
                // The stick says how far over, and a little way turns a jet slowly.
                (off * 5.0).clamp(-1.0, 1.0) as f32
            };
        });
        if is_round {
            return Ok(());
        }
    }
    Err(format!(
        "it does not come round: {:?}, facing {:.2}",
        session.run("turning back", 0.1)?,
        session.facing_rad()
    ))
}

/// Gets into the jet and takes off with the flaps down.
fn take_off(physics: Box<dyn PhysicsPort>) -> Result<(Session, f64), String> {
    use PlayerActivity::{Flying, OnFoot};
    let coast = Coast::reaching(RINGS)?;
    let yard = Yard {
        name: "An airfield".to_owned(),
        kind: YardKind::Jets,
        place: coast.place(WAITS_AT_M.0, WAITS_AT_M.1),
        heading_rad: FACES_RAD,
        count: 1,
    };
    let mut session = Session::start(physics, coast, |config| {
        config.yards = vec![yard];
        for rule in ["traffic.density", "ecology.plants"] {
            let _ = config.rules.set(rule, 0.0);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    let door = (WAITS_AT_M.0 + 4.0, WAITS_AT_M.1 - 2.5);
    walk_to(&mut session, "walking to the jet", door, 1.0, 120.0)?;
    let offered = session.status().prompt;
    expect(offered == "Press E to fly the jet", || {
        format!("the jet is not offered: {offered:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    let aboard = session.until("getting into the jet", 3.0, |m| m.activity == Flying)?;
    drawn_as(&aboard, StandIn::Jet)?;
    session.set(|input| input.grapple_presses += 1);
    session.run("pulling the lever of the wheels", 0.3)?;
    let told = session.status().prompt;
    expect(
        rigging(&session)?.wheels && told.starts_with("The wheels stay down"),
        || format!("the wheels fold under a jet that stands: {told:?}"),
    )?;
    session.set(|input| {
        input.gear_presses += 1;
        input.forward = 1.0;
    });
    session.until("gathering speed", 60.0, |m| m.speed_m_s > 48.0)?;
    session.set(|input| input.jump = true);
    let airborne = session.until("taking off", 40.0, |m| m.above_m > 2.0)?;
    let run_m = airborne.distance_m(&aboard);
    expect((250.0..1_300.0).contains(&run_m), || {
        format!("the run was {run_m:.0} m: {airborne:?}")
    })?;
    Ok((session, run_m))
}

/// Flies inland and then along the coast, so that it comes down on land: the sea begins just
/// south of the start, and a jet that meets it breaks up.
fn line_up(session: &mut Session) -> Result<(), String> {
    turn_to(session, |m| (-m.east_m).atan2(INLAND_M - m.north_m))?;
    let inland = fly(
        session,
        ("flying inland", LOOKS),
        |m| {
            (
                0.0,
                if m.speed_m_s < TRIES_AT_M_S {
                    1.0
                } else {
                    -1.0
                },
            )
        },
        |m| m.north_m < INLAND_M * 0.5,
    )?;
    let along_rad = std::f64::consts::FRAC_PI_2.copysign(-inland.east_m);
    turn_to(session, |_| along_rad)
}

/// Comes down gently on land.
fn come_down(session: &mut Session, low_m: f64) -> Result<Moment, String> {
    line_up(session)?;
    let down = fly(
        session,
        ("coming down", LOOKS),
        |m| {
            let sinks = if m.above_m < FLARES_FROM_M {
                -1.2
            } else {
                -5.0
            };
            (
                sinks,
                if m.speed_m_s < APPROACH_M_S {
                    1.0
                } else {
                    -1.0
                },
            )
        },
        |m| m.above_m > low_m,
    )?;
    expect(down.above_m <= low_m, || {
        format!(
            "it did not come down: {down:?}, {:?}",
            session.status().rigging
        )
    })?;
    session.set(|input| {
        (input.jump, input.crouch) = (false, false);
        input.forward = -1.0;
    });
    Ok(down)
}

/// Flies the jet on the adapters `physics` makes and reports what happened, or says what went
/// wrong.
pub fn check_jet(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<JetReport, String> {
    use PlayerActivity::{Flying, OnFoot};
    let (mut session, takeoff_run_m) = take_off(physics())?;
    let level = |_: &Moment| (0.0, 1.0);
    fly(
        &mut session,
        ("climbing", 300),
        |_| (6.0, 1.0),
        |m| m.above_m < CLIMBS_M,
    )?;
    // Ten seconds with everything out and ten with everything in, from the same speed.
    session.set(|input| input.gear_presses += 1);
    let mut gains = [0.0; 2];
    for (round, gain) in gains.iter_mut().enumerate() {
        if round == 1 {
            session.set(|input| {
                // From the last notch the lever goes back to the first.
                input.gear_presses += 1;
                input.grapple_presses += 1;
            });
            fly(&mut session, ("folding the wheels", 70), level, |_| true)?;
            let now = rigging(&session)?;
            expect(now.wheels_out < 0.01 && now.flaps_out < 0.01, || {
                format!("wheels and flaps are not in: {now:?}")
            })?;
        }
        turn_back(&mut session)?;
        fly(
            &mut session,
            ("slowing down", 600),
            |_| (0.0, -1.0),
            |m| m.speed_m_s > TRIES_AT_M_S,
        )?;
        let slow = fly(
            &mut session,
            ("coming to the same speed", 600),
            level,
            |m| m.speed_m_s < TRIES_AT_M_S,
        )?;
        let fast = fly(&mut session, ("speeding up", 100), level, |_| true)?;
        *gain = fast.speed_m_s - slow.speed_m_s;
    }
    let gained_m_s = gains[1] - gains[0];
    expect(gained_m_s > 5.0, || {
        format!("taking wheels and flaps in gained {gained_m_s:.1} m/s: {gains:?}")
    })?;

    turn_back(&mut session)?;
    fly(
        &mut session,
        ("slowing down to land", 900),
        |_| (0.0, -1.0),
        |m| m.speed_m_s > 75.0,
    )?;
    session.set(|input| {
        input.gear_presses += 1;
        input.grapple_presses += 1;
    });
    session.run("the first notch", 0.1)?;
    session.set(|input| input.gear_presses += 1);
    fly(&mut session, ("letting the wheels down", 70), level, |_| {
        true
    })?;
    let now = rigging(&session)?;
    expect(now.wheels_out > 0.99 && now.flaps_out > 0.9, || {
        format!("wheels and flaps are not down: {now:?}")
    })?;
    let down = come_down(&mut session, 0.05)?;
    let still = session.until("braking", 90.0, |m| m.speed_m_s < 0.5)?;
    expect(still.activity == Flying && still.health > 0.99, || {
        format!("the landing did not go well: {still:?}")
    })?;
    expect(heard(&session, NoiseKind::TyreChirp) > 0, || {
        "nothing is heard of the wheels on the runway".to_owned()
    })?;
    let landed_at_m_s = down.speed_m_s;
    session.set(|input| (input.forward, input.use_presses) = (0.0, input.use_presses + 1));
    session.until("getting out", 5.0, |m| m.activity == OnFoot)?;

    // The same once more, and down on the belly.
    let (mut session, _) = take_off(physics())?;
    session.set(|input| input.grapple_presses += 1);
    fly(
        &mut session,
        ("climbing", 300),
        |_| (5.0, 0.6),
        |m| m.above_m < CLIMBS_M * 0.5,
    )?;
    fly(&mut session, ("folding the wheels", 60), level, |_| true)?;
    session.set(|input| input.gear_presses += 1);
    let down = come_down(&mut session, 0.05)?;
    let told = session.status().prompt;
    let still = session.until("sliding", 60.0, |m| m.speed_m_s < 0.3)?;
    session.set(|input| (input.forward, input.use_presses) = (0.0, input.use_presses + 1));
    let out = session.until("climbing out", 5.0, |m| m.activity == OnFoot)?;
    let hurt = 1.0 - out.health;
    expect(hurt < 0.4, || {
        format!("landing on the belly cost {hurt} (told {told:?}): {out:?}")
    })?;
    Ok(JetReport {
        takeoff_run_m,
        gained_m_s,
        landed_at_m_s,
        slid_m: still.distance_m(&down),
        hurt,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_jet_flies_and_lands_with_its_wheels_down_and_up_on_the_null_engine() {
        let report = check_jet(|| Box::new(NullPhysics::new())).unwrap();
        assert!((30.0..600.0).contains(&report.slid_m), "{report:?}");
    }
}
