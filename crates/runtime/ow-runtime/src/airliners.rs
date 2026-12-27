//! Airliners that pass over: where each is, worked out from the time all players share, and
//! what one looks like.

use ow_geo::Geodetic;
use ow_math::{DVec3, SeededRng, Vec3};
use ow_port_render::MeshData;
use std::f32::consts::TAU;

/// A way through the air that airliners take one after another.
#[derive(Debug, Clone, PartialEq)]
pub struct AirRoute {
    /// The places it goes by, in order, each with its height.
    pub points: Vec<Geodetic>,
    /// How fast they go, in metres per second.
    pub speed_m_s: f64,
    /// How long after one the next comes, in seconds, if there is one.
    pub every_s: f64,
    /// The share of those times, from 0 to 1, that have one by day. By night fewer do.
    pub share: f64,
    /// Whether they are so high that they leave trails behind them.
    pub leaves_trails: bool,
}

/// How many of the airliners of the day fly at night, as a share, and between which hours
/// that is.
const AT_NIGHT: f64 = 0.3;
const NIGHT_HOURS: (f64, f64) = (23.5, 6.0);
/// The share of those high up that leave a trail: the air has to be right for it.
const TRAILS: f64 = 0.6;
/// How far apart the places are that the way they point is taken from, in seconds.
const LOOK_S: f64 = 0.5;
/// Mixed into the time to deal flights out.
const SALT: u64 = 0x666c_6967_6874;

/// An airliner in the air.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Flight {
    /// Always the same for one flight.
    pub(crate) id: u64,
    /// Where it is, in Earth-centred metres, and where it was a moment ago.
    pub(crate) at: DVec3,
    /// The way it goes, 1 long.
    pub(crate) ahead: DVec3,
    /// How long it has been on its way, in seconds.
    pub(crate) gone_s: f64,
    pub(crate) leaves_trail: bool,
}

/// Where a route is so far along it, in metres, as a curve through its places.
fn along(places: &[DVec3], mut far_m: f64) -> Option<DVec3> {
    for (number, pair) in places.windows(2).enumerate() {
        let [from, to] = pair else { continue };
        let length_m = from.distance(*to);
        if far_m > length_m {
            far_m -= length_m;
            continue;
        }
        let share = far_m / length_m.max(1.0);
        let before = number
            .checked_sub(1)
            .and_then(|before| places.get(before))
            .copied()
            .unwrap_or(*from * 2.0 - *to);
        let after = places.get(number + 2).copied().unwrap_or(*to * 2.0 - *from);
        // The curve of Catmull and Rom.
        let (s, s2, s3) = (share, share * share, share * share * share);
        return Some(
            (*from * 2.0
                + (*to - before) * s
                + (before * 2.0 - *from * 5.0 + *to * 4.0 - after) * s2
                + (*from * 3.0 - before - *to * 3.0 + after) * s3)
                * 0.5,
        );
    }
    None
}

/// The airliners on a route at `seconds` of the time everybody shares, at an hour of the
/// day.
pub(crate) fn flights(route: &AirRoute, number: u64, seconds: f64, hour: f64) -> Vec<Flight> {
    let places: Vec<DVec3> = route.points.iter().map(Geodetic::to_ecef).collect();
    let length_m: f64 = places
        .windows(2)
        .map(|pair| match pair {
            [from, to] => from.distance(*to),
            _ => 0.0,
        })
        .sum();
    let (speed_m_s, every_s) = (route.speed_m_s.max(1.0), route.every_s.max(1.0));
    let takes_s = length_m / speed_m_s;
    let first = ((seconds - takes_s) / every_s).floor() as i64 - 1;
    let last = (seconds / every_s).floor() as i64;
    let is_night = hour >= NIGHT_HOURS.0 || hour < NIGHT_HOURS.1;
    let share = route.share * if is_night { AT_NIGHT } else { 1.0 };
    (first..=last)
        .filter_map(|turn| {
            let mut rng = SeededRng::new(SALT).fork(number).fork(turn as u64);
            let id = rng.next_u64();
            if rng.next_f64() > share {
                return None;
            }
            let from_s = (turn as f64 + rng.next_f64() * 0.6) * every_s;
            let gone_s = seconds - from_s;
            let at = along(&places, gone_s * speed_m_s).filter(|_| gone_s >= LOOK_S)?;
            let was = along(&places, (gone_s - LOOK_S) * speed_m_s)?;
            Some(Flight {
                id,
                at,
                ahead: (at - was).normalize_or(DVec3::X),
                gone_s,
                leaves_trail: route.leaves_trails && rng.next_f64() < TRAILS,
            })
        })
        .collect()
}

/// Where a flight of a route was so long ago, in seconds.
pub(crate) fn earlier(route: &AirRoute, flight: &Flight, ago_s: f64) -> Option<DVec3> {
    let places: Vec<DVec3> = route.points.iter().map(Geodetic::to_ecef).collect();
    let gone_s = flight.gone_s - ago_s;
    (gone_s >= 0.0)
        .then(|| along(&places, gone_s * route.speed_m_s))
        .flatten()
}

/// How long an airliner is and how far its wings reach from the middle, in metres.
const LONG_M: f32 = 38.0;
pub(crate) const HALF_SPAN_M: f32 = 17.5;
/// How thick its hull is from the middle, in metres, and of how many sides it is drawn.
const HULL_M: f32 = 1.95;
const SIDES: usize = 10;
/// The hull from nose to tail: how far back, as a share of its length, how thick, as a
/// share of its thickest, and how far up its middle is, in metres.
const HULL: [(f32, f32, f32); 8] = [
    (0.0, 0.05, -0.5),
    (0.02, 0.45, -0.35),
    (0.06, 0.82, -0.12),
    (0.12, 1.0, 0.0),
    (0.66, 1.0, 0.0),
    (0.82, 0.72, 0.45),
    (0.94, 0.34, 1.0),
    (1.0, 0.08, 1.35),
];
const WHITE: [f32; 4] = [0.82, 0.83, 0.85, 1.0];
const BELLY: [f32; 4] = [0.55, 0.57, 0.6, 1.0];
const WING: [f32; 4] = [0.5, 0.52, 0.55, 1.0];
const ENGINE: [f32; 4] = [0.35, 0.36, 0.39, 1.0];
/// The colours of the tails of the airlines there are, which are made up.
pub(crate) const TAILS: [[f32; 4]; 5] = [
    [0.03, 0.09, 0.35, 1.0],
    [0.5, 0.03, 0.04, 1.0],
    [0.02, 0.22, 0.2, 1.0],
    [0.75, 0.3, 0.02, 1.0],
    [0.25, 0.05, 0.3, 1.0],
];

fn push_quad(mesh: &mut MeshData, corners: [Vec3; 4], color: [f32; 4]) {
    let [a, b, c, d] = corners;
    let normal = (c - a).cross(d - b).normalize_or(Vec3::Y);
    let first = mesh.positions.len() as u32;
    for corner in corners {
        mesh.positions.push(corner.to_array());
        mesh.normals.push(normal.to_array());
        mesh.colors.push(color);
    }
    mesh.indices
        .extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
}

/// Adds a flat part between a root and a tip, each given by its front and its back edge,
/// `thick` metres thick at the root and a third of that at the tip along `face`.
fn push_fin(
    mesh: &mut MeshData,
    root: (Vec3, Vec3),
    tip: (Vec3, Vec3),
    (face, thick): (Vec3, f32),
    color: [f32; 4],
) {
    let (at_root, at_tip) = (face * (thick * 0.5), face * (thick / 6.0));
    let upper = [
        root.0 + at_root,
        tip.0 + at_tip,
        tip.1 + at_tip,
        root.1 + at_root,
    ];
    let lower = [
        root.0 - at_root,
        tip.0 - at_tip,
        tip.1 - at_tip,
        root.1 - at_root,
    ];
    // Which way round the corners go depends on the side it is on.
    let turns = (upper[2] - upper[0]).cross(upper[3] - upper[1]).dot(face) < 0.0;
    let mut put = |[a, b, c, d]: [Vec3; 4]| {
        let corners = if turns { [d, c, b, a] } else { [a, b, c, d] };
        push_quad(mesh, corners, color);
    };
    put(upper);
    put([lower[3], lower[2], lower[1], lower[0]]);
    put([lower[0], lower[1], upper[1], upper[0]]);
    put([lower[2], lower[3], upper[3], upper[2]]);
    put([lower[1], lower[2], upper[2], upper[1]]);
}

/// Adds a tube round -Z through rings given by how far back they are, how thick and how far
/// up, in metres.
fn push_tube(
    mesh: &mut MeshData,
    middle: Vec3,
    rings: &[(f32, f32, f32)],
    color: impl Fn(f32) -> [f32; 4],
) {
    let corner = |(back, thick, up): (f32, f32, f32), side: usize| {
        let (sin, cos) = (side as f32 / SIDES as f32 * TAU).sin_cos();
        middle + Vec3::new(sin * thick, cos * thick + up, back)
    };
    for pair in rings.windows(2) {
        let [front, behind] = pair else { continue };
        for side in 0..SIDES {
            let up = ((side as f32 + 0.5) / SIDES as f32 * TAU).cos();
            let corners = [
                corner(*front, side + 1),
                corner(*front, side),
                corner(*behind, side),
                corner(*behind, side + 1),
            ];
            push_quad(mesh, corners, color(up));
        }
    }
}

/// An airliner with two engines whose nose points to -Z, round the middle of its hull, in
/// metres. Its tail has the colour.
pub(crate) fn airliner_mesh(tail: [f32; 4]) -> MeshData {
    let mut mesh = MeshData::default();
    let hull = HULL.map(|(back, thick, up)| ((back - 0.45) * LONG_M, thick * HULL_M, up));
    push_tube(&mut mesh, Vec3::ZERO, &hull, |up| {
        if up > -0.4 { WHITE } else { BELLY }
    });
    for side in [-1.0, 1.0] {
        let at = |out: f32, up: f32, back: f32| Vec3::new(side * out, up, back);
        push_fin(
            &mut mesh,
            (at(1.2, -1.0, -5.0), at(1.2, -1.0, 3.2)),
            (at(HALF_SPAN_M, 0.7, 4.6), at(HALF_SPAN_M, 0.7, 6.2)),
            (Vec3::Y, 0.9),
            WING,
        );
        push_fin(
            &mut mesh,
            (at(0.4, 1.3, 15.6), at(0.4, 1.3, 19.2)),
            (at(6.2, 1.9, 18.8), at(6.2, 1.9, 20.6)),
            (Vec3::Y, 0.35),
            WING,
        );
        let engine = [
            (-5.4, 0.9, 0.0),
            (-4.9, 1.1, 0.0),
            (-3.0, 1.05, 0.0),
            (-1.4, 0.6, 0.0),
        ];
        push_tube(&mut mesh, at(5.8, -1.9, 0.0), &engine, |_| ENGINE);
        push_tube(
            &mut mesh,
            at(5.8, -1.9, 0.0),
            &[(-5.0, 0.0, 0.0), (-5.0, 1.0, 0.0)],
            |_| [0.02, 0.02, 0.02, 1.0],
        );
    }
    push_fin(
        &mut mesh,
        (Vec3::new(0.0, 1.5, 13.6), Vec3::new(0.0, 1.9, 19.8)),
        (Vec3::new(0.0, 8.0, 18.9), Vec3::new(0.0, 8.0, 21.4)),
        (Vec3::X, 0.45),
        tail,
    );
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    fn route() -> AirRoute {
        AirRoute {
            points: vec![
                Geodetic::from_degrees(34.05, -119.0, 4_000.0),
                Geodetic::from_degrees(34.02, -118.6, 2_600.0),
                Geodetic::from_degrees(34.01, -118.3, 2_000.0),
            ],
            speed_m_s: 130.0,
            every_s: 100.0,
            share: 0.8,
            leaves_trails: true,
        }
    }

    #[test]
    fn they_come_one_after_another_and_go_smoothly() {
        let route = route();
        let now = flights(&route, 1, 5_000.0, 12.0);
        assert!((3..8).contains(&now.len()), "{}", now.len());
        assert_eq!(now, flights(&route, 1, 5_000.0, 12.0));
        let later = flights(&route, 1, 5_001.0, 12.0);
        for flight in &now {
            let Some(next) = later.iter().find(|next| next.id == flight.id) else {
                continue;
            };
            let gone_m = next.at.distance(flight.at);
            assert!((95.0..190.0).contains(&gone_m), "{gone_m} m in a second");
            let height_m = Geodetic::from_ecef(flight.at).height_m;
            assert!((1_900.0..4_100.0).contains(&height_m), "{height_m}");
            assert!(
                (next.at - flight.at)
                    .normalize_or(DVec3::X)
                    .dot(flight.ahead)
                    > 0.99
            );
        }
        let by_night: usize = (0..50)
            .map(|step| flights(&route, 1, f64::from(step) * 500.0, 3.0).len())
            .sum();
        let by_day: usize = (0..50)
            .map(|step| flights(&route, 1, f64::from(step) * 500.0, 12.0).len())
            .sum();
        assert!(by_night * 2 < by_day, "{by_night} and {by_day}");
    }

    #[test]
    fn one_is_as_large_as_an_airliner_and_its_faces_look_outwards() {
        let mesh = airliner_mesh(TAILS[0]);
        let reach = |axis: usize| {
            let along = mesh.positions.iter().map(|at| at[axis]);
            let (least, most) = along.fold((f32::MAX, f32::MIN), |(least, most), at| {
                (least.min(at), most.max(at))
            });
            most - least
        };
        assert!((34.0..36.0).contains(&reach(0)));
        assert!((37.0..40.0).contains(&reach(2)));
        for (at, normal) in mesh.positions.iter().zip(&mesh.normals).take(SIDES * 4 * 5) {
            let out = Vec3::new(at[0], at[1] - 0.4, 0.0);
            let normal = Vec3::from_array(*normal);
            assert!(out.dot(normal) > -0.6, "{at:?} faces {normal:?}");
        }
        for corners in mesh.indices.as_chunks::<3>().0 {
            let [a, b, c] = corners.map(|index| Vec3::from_array(mesh.positions[index as usize]));
            let normal = Vec3::from_array(mesh.normals[corners[0] as usize]);
            assert!((b - a).cross(c - a).dot(normal) > -1e-3);
        }
    }
}
