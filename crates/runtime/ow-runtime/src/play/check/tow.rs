//! The headless check that one car tows another.
//!
//! On the made-up street the player ties a rope from the back of one parked
//! car to the front of the one behind it, gets into the first and drives
//! off along the road. The second must come along at the end of the rope,
//! stop when the first does without running into it, and stay where it is
//! once the rope is untied.

use super::equipment::from_bag;
use super::kerb::parked;
use super::strike::resource;
use super::traversal::walk_to;
use super::{Coast, STREET_NORTH_M, Session, expect};
use crate::play::HaulWatch;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;
use std::f64::consts::{FRAC_PI_2, PI};

/// How far the cars are driven, in metres.
const TOWS_M: f64 = 60.0;
/// The farthest apart two parked cars may be to be tied, in metres from
/// middle to middle.
const PAIR_WITHIN_M: f64 = 7.0;
/// The room the first car needs ahead, in metres.
const PULL_OUT_ROOM_M: f64 = 18.0;

/// What the check of towing measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TowReport {
    /// How far the second car was towed, in metres.
    pub towed_m: f64,
    /// The longest the rope was on the way, in metres.
    pub stretched_m: f64,
    /// How long it was when both cars stood again, in metres.
    pub stopped_m: f64,
    /// How many frames the session took.
    pub frames: u32,
}

/// The ends of the rope that is out, in metres east and north of the start,
/// and how far apart they are.
fn rope(session: &Session) -> Option<([(f64, f64); 2], f64)> {
    let [from, to] = *resource::<HaulWatch>(session).ropes.first()?;
    let at = |place: ow_geo::Geodetic| {
        let local = session.frame.to_local(place.to_ecef());
        (local.x, -local.z)
    };
    Some(([at(from), at(to)], from.to_ecef().distance(to.to_ecef())))
}

/// Tows one car with another on the adapter `physics` makes and reports how
/// it went, or says what went wrong.
pub fn check_tow(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<TowReport, String> {
    use PlayerActivity::{Driving, OnFoot};
    let coast = Coast::with_town()?;
    let start = coast.place(0.0, 0.0);
    let mut session = Session::start(physics(), coast, |config| {
        config.carries = vec![("rope".to_owned(), 1)];
        for (rule, value) in [
            ("traffic.density", 0.0),
            ("traffic.parked_share", 0.6),
            ("time.fixed_hour", 3.5),
            ("law.enabled", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    session.run("the cars being put out", 3.0)?;

    // Those on the near side face east. One with another close behind it
    // and room to pull out.
    let near: Vec<(f64, f64)> = parked(&session, start)
        .into_iter()
        .filter(|(_, north_m)| *north_m < STREET_NORTH_M)
        .collect();
    let gap_ahead = |car: &(f64, f64)| {
        near.iter()
            .map(|other| other.0 - car.0)
            .filter(|gap_m| *gap_m > 0.1)
            .fold(f64::INFINITY, f64::min)
    };
    let pair = near
        .iter()
        .filter(|first| gap_ahead(first) > PULL_OUT_ROOM_M)
        .filter_map(|first| {
            let second = near
                .iter()
                .find(|other| (0.1..PAIR_WITHIN_M).contains(&(first.0 - other.0)))?;
            Some((*first, *second))
        })
        .min_by(|a, b| a.0.0.abs().total_cmp(&b.0.0.abs()));
    let Some((first, second)) = pair else {
        return Err(format!(
            "no two cars are parked one behind the other: {near:?}"
        ));
    };
    // On the road side, first by the back of the one ahead.
    let beside_m = first.1 + 2.2;
    walk_to(
        &mut session,
        "walking to the middle of the road",
        (first.0 - 1.5, STREET_NORTH_M),
        0.5,
        90.0,
    )?;
    walk_to(
        &mut session,
        "walking to the first car",
        (first.0 - 1.5, beside_m),
        0.3,
        20.0,
    )?;
    let one = from_bag(&mut session, "Coil of rope", false)?;
    walk_to(
        &mut session,
        "walking to the second car",
        (second.0 + 1.5, beside_m),
        0.3,
        20.0,
    )?;
    let two = from_bag(&mut session, "Coil of rope", false)?;
    expect(resource::<HaulWatch>(&session).tied == 1, || {
        format!(
            "the cars were not tied: {:?} then {:?}",
            one.panel, two.panel
        )
    })?;
    let (ends, _) = rope(&session).ok_or("the rope is not there")?;
    expect(ends[0].0 > ends[1].0 && ends[0].0 - ends[1].0 < 4.0, || {
        format!("the rope was tied to the wrong ends: {ends:?}")
    })?;

    walk_to(
        &mut session,
        "walking to the wheel",
        (first.0 + 0.5, beside_m),
        0.3,
        20.0,
    )?;
    let offered = session.status().prompt;
    expect(offered.contains("untie the rope"), || {
        format!("by a tied car the prompt is {offered:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    let from = session.until("getting into the first car", 2.0, |m| m.activity == Driving)?;
    let mut at = from;
    let mut heading_rad = FRAC_PI_2;
    let mut stretched_m: f64 = 0.0;
    session.set(|input| input.forward = 0.35);
    for _ in 0..(60.0 * super::RATE_HZ) as u32 {
        if at.distance_m(&from) >= TOWS_M {
            break;
        }
        let wanted = 9.0_f64.atan2(STREET_NORTH_M - at.north_m);
        heading_rad = at.course_rad.unwrap_or(heading_rad);
        let off = (wanted - heading_rad + PI).rem_euclid(2.0 * PI) - PI;
        session.set(|input| input.right = (off * 2.0).clamp(-1.0, 1.0) as f32);
        if let Some(moment) = session.step()? {
            at = moment;
        }
        stretched_m = stretched_m.max(rope(&session).map_or(0.0, |(_, long_m)| long_m));
    }
    let seen: HaulWatch = resource(&session);
    let (going, _) = rope(&session).ok_or_else(|| format!("the rope parted: {seen:?}"))?;
    let towed_m = (going[1].0 - ends[1].0).hypot(going[1].1 - ends[1].1);
    expect(
        at.distance_m(&from) >= TOWS_M && towed_m > TOWS_M * 0.8,
        || format!("the second car came {towed_m:.1} m along, the first is at {at:?}"),
    )?;

    // Easing off, both come to rest, one behind the other.
    session.set(|input| (input.forward, input.right) = (-0.25, 0.0));
    session.until("slowing down", 20.0, |m| m.speed_m_s < 0.4)?;
    session.set(|input| (input.forward, input.jump) = (0.0, true));
    session.run("standing", 3.0)?;
    session.set(|input| input.jump = false);
    let (_, stopped_m) = rope(&session).ok_or("the rope parted on stopping")?;

    // Out, and untie it.
    session.set(|input| input.use_presses += 1);
    session.until("getting out", 3.0, |m| m.activity == OnFoot)?;
    session.set(|input| input.crouch = true);
    session.run("stooping", 0.3)?;
    session.set(|input| input.use_presses += 1);
    session.run("untying it", 0.5)?;
    let seen: HaulWatch = resource(&session);
    expect(seen.ropes.is_empty() && seen.parted == 0, || {
        format!("the rope is still tied: {seen:?}, {:?}", session.status())
    })?;
    Ok(TowReport {
        towed_m,
        stretched_m,
        stopped_m,
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_car_tows_another_along_the_street() {
        let report = check_tow(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.stretched_m < 5.0, "{report:?}");
    }
}
