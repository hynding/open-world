//! The headless check of people being knocked down.
//!
//! A player gets into the car in the made-up town and drives at whoever
//! is nearest on the street. That person must go down, the driver must
//! be fined, and after a while everyone must be back on their feet with
//! nobody missing. A second session with conflict switched off drives
//! at people the same way, and nobody falls. In a third the player is
//! dropped from a height, lands hard, lies there and gets up.

use super::{Coast, HOUSE_HALF_DEPTH_M, SHOP_NORTH_M, Session, expect};
use crate::play::ConflictWatch;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;

/// How fast the car is driven at people, in metres per second.
const DRIVE_AT_M_S: f64 = 8.0;
/// How long the car may hunt for someone, in seconds.
const HUNT_SECONDS: f64 = 60.0;
/// A car that goes slower than this, in metres per second, for so long stands against a post or a
/// tree, and backs off for so long, in seconds.
const STANDS_M_S: f64 = 0.8;
const STANDS_FOR_S: f64 = 1.5;
const BACKS_FOR_S: f64 = 1.2;
/// How far above the ground the player of the last session starts, in metres.
const DROP_FROM_M: f64 = 4.0;
/// How far away people see someone knocked down in this check, in metres.
const SEEN_WITHIN_M: f64 = 200.0;
/// How long everyone is given to get up and walk back, in seconds.
const RECOVER_SECONDS: f64 = 25.0;

/// What the check of knock-downs measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KnockReport {
    /// How many times someone was knocked down.
    pub knocked: u32,
    /// The most people who were running at once.
    pub most_fleeing: usize,
    /// What the driver was fined, in cents.
    pub fined_cents: i64,
    /// How long it took for everyone to be back on their feet and calm
    /// after the first blow, in seconds.
    pub recovered_after_s: f64,
    /// How many people were on the street before and after.
    pub people_before_and_after: (usize, usize),
    /// How many times someone was knocked down with conflict switched off.
    pub knocked_with_conflict_off: u32,
    /// How far the person struck was thrown, in metres.
    pub thrown_m: f64,
    /// The health a player dropped from a height had left, 0 to 1.
    pub fall_health_left: f64,
    /// How long the session of the fall took, to walking again, in seconds.
    pub fall_session_s: f64,
    /// How many frames the three sessions took.
    pub frames: u32,
}

pub(super) fn watch(session: &Session) -> ConflictWatch {
    session.watched()
}

/// Gets into the car and drives at the nearest person on the street
/// until `done` says to stop or the time runs out. Returns the most
/// people seen running at once.
pub(super) fn hunt(
    session: &mut Session,
    done: impl Fn(&ConflictWatch) -> bool,
) -> Result<usize, String> {
    hunt_south_of(session, SHOP_NORTH_M - HOUSE_HALF_DEPTH_M - 1.0, done)
}

/// The same for whoever is less than `north_m` metres north of the start.
pub(super) fn hunt_south_of(
    session: &mut Session,
    north_m: f64,
    done: impl Fn(&ConflictWatch) -> bool,
) -> Result<usize, String> {
    use PlayerActivity::{Driving, OnFoot};
    let stood = session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    session.run("the town settling", 1.0)?;
    session.set(|input| {
        input.forward = 1.0;
        input.heading_rad = (3.5_f64).atan2(7.0) as f32;
    });
    session.until("walking to the car", 8.0, |m| m.distance_m(&stood) >= 5.0)?;
    session.set(|input| {
        input.forward = 0.0;
        input.use_presses += 1;
        input.heading_rad = 0.0;
    });
    session.until("getting into the car", 1.0, |m| m.activity == Driving)?;
    let mut course = 0.0_f64;
    let mut most_fleeing = 0;
    // How long the car has stood against something, and how long it still backs off, in frames.
    let (mut stood, mut backs) = (0_u32, 0_u32);
    for _ in 0..(HUNT_SECONDS * super::RATE_HZ) as u32 {
        let Some(moment) = session.step()? else {
            continue;
        };
        if let Some(now) = moment.course_rad {
            course = now;
        }
        let seen = watch(session);
        most_fleeing = most_fleeing.max(seen.fleeing);
        if done(&seen) {
            break;
        }
        // Whoever on the street is nearest.
        let nearest = session
            .people()
            .into_iter()
            .filter(|(_, north)| *north < north_m)
            .map(|(east, north)| (east - moment.east_m, north - moment.north_m))
            .min_by(|a, b| a.0.hypot(a.1).total_cmp(&b.0.hypot(b.1)));
        let Some((east, north)) = nearest else {
            continue;
        };
        let turn = ow_math::wrap_angle(east.atan2(north) - course);
        backs = backs.saturating_sub(1);
        stood = if backs == 0 && moment.speed_m_s < STANDS_M_S {
            stood + 1
        } else {
            0
        };
        if stood > (STANDS_FOR_S * super::RATE_HZ) as u32 {
            (stood, backs) = (0, (BACKS_FOR_S * super::RATE_HZ) as u32);
        }
        if backs > 0 {
            session.set(|input| {
                input.right = 0.0;
                input.forward = -1.0;
            });
            continue;
        }
        session.set(|input| {
            input.right = (turn * 2.0).clamp(-1.0, 1.0) as f32;
            input.forward = if moment.speed_m_s < DRIVE_AT_M_S {
                1.0
            } else {
                0.0
            };
        });
    }
    session.set(|input| {
        input.right = 0.0;
        input.forward = 0.0;
        input.jump = true;
    });
    Ok(most_fleeing)
}

/// Drives a car at people on `physics` and reports what happened, or
/// says what went wrong.
///
/// `physics` is asked for an adapter four times: for what it can do, for the session with
/// the rules as shipped, for the one with conflict switched off, and for
/// one in which the player falls.
pub fn check_knock(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<KnockReport, String> {
    let limp = physics().capabilities().joints;
    // The made-up street is thinly peopled, so everyone on it is near
    // enough to see.
    let mut session = Session::start(physics(), Coast::with_town()?, |config| {
        let _ = config.rules.set("conflict.flee_within_m", SEEN_WITHIN_M);
        // No other car is there that could be first to run into somebody, or be pushed into them.
        let _ = config.rules.set("traffic.density", 0.0);
        let _ = config.rules.set("traffic.parked_share", 0.0);
    })?;
    session.run("the town waking", 3.0)?;
    let money = session.status().money_cents;
    let mut most_fleeing = hunt(&mut session, |seen| seen.knocked >= 1)?;
    session.run("the blow landing", 0.6)?;
    let struck = watch(&session);
    expect(struck.knocked >= 1, || {
        format!("the car reached nobody in {HUNT_SECONDS} s: {struck:?}")
    })?;
    expect(struck.down >= 1, || {
        format!("someone was knocked down but nobody is on the ground: {struck:?}")
    })?;
    // Where the person lies, as the server has it and as the player is shown it.
    let mut lying = None;
    for _ in 0..(3.0 * super::RATE_HZ) as u32 {
        session.step()?;
        let seen = watch(&session);
        if seen.last_thrown_m > 0.0 {
            lying = seen
                .lying
                .first()
                .copied()
                .map(|at| (at, seen.last_thrown_m));
            break;
        }
    }
    let Some((lying_at, thrown_m)) = lying else {
        return Err("someone knocked down never came to rest".to_owned());
    };
    let lying_local = {
        let local = session.frame.to_local(lying_at.to_ecef());
        (local.x, -local.z)
    };
    let shown_m = session
        .people()
        .into_iter()
        .map(|(east, north)| (east - lying_local.0).hypot(north - lying_local.1))
        .fold(f64::INFINITY, f64::min);
    expect(thrown_m > 1.0 && thrown_m < 40.0 && shown_m < 0.5, || {
        format!(
            "someone struck at {DRIVE_AT_M_S} m/s was thrown {thrown_m:.1} m and the player \
             is shown them {shown_m:.1} m from where they lie"
        )
    })?;
    let people_before = struck.people;
    let fine_cents = struck.fines_cents;
    let status = session.status();
    expect(
        fine_cents >= 7_500 && status.money_cents == money - fine_cents,
        || {
            format!(
                "the driver had {money} cents, was fined {fine_cents} and has {}",
                status.money_cents
            )
        },
    )?;
    expect(status.health > 0.0, || {
        "knocking someone down cost the driver their own health".to_owned()
    })?;

    // Everyone gets up and nobody has gone.
    let mut recovered_after_s = None;
    for frame in 0..(RECOVER_SECONDS * super::RATE_HZ) as u32 {
        session.step()?;
        let seen = watch(&session);
        most_fleeing = most_fleeing.max(seen.fleeing);
        if seen.down == 0 && seen.fleeing == 0 {
            recovered_after_s = Some(f64::from(frame) / super::RATE_HZ);
            break;
        }
    }
    let after = watch(&session);
    let Some(recovered_after_s) = recovered_after_s else {
        return Err(format!(
            "people were still down or running {RECOVER_SECONDS} s after the blow: {after:?}"
        ));
    };
    expect(recovered_after_s > 3.0, || {
        format!("someone struck by a car was up again in {recovered_after_s:.1} s")
    })?;
    expect(most_fleeing >= 1, || {
        format!("nobody ran when someone was knocked down in front of them: {after:?}")
    })?;
    expect(after.people == people_before, || {
        format!(
            "{people_before} people were on the street before the blow and {} after",
            after.people
        )
    })?;
    let frames = session.frames;
    let knocked = after.knocked;
    drop(session);

    // With conflict switched off the same driving knocks nobody down.
    let mut calm = Session::start(physics(), Coast::with_town()?, |config| {
        let _ = config.rules.set("conflict.enabled", 0.0);
        let _ = config.rules.set("traffic.density", 0.0);
    })?;
    calm.run("the town waking", 3.0)?;
    let calm_money = calm.status().money_cents;
    hunt(&mut calm, |_| false)?;
    let quiet = watch(&calm);
    expect(
        quiet.knocked == 0 && quiet.down == 0 && quiet.fleeing == 0,
        || format!("with conflict off people still fell or ran: {quiet:?}"),
    )?;
    expect(calm.status().money_cents == calm_money, || {
        "with conflict off the driver was still fined".to_owned()
    })?;

    let calm_frames = calm.frames;
    drop(calm);

    // A player dropped from a height lands hard, lies there whatever
    // they press, and gets up.
    let mut fallen = Session::start(physics(), Coast::new()?, |config| {
        config.aloft_m = Some(DROP_FROM_M);
    })?;
    fallen.set(|input| input.forward = 1.0);
    let landed = fallen.until("landing hard", 30.0, |m| m.activity == PlayerActivity::Down)?;
    expect(landed.health > 0.0 && landed.health < 1.0, || {
        format!("a hard landing should hurt and be survived: {landed:?}")
    })?;
    // A limp body is followed by its trunk, which first sinks from where it
    // stood: nobody goes further than their own length, nor stirs after.
    let sinks = limp.then(|| fallen.run("sinking down", 1.5)).transpose()?;
    if let Some(sunk) = &sinks {
        expect(sunk.distance_m(&landed) < 1.8, || {
            format!("a player who fell was carried off: {sunk:?}")
        })?;
    }
    let settled = sinks.unwrap_or(landed);
    let most_m = if limp { 0.1 } else { 0.5 };
    let lying = fallen.run("lying there", 2.0)?;
    expect(
        lying.activity == PlayerActivity::Down && lying.distance_m(&settled) < most_m,
        || format!("a player knocked down moved or got up at once: {lying:?}"),
    )?;
    let up = fallen.until("getting up", 15.0, |m| m.activity == PlayerActivity::OnFoot)?;
    let walked = fallen.run("walking on", 2.0)?;
    expect(walked.distance_m(&up) > 2.0, || {
        format!("a player who got up could not walk: {walked:?}")
    })?;
    let down_for_s = f64::from(fallen.frames) / super::RATE_HZ;

    Ok(KnockReport {
        thrown_m,
        fall_health_left: landed.health,
        fall_session_s: down_for_s,
        knocked,
        most_fleeing,
        fined_cents: fine_cents,
        recovered_after_s,
        people_before_and_after: (people_before, after.people),
        knocked_with_conflict_off: quiet.knocked,
        frames: frames + calm_frames + fallen.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn someone_struck_by_a_car_goes_down_gets_up_and_the_driver_is_fined() {
        let report = check_knock(|| Box::new(NullPhysics::new())).unwrap();
        assert!(
            report.knocked >= 1 && report.most_fleeing >= 1,
            "{report:?}"
        );
        assert!(report.recovered_after_s > 5.0, "{report:?}");
        assert!(
            report.fall_health_left > 0.0 && report.fall_health_left < 1.0,
            "{report:?}"
        );
        assert_eq!(report.knocked_with_conflict_off, 0, "{report:?}");
        assert_eq!(
            report.people_before_and_after.0, report.people_before_and_after.1,
            "{report:?}"
        );
    }
}
