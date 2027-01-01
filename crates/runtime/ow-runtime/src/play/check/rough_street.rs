//! The headless check of a street that falls to its gutters and has a hole in it.
//!
//! The player drives along the made-up street: their car leans out to the gutter, knocks and
//! dips where a wheel runs through the hole, and does not where the rules say that there are no
//! holes. Of the traffic most steer round the hole and some run through it.

use super::{Coast, LEVEL, RATE_HZ, Session, coast_height_m, expect};
use crate::play::TrafficWatch;
use ow_destruction::Material;
use ow_geo::{LocalFrame, TileId};
use ow_math::{DVec3, Transform, Vec3};
use ow_port_physics::PhysicsPort;
use ow_session::{Appearance, PlayerActivity, StandIn};
use ow_sound::NoiseKind;
use ow_weather::WeatherKind;

/// How fast the player drives, in metres per second, and how far ahead of the car they steer
/// for, in metres.
const DRIVES_M_S: f64 = 9.0;
const STEERS_FOR_M: f64 = 7.0;
/// How far from the middle of the car its wheels run, in metres.
const WHEELS_OUT_M: f64 = 0.8;
/// How far past the hole the player drives, and how long before it the car goes straight, in
/// metres.
const GOES_PAST_M: f64 = 8.0;
const STRAIGHT_FOR_M: f64 = 14.0;
/// The most seconds that takes.
const MOST_SECONDS: f64 = 40.0;
/// How long the traffic is watched, in seconds.
const WATCH_SECONDS: f64 = 100.0;
/// How much the car leans at least and at most, in radians: the street falls by 0.02, and the
/// springs give a little more.
const LEANS_RAD: (f64, f64) = (0.014, 0.03);

/// What the check of a rough street measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RoughStreetReport {
    /// How much farther out to the gutter the player's car leant than the ground there falls, in
    /// radians.
    pub leant_rad: f64,
    /// How many times it knocked in the hole, and in the same drive with no holes to feel.
    pub knocks: (u32, u32),
    /// How far a corner of the car swung over the hole, up and down, in radians, and in the
    /// drive with none.
    pub swung_rad: (f64, f64),
    /// How many times a driver in traffic steered round the hole, and how many times one ran
    /// through it.
    pub traffic: (u32, u32),
}

/// How the player's car stands: the lean to the right and the pitch, in radians.
fn stands(session: &Session, at: DVec3) -> Option<(f64, f64)> {
    let world = session.simulation.server()?.world();
    let is_car = |look: &Appearance| {
        matches!(
            look,
            Appearance::Figure {
                kind: StandIn::Car,
                ..
            }
        )
    };
    let (_, transform) = world
        .iter::<Appearance>()
        .filter(|(_, look)| is_car(look))
        .filter_map(|(entity, _)| Some((entity, *world.get::<Transform>(entity)?)))
        .min_by(|a, b| {
            let away = |of: &Transform| of.translation.distance(at);
            away(&a.1).total_cmp(&away(&b.1))
        })?;
    let up = LocalFrame::at_ecef(transform.translation).up;
    let rises = |way: Vec3| transform.rotation.rotate(way).as_dvec3().dot(up).asin();
    Some((-rises(Vec3::X), rises(-Vec3::Z)))
}

/// Has the player drive over the hole with holes `much` times as deep as they are drawn.
/// `in_rain` has the street wet. The knocks come with how many of them splashed.
fn drive(
    physics: Box<dyn PhysicsPort>,
    much: f64,
    in_rain: bool,
) -> Result<(f64, (u32, u32), f64), String> {
    let mut coast = Coast::with_town()?;
    coast.is_rough = true;
    let start = coast.start;
    let id = TileId::containing(LEVEL, start.latitude_rad, start.longitude_rad);
    let mut tile = ow_built::BuiltTile::empty(id);
    tile.roads.push(coast.rough_street(id));
    let sent = ow_built::BuiltTile::decode(&tile.encode()).map_err(|error| error.to_string())?;
    let holes = ow_built::potholes(&sent);
    let hole = holes
        .iter()
        .find(|hole| super::is_in_the_way_west(hole))
        .ok_or("the made-up street has no hole")?;
    let place =
        ow_geo::Geodetic::from_degrees(hole.point.latitude_deg, hole.point.longitude_deg, 0.0);
    let level = ow_geo::Geodetic::new(start.latitude_rad, start.longitude_rad, 0.0);
    let local = LocalFrame::at(level).to_local(place.to_ecef());
    let (hole_west_m, hole_north_m) = (-local.x, -local.z);
    // With the wheel that is nearer the middle of the lane from there.
    let in_lane_m = hole.left_m - f64::from(super::STREET_WIDTH_M) * 0.25;
    let steers_for_m = hole_north_m - WHEELS_OUT_M.copysign(in_lane_m);
    let kind = if in_rain {
        WeatherKind::Rain
    } else {
        WeatherKind::Clear
    };
    let mut session = Session::start(physics, coast, |config| {
        config.set_local_hour(12.0);
        for (rule, value) in [
            ("traffic.density", 0.0),
            ("traffic.parked_share", 0.0),
            ("traffic.potholes", much),
            ("conflict.enabled", 0.0),
            ("ecology.plants", 0.0),
            ("weather.fixed", f64::from(kind.number())),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("the town settling", 1.0)?;
    super::round::into_the_car(&mut session)?;
    let mut course = 0.0_f64;
    let (mut leant, mut pitched) = (Vec::new(), (f64::MAX, f64::MIN));
    for _ in 0..(MOST_SECONDS * RATE_HZ) as u32 {
        let Some(moment) = session.step()? else {
            continue;
        };
        if let Some(now) = moment.course_rad {
            course = now;
        }
        let to_hole_m = hole_west_m + moment.east_m;
        if to_hole_m < -GOES_PAST_M {
            break;
        }
        let at = session.frame.to_world(DVec3::new(
            moment.east_m,
            moment.height_m - start.height_m,
            -moment.north_m,
        ));
        if let Some((right_rad, pitch_rad)) = stands(&session, at) {
            if (3.0..STRAIGHT_FOR_M).contains(&to_hole_m) {
                leant.push(right_rad);
            }
            if to_hole_m < 3.0 {
                pitched = (pitched.0.min(pitch_rad), pitched.1.max(pitch_rad));
            }
        }
        let wanted = (-STEERS_FOR_M).atan2(steers_for_m - moment.north_m);
        let turn = ow_math::wrap_angle(wanted - course);
        session.set(|input| {
            input.right = (turn * 2.0).clamp(-1.0, 1.0) as f32;
            input.forward = if moment.speed_m_s < DRIVES_M_S {
                0.6
            } else {
                0.0
            };
        });
    }
    expect(!leant.is_empty() && pitched.1 > pitched.0, || {
        format!("the player did not come to the hole {hole_west_m:.0} m west")
    })?;
    let knocks_as = NoiseKind::Struck(Material::Steel, Material::Concrete);
    let heard = [knocks_as, NoiseKind::Puddle].map(|kind| super::sound::said(&session, kind));
    // The ground rises to the north, on the right of whoever goes west.
    let [south_m, north_m] = [-1.0, 1.0].map(|aside_m| coast_height_m(steers_for_m + aside_m));
    let ground_rad = ((north_m - south_m) / 2.0).atan();
    Ok((
        leant.iter().sum::<f64>() / leant.len() as f64 + ground_rad,
        heard.into(),
        pitched.1 - pitched.0,
    ))
}

/// Watches the traffic of the street: how many steered round the hole and ran through it.
fn traffic(physics: Box<dyn PhysicsPort>) -> Result<(u32, u32), String> {
    let mut coast = Coast::with_town()?;
    coast.is_rough = true;
    let mut session = Session::start(physics, coast, |config| {
        config.set_local_hour(12.0);
        for (rule, value) in [("traffic.density", 5.0), ("traffic.parked_share", 0.0)] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.run("traffic on the street", WATCH_SECONDS)?;
    let world = session.simulation.server().map(|server| server.world());
    let watch = world
        .and_then(|world| world.resource::<TrafficWatch>())
        .copied()
        .unwrap_or_default();
    Ok((watch.kept_off_holes, watch.through_holes))
}

/// Drives along a street with a crown and a hole on the adapters `physics` makes and reports
/// what was felt of them, or says what went wrong.
pub fn check_rough_street(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<RoughStreetReport, String> {
    let (leant_rad, (felt, dry_splashes), swung) = drive(physics(), 1.0, false)?;
    let (_, (none, _), level) = drive(physics(), 0.0, false)?;
    let (_, (_, wet_splashes), _) = drive(physics(), 1.0, true)?;
    let report = RoughStreetReport {
        leant_rad,
        knocks: (felt, none),
        swung_rad: (swung, level),
        traffic: traffic(physics())?,
    };
    expect((LEANS_RAD.0..LEANS_RAD.1).contains(&leant_rad), || {
        format!("the car did not lean with the street: {report:?}")
    })?;
    // Once for the wheel in front, and once for the one behind it if it runs through too.
    expect((1..=2).contains(&felt) && none == 0, || {
        format!("the hole was not heard: {report:?}")
    })?;
    expect(dry_splashes == 0 && wet_splashes > 0, || {
        format!("the hole splashed {dry_splashes} times when dry and {wet_splashes} when full")
    })?;
    expect(swung > level * 1.5, || {
        format!("the hole was not felt: {report:?}")
    })?;
    expect(report.traffic.0 > report.traffic.1, || {
        format!("the traffic did not steer round the hole: {report:?}")
    })?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_street_is_felt_to_fall_to_its_gutter_and_to_have_a_hole() {
        let report = check_rough_street(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.traffic.0 >= 2, "{report:?}");
    }
}
