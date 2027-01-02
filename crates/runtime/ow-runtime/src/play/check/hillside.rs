//! The headless check of outdoor steps, courtyards and houses on stilts.
//!
//! A player walks up a flight of steps on a hillside, tread by tread, and from the top through
//! the way in to the courtyard of a building. Then they walk in under a house on stilts, with
//! its floor over their head.

use super::traversal::walk_to;
use super::{Coast, RINGS, Session, coast_height_m, expect};
use ow_built::{
    Building, GeoPoint, Planned, Purpose, Road, RoadKind, RoadPoint, Roof, Stilts, stand_round,
};
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity::OnFoot;

/// Between which places north of the start the hill climbs, and how steeply, in metres and
/// metres a metre.
const HILL_M: (f64, f64) = (10.0, 20.0);
const STEEP: f64 = 0.45;
/// The building with the court: how far north its front is, how wide it is each way and how far
/// in from its walls its court begins, in metres.
const FRONT_M: f64 = 25.0;
const WIDE_M: f64 = 18.0;
const IN_M: f64 = 5.0;
/// How wide and how high over the ground the way in is, in metres.
const WAY_M: (f64, f64) = (2.4, 2.6);
/// How far under the ground the building begins, in metres.
const SUNK_M: f64 = 0.3;
/// The house on stilts: between which places north of the start it stands, half as wide as it
/// is, and how far its floor is over the ground at its back, in metres.
const HOUSE_M: (f64, f64) = (11.0, 21.0);
const HOUSE_HALF_M: f64 = 6.0;
const OVER_BACK_M: f64 = 0.1;
/// How far somebody may stand over or under the ground on the steps, in metres.
const OVER_GROUND_M: (f64, f64) = (-0.12, 0.5);
/// The longest any part of it may take, in seconds.
const WITHIN_S: f64 = 40.0;

/// What the check of steps, courtyards and stilts measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HillsideReport {
    /// How much the player climbed on the steps, in metres.
    pub climbed_m: f64,
    /// How long that took, in seconds.
    pub climbed_s: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

fn hill_m(north_m: f64) -> f64 {
    (north_m.clamp(HILL_M.0, HILL_M.1) - HILL_M.0) * STEEP
}

fn ground_m(north_m: f64) -> f64 {
    coast_height_m(north_m) + hill_m(north_m)
}

fn point(coast: &Coast, (east_m, north_m): (f64, f64)) -> GeoPoint {
    let at = coast.place(east_m, north_m);
    GeoPoint::new(at.longitude_rad.to_degrees(), at.latitude_rad.to_degrees())
}

fn coast() -> Result<Coast, String> {
    Coast::shaped(RINGS, |_, north_m| ground_m(north_m))
}

/// The flight of steps up the hill.
fn steps(coast: &Coast) -> Road {
    let places = [HILL_M.0 - 1.0, HILL_M.0, HILL_M.1, HILL_M.1 + 1.0];
    Road {
        points: places
            .map(|north_m| RoadPoint {
                point: point(coast, (0.0, north_m)),
                height_m: ground_m(north_m) as f32,
            })
            .to_vec(),
        width_m: 2.0,
        kind: RoadKind::Path,
        steps: true,
        ..Road::default()
    }
}

/// The building at the top, round a court that is entered from the steps.
fn block(coast: &Coast) -> Result<Building, String> {
    let square = |half_m: f64| {
        let (south, north) = (
            FRONT_M + WIDE_M * 0.5 - half_m,
            FRONT_M + WIDE_M * 0.5 + half_m,
        );
        [
            (-half_m, south),
            (half_m, south),
            (half_m, north),
            (-half_m, north),
        ]
    };
    let inner = square(WIDE_M * 0.5 - IN_M);
    let place =
        |from: (f64, f64), _: (f64, f64)| ((from.1 - FRONT_M).abs() < 0.01).then_some(from.0.abs());
    let court = Planned {
        corners: &inner,
        way_m: (WAY_M.0, WAY_M.1 + SUNK_M),
        place: &place,
    };
    let (corners, courts) =
        stand_round(&square(WIDE_M * 0.5), &[court]).ok_or("no building round a court")?;
    Ok(Building {
        footprint: corners.iter().map(|at| point(coast, *at)).collect(),
        base_m: (ground_m(FRONT_M) - SUNK_M) as f32,
        height_m: 9.0,
        purpose: Purpose::Flats,
        courts,
        ..coast.block(0.0, 0.0)
    })
}

/// A house over the hill that stands on stilts.
fn raised(coast: &Coast) -> Building {
    let base_m = ground_m(HOUSE_M.1) + OVER_BACK_M;
    let corners = [
        (-HOUSE_HALF_M, HOUSE_M.0),
        (HOUSE_HALF_M, HOUSE_M.0),
        (HOUSE_HALF_M, HOUSE_M.1),
        (-HOUSE_HALF_M, HOUSE_M.1),
    ];
    let under = |(_, north_m): (f64, f64)| (base_m - ground_m(north_m)) as f32;
    Building {
        footprint: corners.iter().map(|at| point(coast, *at)).collect(),
        base_m: base_m as f32,
        height_m: 3.5,
        roof: Roof::Flat,
        purpose: Purpose::House,
        ground_m: vec![0.0; corners.len()],
        stilts: Some(Stilts {
            under_m: corners.map(under).to_vec(),
            deck: Some(0),
        }),
        ..coast.block(0.0, 0.0)
    }
}

fn start(physics: Box<dyn PhysicsPort>, coast: Coast) -> Result<Session, String> {
    let mut session = Session::start(physics, coast, |config| {
        for (rule, value) in [
            ("traffic.density", 0.0),
            ("traffic.parked_share", 0.0),
            ("ecology.plants", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    Ok(session)
}

/// Walks the steps, the courtyard and under the house on `physics` and reports how it went, or
/// says what went wrong. Without solid things there is nothing to walk on.
pub fn check_hillside(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<HillsideReport, String> {
    let mut report = HillsideReport {
        climbed_m: 0.0,
        climbed_s: 0.0,
        frames: 0,
    };
    if !physics().capabilities().collisions {
        return Ok(report);
    }

    let mut hill = coast()?;
    hill.site = Some((block(&hill)?, steps(&hill)));
    let mut session = start(physics(), hill)?;
    let foot = walk_to(
        &mut session,
        "going to the steps",
        (0.0, HILL_M.0 - 1.5),
        0.3,
        WITHIN_S,
    )?;
    let mut off_m = (f64::MAX, f64::MIN);
    session.set(|input| {
        input.forward = 1.0;
        input.heading_rad = 0.0;
    });
    let before = session.frames;
    let top = session.until("walking up the steps", WITHIN_S, |m| {
        let over_m = m.height_m - ground_m(m.north_m);
        off_m = (off_m.0.min(over_m), off_m.1.max(over_m));
        m.north_m > HILL_M.1 + 1.5
    })?;
    report.climbed_m = top.height_m - foot.height_m;
    report.climbed_s = f64::from(session.frames - before) / super::RATE_HZ;
    expect(
        off_m.0 > OVER_GROUND_M.0 && off_m.1 < OVER_GROUND_M.1,
        || format!("{off_m:?} m over the ground on the steps"),
    )?;
    expect(off_m.1 > 0.05, || {
        format!("walked on the hill and not on the steps: {off_m:?}")
    })?;
    let middle_m = FRONT_M + WIDE_M * 0.5;
    let court = walk_to(
        &mut session,
        "going into the courtyard",
        (0.0, middle_m),
        0.5,
        WITHIN_S,
    )?;
    expect(
        (court.height_m - ground_m(middle_m)).abs() < 0.3 && court.activity == OnFoot,
        || format!("not on the ground of the courtyard: {court:?}"),
    )?;
    report.frames += session.frames;

    let mut hill = coast()?;
    let house = raised(&hill);
    hill.site = Some((house, steps_aside(&hill)));
    let mut session = start(physics(), hill)?;
    // Beside a post and not against it.
    let in_m = HOUSE_M.0 + 2.5;
    let under = walk_to(
        &mut session,
        "going in under the house",
        (1.2, in_m),
        0.3,
        WITHIN_S,
    )?;
    expect((under.height_m - ground_m(in_m)).abs() < 0.3, || {
        format!("not on the hill under the house: {under:?}")
    })?;
    report.frames += session.frames;
    Ok(report)
}

/// A path far to the side, for a site has a building and a road.
fn steps_aside(coast: &Coast) -> Road {
    Road {
        points: [HILL_M.0, HILL_M.1]
            .map(|north_m| RoadPoint {
                point: point(coast, (-15.0, north_m)),
                height_m: ground_m(north_m) as f32,
            })
            .to_vec(),
        ..steps(coast)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_looked_at_on_the_null_engine() {
        let report = check_hillside(|| Box::new(ow_null::NullPhysics::new()));
        assert_eq!(report.map(|report| report.frames), Ok(0));
    }
}
