//! The headless check of caves and overhanging rock.
//!
//! Someone walks into a cave in the side of a hill to where it ends and out of it again, and
//! stands on its floor all the way. Then they walk up the hill over it, and stand on the hill.
//! They stand under the edge of a leaning rock, and swim through an arch in the sea.

use super::traversal::walk_to;
use super::{Coast, RATE_HZ, RINGS, Session, coast_height_m, expect};
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity::{OnFoot, Swimming};
use ow_terrain::{Cave, CaveSection, Crag, Stone};

/// Where the hill begins to rise and how much further its top is, in metres north of the
/// start, how high it is, and how far it goes down to its sides, in metres.
const HILL_NORTH_M: f64 = 18.0;
const HILL_RISES_M: f64 = 10.0;
const HILL_HIGH_M: f64 = 10.0;
const HILL_ASIDE_M: f64 = 40.0;
/// Where the cave begins and ends, in metres north of the start, how wide it is to each side
/// of its middle and how high.
const CAVE_NORTH_M: [f64; 2] = [16.0, 40.0];
const CAVE_HALF_M: f64 = 2.2;
const CAVE_HIGH_M: f64 = 3.0;
/// How far apart the sections of a cave are, in metres.
const SECTION_M: f64 = 3.0;
/// How thick the rock round a mouth is, in metres.
const THICK_M: f64 = 0.8;
/// Where the leaning rock is, in metres east and north of the start, how far it reaches from
/// there, and how high its edge is.
const CRAG_AT_M: (f64, f64) = (-14.0, 8.0);
const CRAG_HALF_M: f64 = 2.6;
const CRAG_EDGE_M: f64 = 2.3;
/// How large its foot is and how far that is moved to the west, as shares of its reach.
const CRAG_FOOT: f64 = 0.55;
const CRAG_FOOT_ASIDE: f64 = 0.32;
/// How far from its middle someone stands under its edge, in metres to the east.
const UNDER_IT_M: f64 = 1.7;
/// Where the arch in the sea begins and ends, in metres north of the start, and how wide it
/// is to each side of its middle.
const ARCH_NORTH_M: [f64; 2] = [-96.0, -78.0];
const ARCH_HALF_M: f64 = 3.0;
/// The height its walls stand on, and how high it is over that, in metres.
const ARCH_FOOT_M: f64 = -6.0;
const ARCH_HIGH_M: f64 = 9.0;
/// How far someone may be from the height they should be at, in metres.
const HEIGHT_SLACK_M: f64 = 0.4;
/// The longest any part of it may take, in seconds.
const WITHIN_S: f64 = 60.0;

/// What the check of caves measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CaveReport {
    /// How far under the ground above it whoever walked into the cave was, in metres.
    pub under_m: f64,
    /// The farthest they ever were from the height of its floor, in metres.
    pub off_floor_m: f64,
    /// How far they came past the last section of it, in metres, when they walked on.
    pub past_end_m: f64,
    /// How high over the ground whoever walked over the cave stood, in metres.
    pub walked_over_m: f64,
    /// How near to the middle of the foot of the leaning rock they came, in metres.
    pub foot_m: f64,
    /// How far from the middle of the arch in the sea its wall stopped a swimmer, in metres.
    pub wall_m: f64,
    /// How many frames the session took.
    pub frames: u32,
}

/// The height of the ground of the coast with the hill, in metres.
fn hill_m(east_m: f64, north_m: f64) -> f64 {
    let up = ((north_m - HILL_NORTH_M) / HILL_RISES_M).clamp(0.0, 1.0);
    let aside = (1.0 - (east_m.abs() - 10.0) / HILL_ASIDE_M).clamp(0.0, 1.0);
    coast_height_m(north_m) + HILL_HIGH_M * up * aside
}

/// The coast with a hill and rocks on it.
fn rocky_coast() -> Result<Coast, String> {
    let mut coast = Coast::shaped(RINGS, hill_m)?;
    let ways = [CAVE_NORTH_M, ARCH_NORTH_M].map(|[from_m, to_m]| {
        let steps = ((to_m - from_m) / SECTION_M).round() as usize;
        (0..=steps)
            .map(|step| coast.place(0.0, from_m + SECTION_M * step as f64))
            .collect::<Vec<_>>()
    });
    let crag_at = coast.place(CRAG_AT_M.0, CRAG_AT_M.1);
    for tile in &mut coast.tiles {
        let bounds = tile.id().bounds();
        let share = |at: &ow_geo::Geodetic| {
            [
                (at.longitude_rad - bounds.west_rad) / bounds.width_rad(),
                (at.latitude_rad - bounds.south_rad) / bounds.height_rad(),
            ]
        };
        let [cave, arch] = &ways;
        let cave = Cave {
            stone: Stone::Sandstone,
            seed: 7,
            has_floor: true,
            is_shut: true,
            leans_m: 0.8,
            sections: cave
                .iter()
                .enumerate()
                .map(|(index, at)| CaveSection {
                    at: share(at),
                    half_m: CAVE_HALF_M,
                    floor_m: cave_floor_m(),
                    high_m: CAVE_HIGH_M,
                    thick_m: if index < 5 { THICK_M } else { 0.0 },
                })
                .collect(),
        };
        let arch = Cave {
            stone: Stone::Shore,
            seed: 8,
            has_floor: false,
            is_shut: false,
            leans_m: 0.5,
            sections: arch
                .iter()
                .map(|at| CaveSection {
                    at: share(at),
                    half_m: ARCH_HALF_M,
                    floor_m: ARCH_FOOT_M,
                    high_m: ARCH_HIGH_M,
                    thick_m: 1.5,
                })
                .collect(),
        };
        let crag = Crag {
            stone: Stone::Sandstone,
            seed: 9,
            at: share(&crag_at),
            base_m: coast_height_m(CRAG_AT_M.1),
            heading_rad: 0.0,
            half_m: [CRAG_HALF_M; 2],
            high_m: 3.8,
            edge_m: CRAG_EDGE_M,
            foot: CRAG_FOOT,
            foot_aside: CRAG_FOOT_ASIDE,
        };
        *tile = tile.clone().with_rocks(vec![cave, arch], vec![crag]);
    }
    Ok(coast)
}

/// The height of the floor of the cave, in metres.
fn cave_floor_m() -> f64 {
    coast_height_m(CAVE_NORTH_M[0])
}

/// Walks into a cave and over it, under a leaning rock and through an arch in the sea on
/// `physics`, and reports how it went, or says what went wrong.
pub fn check_caves(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<CaveReport, String> {
    let is_solid = physics().capabilities().collisions;
    let mut session = Session::start(physics(), rocky_coast()?, |config| {
        for (rule, value) in [("traffic.density", 0.0), ("ecology.plants", 0.0)] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;

    // Under the leaning rock, and on against its foot.
    let (rock_east_m, rock_north_m) = CRAG_AT_M;
    let under = (rock_east_m + UNDER_IT_M, rock_north_m);
    let before = (rock_east_m + 6.0, rock_north_m);
    walk_to(&mut session, "walking to the rock", before, 0.5, WITHIN_S)?;
    let stood = walk_to(&mut session, "going under the rock", under, 0.3, 10.0)?;
    let ground_m = coast_height_m(rock_north_m);
    expect((stood.height_m - ground_m).abs() < HEIGHT_SLACK_M, || {
        format!("not on the ground under the rock: {stood:?}")
    })?;
    session.set(|input| {
        input.heading_rad = -std::f32::consts::FRAC_PI_2;
        input.forward = 1.0;
    });
    // It is round, so they may slide past it.
    let foot_east_m = rock_east_m - CRAG_FOOT_ASIDE * CRAG_HALF_M;
    let mut foot_m = f64::INFINITY;
    for _ in 0..(2.0 * RATE_HZ) as u32 {
        if let Some(moment) = session.step()? {
            let away_m = (moment.east_m - foot_east_m).hypot(moment.north_m - rock_north_m);
            foot_m = foot_m.min(away_m);
        }
    }
    expect(!is_solid || foot_m > CRAG_HALF_M * CRAG_FOOT * 0.8, || {
        format!("walked into the foot of the rock, {foot_m:.2} m from its middle")
    })?;
    walk_to(&mut session, "coming out again", before, 0.5, WITHIN_S)?;

    // Into the cave as far as it goes.
    let [mouth_m, end_m] = CAVE_NORTH_M;
    walk_to(
        &mut session,
        "walking to the cave",
        (0.0, 8.0),
        0.5,
        WITHIN_S,
    )?;
    session.set(|input| {
        input.heading_rad = 0.0;
        input.forward = 1.0;
    });
    let mut off_floor_m = 0.0_f64;
    let last = session.until("walking into the cave", WITHIN_S, |m| {
        if m.north_m > mouth_m + 1.0 {
            off_floor_m = off_floor_m.max((m.height_m - cave_floor_m()).abs());
        }
        m.north_m > end_m - 1.5
    })?;
    let under_m = hill_m(last.east_m, last.north_m) - last.height_m;
    expect(off_floor_m < HEIGHT_SLACK_M, || {
        format!("{off_floor_m:.2} m from the height of the floor of the cave")
    })?;
    let mut past_end_m = 0.0;
    if is_solid {
        let stopped = session.run("walking against the end of the cave", 2.0)?;
        past_end_m = stopped.north_m - end_m;
        expect(past_end_m < 1.5, || {
            format!("walked out through the end of the cave: {stopped:?}")
        })?;
    }
    walk_to(
        &mut session,
        "coming out of the cave",
        (0.0, 8.0),
        0.5,
        WITHIN_S,
    )?;

    // Up the side of the hill, and onto it over the cave.
    let middle_m = (mouth_m + end_m) * 0.5 + 4.0;
    let mut over = None;
    for to in [(55.0, 10.0), (55.0, middle_m), (0.0, middle_m)] {
        over = Some(walk_to(
            &mut session,
            "walking up the hill",
            to,
            0.5,
            WITHIN_S,
        )?);
    }
    let walked_over_m = over.map_or(0.0, |m| m.height_m - hill_m(m.east_m, m.north_m));
    expect(walked_over_m.abs() < HEIGHT_SLACK_M, || {
        format!("not on the hill over the cave: {over:?}")
    })?;

    // Down to the beach, and through the arch in the sea.
    let [out_m, in_m] = ARCH_NORTH_M;
    for to in [(55.0, middle_m), (55.0, 0.0), (0.0, in_m + 8.0)] {
        walk_to(&mut session, "going to the sea", to, 1.0, WITHIN_S)?;
    }
    let inside = (0.0, (out_m + in_m) * 0.5);
    let swum = walk_to(
        &mut session,
        "swimming into the arch",
        inside,
        0.5,
        WITHIN_S,
    )?;
    expect(swum.activity == Swimming, || {
        format!("not swimming in the arch: {swum:?}")
    })?;
    session.set(|input| {
        input.heading_rad = std::f32::consts::FRAC_PI_2;
        input.forward = 1.0;
    });
    let stopped = session.run("swimming against its wall", 4.0)?;
    let wall_m = stopped.east_m;
    expect(!is_solid || wall_m < ARCH_HALF_M, || {
        format!("swam through the wall of the arch: {stopped:?}")
    })?;
    if is_solid {
        walk_to(&mut session, "swimming back", inside, 0.5, WITHIN_S)?;
        walk_to(
            &mut session,
            "swimming out",
            (0.0, out_m - 5.0),
            1.0,
            WITHIN_S,
        )?;
    }
    Ok(CaveReport {
        under_m,
        off_floor_m,
        past_end_m,
        walked_over_m,
        foot_m,
        wall_m,
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn people_walk_into_caves_and_over_them_and_swim_through_arches() {
        let report = check_caves(|| Box::new(ow_null::NullPhysics::new())).unwrap();
        assert!(report.under_m > HILL_HIGH_M - 1.0, "{report:?}");
    }
}
