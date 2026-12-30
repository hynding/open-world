//! The headless check that landmarks stand in place of what the map has.
//!
//! A small tower stands in the middle of where the made-up house was. The
//! house is gone, so a player walks through where its wall used to be, and
//! the tower is solid, so they are stopped at its foot.
//!
//! A shelter on one post stands in the way of a car, which brings the post
//! down and the roof with it. The ride beside it is shut then, also in a
//! session carried on from a save, and the shelter is put up again when
//! everybody has been away for a while.

use super::traversal::walk_to;
use super::{
    Coast, HOUSE_EAST_M, HOUSE_HALF_DEPTH_M, HOUSE_NORTH_M, Session, coast_height_m, expect,
};
use crate::play::{DamageWatch, LandmarkWatch};
use crate::{Cleared, LandmarkModel, PlacedLandmark};
use ow_assembly::{Assembly, Connection, DropLeg, DropShape, DropTower, Part, Piece, Ride};
use ow_destruction::Material;
use ow_math::Vec3;
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, SaveGame};
use std::sync::Arc;

/// How wide and high the tower is, in metres.
const TOWER_WIDE_M: f32 = 3.0;
const TOWER_HIGH_M: f32 = 8.0;
/// A block larger than this is not the house, in square metres.
const HOUSE_MOST_M2: f64 = 200.0;
/// How near the tower's wall the middle of whoever is stopped by it may
/// be, in metres.
const HELD_OFF_M: std::ops::Range<f64> = 0.1..1.0;

/// What the check of landmarks measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LandmarkReport {
    /// How far the player walked past where the house's wall had been, in
    /// metres.
    pub through_m: f64,
    /// How far from the tower's wall they were stopped, in metres; nothing
    /// on an adapter without solid walls.
    pub held_off_m: Option<f64>,
}

fn tower(coast: &Coast) -> PlacedLandmark {
    let mut foot = coast.place(HOUSE_EAST_M, HOUSE_NORTH_M);
    foot.height_m = coast_height_m(HOUSE_NORTH_M);
    let size = Vec3::new(TOWER_WIDE_M, TOWER_HIGH_M, TOWER_WIDE_M);
    PlacedLandmark {
        name: "Test Tower".to_owned(),
        foot,
        facing_rad: 0.0,
        model: Arc::new(LandmarkModel {
            // One part on nothing cannot be out of order.
            assembly: Assembly::new(vec![Part {
                name: "tower".to_owned(),
                on: None,
                at: Vec3::ZERO,
                connection: Connection::Fixed,
                pieces: vec![Piece::block(Vec3::ZERO, size, [0.8, 0.8, 0.8, 1.0])],
            }])
            .unwrap_or_default(),
            rides: Vec::new(),
            rooms: Vec::new(),
            flags: Vec::new(),
            made_of: None,
            ..LandmarkModel::default()
        }),
        cleared: vec![Cleared::at(foot, HOUSE_MOST_M2)],
    }
}

/// Walks at a landmark on the adapters `physics` makes and reports where
/// the player was stopped, or says what went wrong.
pub fn check_landmark(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<LandmarkReport, String> {
    let adapter = physics();
    let can = adapter.capabilities();
    let solid = can.shape_casts && can.triangle_meshes;
    let coast = Coast::new()?;
    let tower = tower(&coast);
    let mut session = Session::start(adapter, coast, |config| config.landmarks = vec![tower])?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    walk_to(
        &mut session,
        "walking round to it",
        (HOUSE_EAST_M, HOUSE_NORTH_M - 12.0),
        0.6,
        60.0,
    )?;
    session.set(|input| {
        input.heading_rad = 0.0;
        input.forward = 1.0;
    });
    let wall_m = HOUSE_NORTH_M - f64::from(TOWER_WIDE_M) * 0.5;
    let stopped = session.run("walking at the tower", 8.0)?;
    let through_m = stopped.north_m - (HOUSE_NORTH_M - HOUSE_HALF_DEPTH_M);
    expect(through_m > 1.0, || {
        format!("the house is still there: stopped {through_m:.2} m past its wall")
    })?;
    let off_m = wall_m - stopped.north_m;
    expect(!solid || HELD_OFF_M.contains(&off_m), || {
        format!("the tower did not hold the player: {off_m:.2} m from its wall")
    })?;
    Ok(LandmarkReport {
        through_m,
        held_off_m: solid.then_some(off_m),
    })
}

/// Where the shelter's post is, in metres north of the start, straight ahead
/// of the car.
const SHELTER_NORTH_M: f64 = 160.0;
const SHELTER_EAST_M: f64 = 3.5;
/// How thick and how high its post is, in metres.
const POST_M: (f32, f32) = (0.12, 4.0);
/// How high the bar over the way is, in metres.
const OVER_CAR_M: f32 = 1.95;
/// How far north of it the way on to its ride is, in metres.
const RIDE_M: f32 = 6.0;
/// How long everybody is away until it is mended, in seconds.
const MENDS_S: f64 = 2.0;

/// What the check of a landmark that breaks measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BrokenLandmarkReport {
    /// How fast the car was going when it reached the post, in metres per
    /// second, and just after.
    pub struck_at_m_s: f64,
    /// How fast it was going just after, in metres per second.
    pub kept_m_s: f64,
    /// How many pieces came down with the post.
    pub fallen: u32,
    /// How many loose pieces were left.
    pub loose: usize,
}

fn shelter(coast: &Coast) -> Result<PlacedLandmark, String> {
    let mut foot = coast.place(SHELTER_EAST_M, SHELTER_NORTH_M);
    foot.height_m = coast_height_m(SHELTER_NORTH_M);
    let (thick, high) = POST_M;
    let grey = [0.4, 0.4, 0.4, 1.0];
    let block = |at: Vec3, size: Vec3| Piece::block(at, size, grey);
    let there_and_back = [1.0, 0.0].map(|to_m| DropLeg {
        to_m,
        gathers_m_s2: 1.0,
        most_m_s: 1.0,
        brakes_m_s2: 1.0,
        waits_s: 0.0,
    });
    let ride = DropTower::new(DropShape {
        sides: 1,
        seats: vec![Vec3::Z * -RIDE_M],
        door: Vec3::Z * -RIDE_M,
        legs: there_and_back.to_vec(),
        stands_s: 30.0,
        ..DropShape::default()
    })
    .map_err(|error| error.to_string())?;
    Ok(PlacedLandmark {
        name: "Test Shelter".to_owned(),
        foot,
        facing_rad: 0.0,
        model: Arc::new(LandmarkModel {
            assembly: Assembly::new(vec![Part {
                name: "shelter".to_owned(),
                on: None,
                at: Vec3::ZERO,
                connection: Connection::Fixed,
                pieces: vec![
                    block(Vec3::Y * (high * 0.5), Vec3::new(thick, high, thick)),
                    block(Vec3::Y * (high + 0.1), Vec3::new(3.0, 0.2, 3.0)),
                    block(Vec3::Y * (high + 0.4), Vec3::new(1.0, 0.4, 0.1)),
                    // A kiosk beside it that stands by itself.
                    block(Vec3::new(9.0, 1.0, 0.0), Vec3::new(2.0, 2.0, 2.0)),
                    // A bar on a post beyond it, just over the roof of a car.
                    block(Vec3::new(-4.0, 1.1, -2.4), Vec3::new(thick, 2.2, thick)),
                    block(Vec3::new(-1.0, OVER_CAR_M, -2.4), Vec3::new(6.0, 0.1, 0.1)),
                ],
            }])
            .unwrap_or_default(),
            rides: vec![Ride::Drop(ride)],
            made_of: Some(Material::Steel),
            ..LandmarkModel::default()
        }),
        cleared: Vec::new(),
    })
}

/// Drives a car into a landmark that breaks on the adapters `physics` makes
/// and reports what became of it, or says what went wrong.
pub fn check_broken_landmark(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<BrokenLandmarkReport, String> {
    use PlayerActivity::{Driving, OnFoot};
    let start = |load: Option<SaveGame>| -> Result<Session, String> {
        let coast = Coast::new()?;
        let shelter = shelter(&coast)?;
        Session::start(physics(), coast, |config| {
            config.landmarks = vec![shelter];
            config.load = load;
            let _ = config.rules.set("ecology.plants", 0.0);
            let _ = config.rules.set("destruction.landmark_mends_s", MENDS_S);
        })
    };
    let seen = |session: &Session| {
        let server = session.simulation.server();
        let world = server.map(|server| server.world());
        let watch = world.and_then(|world| world.resource::<LandmarkWatch>());
        watch.copied().unwrap_or_default()
    };
    let mut session = start(None)?;
    let stood = session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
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
    session.set(|input| input.forward = 1.0);
    let nearing = session.until("driving to the shelter", 60.0, |m| {
        m.north_m >= SHELTER_NORTH_M - 4.0
    })?;
    expect(seen(&session) == LandmarkWatch::default(), || {
        "it broke before the car reached it".to_owned()
    })?;
    let through = session.until("driving through the post", 10.0, |m| {
        m.north_m >= SHELTER_NORTH_M + 3.0
    })?;
    let broken = seen(&session);
    expect(
        (broken.struck_down, broken.fallen, broken.broken) == (1, 2, 1),
        || {
            format!(
                "a car at {:.1} m/s did not bring down the post and what it holds: {broken:?}",
                nearing.speed_m_s
            )
        },
    )?;
    expect(
        (1.0..nearing.speed_m_s).contains(&through.speed_m_s),
        || format!("breaking the post took nothing from the car: {through:?}"),
    )?;
    // The save is brought up to date once a second.
    session.run("the pieces falling", 1.2)?;
    let after = seen(&session);
    expect(after.struck_down == 1, || {
        format!("the car struck what it drove under: {after:?}")
    })?;
    let world = session.simulation.server().map(|server| server.world());
    let loose = world
        .and_then(|world| world.resource::<DamageWatch>())
        .map_or(0, |watch| watch.pieces);
    expect(loose >= 2, || format!("it left only {loose} loose pieces"))?;
    let save = world
        .and_then(|world| world.resource::<SaveGame>())
        .cloned()
        .ok_or("the session keeps no save")?;

    // Off and away: it is put up again.
    session.until("driving on", 90.0, |m| m.north_m > SHELTER_NORTH_M + 420.0)?;
    session.run("being away", MENDS_S + 1.0)?;
    let mended = seen(&session);
    expect((mended.mended, mended.broken) == (1, 0), || {
        format!("it was not mended: {mended:?}")
    })?;

    let mut again = start(Some(save))?;
    again.until("standing where it was saved", 30.0, |m| {
        m.activity == OnFoot
    })?;
    let door = (SHELTER_EAST_M, SHELTER_NORTH_M + f64::from(RIDE_M));
    walk_to(&mut again, "walking to the ride", door, 0.8, 60.0)?;
    let prompt = again.status().prompt;
    expect(prompt == "The Test Shelter is broken and shut", || {
        format!("beside the ride of a broken landmark it says {prompt:?}")
    })?;
    again.set(|input| input.use_presses += 1);
    let still = again.run("asking for a ride that is shut", 0.5)?;
    expect(still.activity == OnFoot, || {
        "a broken ride took someone".to_owned()
    })?;
    Ok(BrokenLandmarkReport {
        struck_at_m_s: nearing.speed_m_s,
        kept_m_s: through.speed_m_s,
        fallen: broken.fallen,
        loose,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_landmark_stands_in_place_of_the_block() {
        let report = check_landmark(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.through_m > 1.0);
        assert_eq!(report.held_off_m, None, "the null adapter has no walls");
    }

    #[test]
    fn a_car_brings_a_shelter_down() {
        let report = check_broken_landmark(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.struck_at_m_s > 12.0, "{report:?}");
    }
}
