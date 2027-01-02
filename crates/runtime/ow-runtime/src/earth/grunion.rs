//! Grunion on the sand at the water's edge, on the nights they run.
//!
//! The server only says how strong the run is. Where the fish are follows from the
//! ground, the level of the sea and the clock, so that players side by side see the
//! same ones and none of them is sent.

use crate::ClientPorts;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, Transform, Vec3};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderPort,
};
use std::f64::consts::TAU;

/// How far from the eye they are drawn, in metres. They are as long as a hand.
const SEEN_WITHIN_M: f64 = 45.0;
/// The sand they come to is between so high and so high above the still sea, in
/// metres: where the last of a wave runs out.
const STRAND_M: (f64, f64) = (0.06, 0.42);
/// Ground steeper than this is rock or wall and no beach: metres up for each metre
/// along.
const STEEPEST: f64 = 0.2;
/// The side of the squares the strand is looked at in, in metres.
const CELL_M: f64 = 2.5;
/// The squares of a band of latitude so high, in radians, are as wide as those in
/// its middle.
const BAND_RAD: f64 = 0.005;
/// How many fish there are in such a square at the height of a run.
const PER_CELL: f64 = 16.0;
/// The most drawn at one time.
const MOST: usize = 600;
/// How often they are drawn anew, in seconds, how often the strand is looked over,
/// in seconds, and how far the eye goes before it is again, in metres.
const DRAWN_EVERY_S: f64 = 0.066;
const LOOKED_EVERY_S: f64 = 4.0;
const LOOKED_AFTER_M: f64 = 6.0;
/// How long one stays on the sand, from the wave that brings it to the one that
/// takes it, in seconds, how long either takes, and how far it slides, in metres.
const STAYS_S: f64 = 42.0;
const SLIDES_S: f64 = 2.5;
const SLIDES_M: f64 = 3.0;
/// How long a fish is, in metres, and how deep and how thick its body is as a
/// share of that.
const LENGTH_M: (f32, f32) = (0.13, 0.19);
const DEEP: f32 = 0.17;
const THICK: f32 = 0.10;
/// One in so many stands dug into the sand, tail down, to lay.
const LAYING: u64 = 5;
/// How often a fish on its side beats its tail, in beats per second, and how far
/// its body bends, in radians.
const BEATS_HZ: (f64, f64) = (3.0, 6.5);
const BENDS_RAD: f32 = 0.75;
/// The rings a body is made of: how far along it, and how wide there as a share of
/// its widest.
const RINGS: [(f32, f32); 6] = [
    (0.0, 0.12),
    (0.12, 0.62),
    (0.32, 1.0),
    (0.58, 0.82),
    (0.82, 0.3),
    (0.88, 0.2),
];
/// The corners of a ring.
const CORNERS: usize = 6;
/// The colours of the back, the side and the belly, linear.
const BACK: [f32; 4] = [0.16, 0.30, 0.30, 1.0];
const SIDE: [f32; 4] = [0.86, 0.91, 0.95, 1.0];
const BELLY: [f32; 4] = [0.95, 0.95, 0.95, 1.0];
/// Mixed into a square's number to seed the fish that come to it.
const SALT: u64 = 0x0067_7275_6e69_6f6e;

/// A place on the strand fish come to.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Cell {
    /// The middle of it on the ground, in Earth-centred metres.
    at: DVec3,
    seed: u64,
    /// How the ground rises to the east and to the north.
    rises: (f64, f64),
}

/// How one fish lies.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Lying {
    /// Where the middle of it touches the sand, relative to the middle of the mesh.
    at: Vec3,
    /// The way from tail to nose along the sand.
    along: Vec3,
    up: Vec3,
    length_m: f32,
    /// How far the body bends to one side, in radians.
    bent_rad: f32,
    /// Whether it stands with its tail in the sand.
    lays: bool,
}

/// The fish near the eye.
#[derive(Debug, Default)]
pub(crate) struct GrunionLayer {
    cells: Vec<Cell>,
    looked: Option<(DVec3, f64, f64)>,
    drawn_at: Option<f64>,
    material: Option<MaterialHandle>,
    drawn: Option<(MeshHandle, InstanceHandle)>,
    count: usize,
}

/// A generator for a square and one of the fish that come to it.
fn fish_rng(seed: u64, number: u64) -> SeededRng {
    SeededRng::new(seed ^ number.wrapping_mul(0x9E37_79B9_7F4A_7C15))
}

/// The squares of the strand round `eye` when the sea stands at `level_m`.
fn strand(eye: Geodetic, level_m: f64, ground_m: &dyn Fn(f64, f64) -> Option<f64>) -> Vec<Cell> {
    // The squares are the same ones whoever looks at them.
    let per_rad = ow_geo::MEAN_RADIUS_M;
    let row = (eye.latitude_rad * per_rad / CELL_M).floor();
    let band = (eye.latitude_rad / BAND_RAD).round() * BAND_RAD;
    let narrow = band.cos().max(0.01);
    let reach = (SEEN_WITHIN_M / CELL_M).ceil() as i32;
    let mut cells = Vec::new();
    for rows in -reach..=reach {
        let row = row + f64::from(rows);
        let latitude = (row + 0.5) * CELL_M / per_rad;
        let first = (eye.longitude_rad * per_rad * narrow / CELL_M).floor();
        for columns in -reach..=reach {
            if f64::from(rows).hypot(f64::from(columns)) * CELL_M > SEEN_WITHIN_M {
                continue;
            }
            let column = first + f64::from(columns);
            let longitude = (column + 0.5) * CELL_M / (per_rad * narrow);
            let Some(height) = ground_m(latitude, longitude) else {
                continue;
            };
            if !(STRAND_M.0..STRAND_M.1).contains(&(height - level_m)) {
                continue;
            }
            let step_rad = CELL_M / per_rad;
            let (Some(north), Some(east)) = (
                ground_m(latitude + step_rad, longitude),
                ground_m(latitude, longitude + step_rad / narrow),
            ) else {
                continue;
            };
            let rises = ((east - height) / CELL_M, (north - height) / CELL_M);
            if rises.0.hypot(rises.1) > STEEPEST {
                continue;
            }
            let number = (row as i64 as u64).wrapping_mul(0x0100_0000_01B3) ^ column as i64 as u64;
            cells.push(Cell {
                at: Geodetic::new(latitude, longitude, height).to_ecef(),
                seed: SALT ^ number,
                rises,
            });
        }
    }
    cells
}

/// The fish of a square at a moment, on a map round `middle`.
fn fish_of(cell: &Cell, strength: f64, seconds: f64, middle: &LocalFrame, into: &mut Vec<Lying>) {
    let there = (PER_CELL * strength).ceil() as u64;
    let share = PER_CELL * strength / there.max(1) as f64;
    let (east, north) = (middle.east.as_vec3(), middle.north.as_vec3());
    let up = middle.up.as_vec3();
    let rises = (cell.rises.0 as f32, cell.rises.1 as f32);
    // Up the beach, and the way the sand faces.
    let steep = rises.0.hypot(rises.1).max(1e-4);
    let inland = (east * rises.0 + north * rises.1) * (1.0 / steep) + up * steep;
    let face = (up - east * rises.0 - north * rises.1).normalize_or(up);
    for number in 0..there {
        let mut rng = fish_rng(cell.seed, number);
        let clock = seconds / STAYS_S + rng.next_f64();
        let into_stay_s = clock.rem_euclid(1.0) * STAYS_S;
        // Another one comes with the next wave, to another place.
        let mut rng = fish_rng(cell.seed ^ clock.floor() as i64 as u64, number + 1_000);
        if rng.next_f64() > share {
            continue;
        }
        let aside = rng.range(-0.5, 0.5) * CELL_M;
        let ahead = rng.range(-0.5, 0.5) * CELL_M;
        let out = (1.0 - into_stay_s / SLIDES_S)
            .max(1.0 - (STAYS_S - into_stay_s) / SLIDES_S)
            .max(0.0);
        let turned = rng.range(0.0, TAU) as f32;
        let beats_hz = rng.range(BEATS_HZ.0, BEATS_HZ.1);
        // They flip in fits, with rests between.
        let fit = (into_stay_s * rng.range(0.25, 0.6) + rng.next_f64() * TAU).sin();
        let eager = if out > 0.0 { 1.0 } else { fit.clamp(0.12, 1.0) };
        let beat = (into_stay_s * beats_hz * TAU).sin();
        let lays = rng.next_u64().is_multiple_of(LAYING) && out <= 0.0;
        let jumps_m = (beat.max(0.0) * (eager - 0.6).max(0.0) * 0.05) as f32;
        let place = east * aside as f32
            + north * ahead as f32
            + up * (aside as f32 * rises.0 + ahead as f32 * rises.1)
            - inland * (out * out * SLIDES_M) as f32
            + face * jumps_m;
        let toward = east * turned.sin() + north * turned.cos();
        into.push(Lying {
            at: (cell.at - middle.origin).as_vec3() + place,
            along: (toward - face * toward.dot(face)).normalize_or(east),
            up: face,
            length_m: rng.range(f64::from(LENGTH_M.0), f64::from(LENGTH_M.1)) as f32,
            bent_rad: BENDS_RAD * (beat * eager) as f32,
            lays,
        });
    }
}

/// Adds a fish to `mesh`.
fn push_fish(mesh: &mut MeshData, fish: &Lying) {
    let l = fish.length_m;
    // One that lies is on its flank: its back points along the sand. One that lays
    // stands up with the back third of it in the sand.
    let (along, back, side) = if fish.lays {
        let leans = (fish.up * 0.9 + fish.along * 0.45).normalize_or(fish.up);
        let side = fish.along.cross(fish.up).normalize_or(fish.along);
        (leans, side.cross(leans), side)
    } else {
        (fish.along, fish.up.cross(fish.along), fish.up)
    };
    let foot = if fish.lays {
        fish.at - along * (l * 0.33)
    } else {
        fish.at - along * (l * 0.5) + side * (l * THICK * 0.5)
    };
    // One that lies bends along the sand.
    let bend = if fish.lays { side } else { back };
    let first = mesh.positions.len() as u32;
    let middle_at = |share: f32| {
        // Nose at 0 and tail at 1.
        let from_tail = 1.0 - share;
        let swing = (share - 0.45) * fish.bent_rad;
        foot + along * (l * from_tail) + bend * (l * swing * (share - 0.45).abs() * 1.6)
    };
    for (share, wide) in RINGS {
        let middle = middle_at(share);
        for corner in 0..CORNERS {
            let turn = corner as f32 / CORNERS as f32 * std::f32::consts::TAU;
            let out = back * (turn.cos() * DEEP) + side * (turn.sin() * THICK);
            mesh.positions
                .push((middle + out * (l * wide * 0.5)).to_array());
            mesh.normals.push(
                (back * (turn.cos() * 0.6) + side * turn.sin())
                    .normalize_or(side)
                    .to_array(),
            );
            mesh.colors.push(match corner {
                0 => BACK,
                3 => BELLY,
                _ => SIDE,
            });
        }
    }
    for ring in 0..RINGS.len() as u32 - 1 {
        for corner in 0..CORNERS as u32 {
            let next = (corner + 1) % CORNERS as u32;
            let a = first + ring * CORNERS as u32;
            let b = a + CORNERS as u32;
            mesh.indices.extend([
                a + corner,
                a + next,
                b + corner,
                a + next,
                b + next,
                b + corner,
            ]);
        }
    }
    // The fork of the tail.
    let root = middle_at(0.86);
    let tip = middle_at(1.0);
    let tail = mesh.positions.len() as u32;
    for at in [
        root,
        tip + back * (l * DEEP * 0.55),
        tip - back * (l * DEEP * 0.55),
    ] {
        mesh.positions.push(at.to_array());
        mesh.normals.push(side.to_array());
        mesh.colors.push(SIDE);
    }
    mesh.indices
        .extend([tail, tail + 1, tail + 2, tail, tail + 2, tail + 1]);
}

impl GrunionLayer {
    /// How many are drawn.
    pub(crate) fn count(&self) -> usize {
        self.count
    }

    /// Draws the fish round `eye` as they are at `seconds` of the world's clock in a
    /// run of some strength, with the sea at `level_m`.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        eye: DVec3,
        (strength, level_m): (f64, f64),
        seconds: f64,
        ground_m: &dyn Fn(f64, f64) -> Option<f64>,
    ) {
        let render = ports.render.as_mut();
        if strength <= 0.0 {
            self.clear(render);
            self.looked = None;
            return;
        }
        let place = Geodetic::from_ecef(eye);
        let is_stale = self.looked.is_none_or(|(at, when, level)| {
            at.distance(eye) > LOOKED_AFTER_M
                || !(0.0..LOOKED_EVERY_S).contains(&(seconds - when))
                || (level - level_m).abs() > STRAND_M.0
        });
        if is_stale {
            self.looked = Some((eye, seconds, level_m));
            self.cells = if place.height_m - level_m > SEEN_WITHIN_M {
                Vec::new()
            } else {
                strand(place, level_m, ground_m)
            };
        }
        if self
            .drawn_at
            .is_some_and(|before| (0.0..DRAWN_EVERY_S).contains(&(seconds - before)))
        {
            return;
        }
        self.drawn_at = Some(seconds);
        self.clear(render);
        let Some(first) = self.cells.first() else {
            return;
        };
        let middle = LocalFrame::at(Geodetic::from_ecef(first.at));
        let mut fish = Vec::new();
        // The nearest are the ones that are seen.
        let mut cells: Vec<&Cell> = self.cells.iter().collect();
        cells.sort_by(|a, b| a.at.distance(eye).total_cmp(&b.at.distance(eye)));
        for cell in cells {
            fish_of(cell, strength.min(1.0), seconds, &middle, &mut fish);
            if fish.len() >= MOST {
                break;
            }
        }
        let mut mesh = MeshData::default();
        for one in &fish {
            push_fish(&mut mesh, one);
        }
        if fish.is_empty() {
            return;
        }
        let material = match self.material {
            Some(material) => material,
            None => {
                let made = render.create_material(MaterialDesc {
                    roughness: 0.25,
                    double_sided: true,
                    ..MaterialDesc::default()
                });
                // Fish that cannot be drawn are not worth stopping for.
                let Ok(material) = made else {
                    return;
                };
                self.material = Some(material);
                material
            }
        };
        let Ok(mesh) = render.create_mesh(mesh) else {
            return;
        };
        let mut desc =
            InstanceDesc::new(mesh, material, Transform::from_translation(middle.origin));
        desc.casts_shadows = false;
        match render.spawn_instance(desc) {
            Ok(instance) => {
                self.drawn = Some((mesh, instance));
                self.count = fish.len();
            }
            Err(_) => {
                let _ = render.destroy_mesh(mesh);
            }
        }
    }

    fn clear(&mut self, render: &mut dyn RenderPort) {
        self.count = 0;
        if let Some((mesh, instance)) = self.drawn.take() {
            let _ = render.despawn_instance(instance);
            let _ = render.destroy_mesh(mesh);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A beach that rises 1 m in 20 to the north of a place, where it is at 0.
    fn beach(latitude_rad: f64, _: f64) -> Option<f64> {
        Some((latitude_rad - 34.01_f64.to_radians()) * ow_geo::MEAN_RADIUS_M * 0.05)
    }

    #[test]
    fn they_lie_along_the_edge_of_the_sea_and_go_with_it() {
        let eye = Geodetic::from_degrees(34.01, -118.5, 1.7);
        for level_m in [0.0, 0.8] {
            let cells = strand(eye, level_m, &beach);
            assert!(cells.len() > 80, "{}", cells.len());
            for cell in cells {
                let up_m = Geodetic::from_ecef(cell.at).height_m - level_m;
                assert!((STRAND_M.0 - 1e-3..STRAND_M.1 + 1e-3).contains(&up_m));
            }
        }
        // None come where the shore is a wall.
        let wall = |latitude: f64, longitude: f64| beach(latitude, longitude).map(|m| m * 8.0);
        assert!(strand(eye, 0.0, &wall).is_empty());
    }

    #[test]
    fn a_strong_run_brings_more_and_they_are_the_same_for_everyone() {
        let mut ports = ClientPorts::null();
        let eye = Geodetic::from_degrees(34.0101, -118.5, 1.7).to_ecef();
        let mut count = |strength, seconds| {
            let mut layer = GrunionLayer::default();
            layer.update(&mut ports, eye, (strength, 0.0), seconds, &beach);
            layer.count()
        };
        let (weak, strong) = (count(0.1, 50.0), count(1.0, 50.0));
        assert!(weak > 5 && strong > weak * 2, "{weak} and {strong}");
        assert_eq!(count(1.0, 50.0), strong);
        assert_eq!(count(0.0, 50.0), 0);
    }

    #[test]
    fn a_fish_is_as_long_as_a_hand() {
        let mut mesh = MeshData::default();
        for lays in [false, true] {
            push_fish(
                &mut mesh,
                &Lying {
                    at: Vec3::ZERO,
                    along: Vec3::X,
                    up: Vec3::Y,
                    length_m: 0.16,
                    bent_rad: 0.5,
                    lays,
                },
            );
        }
        assert!(mesh.validate().is_ok());
        assert!(
            mesh.positions
                .iter()
                .all(|at| at.iter().all(|part| part.abs() < 0.17))
        );
    }
}
