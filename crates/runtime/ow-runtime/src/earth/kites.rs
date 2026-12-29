//! Kites that people on the beach fly while there is wind for it.
//!
//! Nothing of them is sent: who flies one follows from the number of a group on the sand, and
//! where it is from the wind and the time, so that players side by side see the same.

use crate::ClientPorts;
use crate::primitives::push_box;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DQuat, DVec3, SeededRng, Transform, Vec3};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderPort,
};
use std::collections::BTreeMap;

/// The wind there has to be for a kite to stay up, in metres per second.
const WIND_FROM_M_S: f64 = 2.0;
/// How long a string is let out, in metres, the least and the most.
const STRING_M: (f64, f64) = (18.0, 34.0);
/// How steeply it goes up in light wind and how much more in a wind of 10 metres per second,
/// in radians.
const RISES_RAD: (f64, f64) = (0.62, 0.3);
/// How far a kite wanders to each side and up and down, in radians, and how fast, in radians
/// per second.
const WANDERS_RAD: (f64, f64) = (0.2, 0.07);
const WANDERS_RAD_S: (f64, f64) = (0.43, 0.71);
/// How thick the string is drawn, in metres.
const STRING_THICK_M: f32 = 0.015;
/// The least it is drawn, in shares of how far off it is: less than a pixel would leave gaps.
const STRING_THIN: f64 = 0.0013;
/// In how many pieces it is drawn, each as thick as it has to be where it is.
const PIECES: usize = 5;
/// Half as wide as a kite is, and how far its top and its foot are from where its spars cross,
/// in metres.
const HALF_WIDE_M: f32 = 0.85;
const TOP_M: f32 = 0.6;
const FOOT_M: f32 = 1.4;
/// The parts of its tail, how long each is and how wide, in metres.
const TAIL_PARTS: usize = 9;
const TAIL_PART_M: f32 = 0.3;
const TAIL_M: f32 = 0.1;
/// The colours of the two halves of a kite, linear.
const COLOURS: [[[f32; 4]; 2]; 4] = [
    [[0.7, 0.04, 0.04, 1.0], [0.8, 0.55, 0.04, 1.0]],
    [[0.03, 0.2, 0.6, 1.0], [0.75, 0.72, 0.65, 1.0]],
    [[0.04, 0.42, 0.16, 1.0], [0.8, 0.6, 0.05, 1.0]],
    [[0.42, 0.05, 0.4, 1.0], [0.05, 0.45, 0.5, 1.0]],
];
const STRING: [f32; 4] = [0.6, 0.6, 0.58, 1.0];
const SALT: u64 = 0x6b69_7465;

/// Somebody who flies a kite: a number of their own and where they hold the string, in
/// Earth-centred metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Flier {
    pub seed: u64,
    pub hand: DVec3,
}

/// Where a kite is `seconds` into the time in a wind that blows towards the east and the north
/// so fast, in metres per second, if there is enough of it.
fn kite_at(flier: &Flier, (east, north): (f64, f64), seconds: f64) -> Option<DVec3> {
    let wind_m_s = east.hypot(north);
    if wind_m_s < WIND_FROM_M_S {
        return None;
    }
    let mut rng = SeededRng::new(flier.seed ^ SALT);
    let long_m = rng.range(STRING_M.0, STRING_M.1);
    let mut wander = |rad: f64, rad_s: f64| {
        let begins = rng.range(0.0, std::f64::consts::TAU);
        let turns = seconds * rad_s + begins;
        rad * (0.75 * turns.sin() + 0.25 * (turns * 2.7).sin())
    };
    let aside = wander(WANDERS_RAD.0, WANDERS_RAD_S.0);
    let more = wander(WANDERS_RAD.1, WANDERS_RAD_S.1);
    let rises = RISES_RAD.0 + RISES_RAD.1 * (wind_m_s / 10.0).min(1.0) + more;
    let (sin, cos) = (east.atan2(north) + aside).sin_cos();
    let level_m = long_m * rises.cos();
    let frame = LocalFrame::at(Geodetic::from_ecef(flier.hand));
    let there = DVec3::new(sin * level_m, long_m * rises.sin(), -cos * level_m);
    Some(frame.to_world(there))
}

/// A kite whose face looks to -Z, with its top up and its tail behind and below it, in metres
/// from where the string is tied.
fn kite_mesh([left, right]: [[f32; 4]; 2]) -> MeshData {
    let mut mesh = MeshData::default();
    let mut sheet = |corners: &[Vec3], color: [f32; 4]| {
        for (order, normal) in [([0_u32, 1, 2, 3], Vec3::Z * -1.0), ([0, 3, 2, 1], Vec3::Z)] {
            let first = mesh.positions.len() as u32;
            for corner in corners {
                mesh.positions.push(corner.to_array());
                mesh.normals.push(normal.to_array());
                mesh.colors.push(color);
            }
            let [a, b, c, d] = order.map(|corner| first + corner);
            mesh.indices.extend([a, b, c, a, c, d]);
        }
    };
    let (top, foot) = (Vec3::Y * TOP_M, Vec3::Y * -FOOT_M);
    // It bends back to its sides.
    let side = |way: f32| Vec3::new(HALF_WIDE_M * way, 0.0, 0.16);
    let middle = |up: Vec3| up * 0.5;
    for (way, colors) in [(-1.0, [left, right]), (1.0, [right, left])] {
        let around = |ends: Vec3| [Vec3::ZERO, middle(ends), ends, side(way)];
        for (ends, color) in [top, foot].into_iter().zip(colors) {
            sheet(&around(ends), color);
        }
    }
    for part in 0..TAIL_PARTS {
        let at = |part: usize| {
            let far = part as f32 * TAIL_PART_M;
            let wave = (part as f32 * 0.95).sin() * 0.14;
            foot + Vec3::new(wave, -far * 0.75, far * 0.65)
        };
        let (from, to) = (at(part), at(part + 1));
        let out = Vec3::X * (TAIL_M * 0.5);
        let color = if part % 2 == 0 { right } else { left };
        sheet(&[from - out, from + out, to + out, to - out], color);
    }
    mesh
}

/// A string from where it is held towards -Z, a metre long.
fn string_mesh() -> MeshData {
    let mut mesh = MeshData::default();
    let size = Vec3::new(STRING_THICK_M, STRING_THICK_M, 1.0);
    push_box(&mut mesh, Vec3::Z * -0.5, size, STRING);
    mesh.uvs.clear();
    mesh
}

/// What kites are drawn with.
#[derive(Debug, Clone, Copy)]
struct Made {
    kites: [MeshHandle; COLOURS.len()],
    string: MeshHandle,
    cloth: MaterialHandle,
}

/// The kites round the eye.
#[derive(Debug, Default)]
pub(crate) struct KiteLayer {
    /// The kite and the pieces of the string of each flier, by their numbers.
    flown: BTreeMap<u64, [InstanceHandle; 1 + PIECES]>,
    made: Option<Made>,
}

impl KiteLayer {
    /// How many are in the air.
    pub(crate) fn count(&self) -> usize {
        self.flown.len()
    }

    /// Shows the kites of `fliers` to an `eye`, in Earth-centred metres, as they are `seconds`
    /// into the time, in a wind towards the east and the north, in metres per second.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        eye: DVec3,
        fliers: &[Flier],
        wind_m_s: (f64, f64),
        seconds: f64,
    ) {
        let render = ports.render.as_mut();
        let up_now: BTreeMap<u64, (DVec3, DVec3)> = fliers
            .iter()
            .filter_map(|flier| {
                let kite = kite_at(flier, wind_m_s, seconds)?;
                Some((flier.seed, (flier.hand, kite)))
            })
            .collect();
        self.flown.retain(|seed, instances| {
            let stays = up_now.contains_key(seed);
            if !stays {
                for instance in instances {
                    let _ = render.despawn_instance(*instance);
                }
            }
            stays
        });
        if up_now.is_empty() {
            return;
        }
        let Some(made) = self.made(render) else {
            return;
        };
        for (seed, (hand, kite)) in up_now {
            let up = hand.normalize_or(DVec3::Y);
            let along = kite - hand;
            let toward = along.normalize_or(up);
            let faces = DQuat::look_to(toward * -1.0, up).as_quat();
            let at_kite = Transform::from_translation(kite).with_rotation(faces);
            let lies = DQuat::look_to(toward, up).as_quat();
            let step = along / PIECES as f64;
            let at_piece = |piece: usize| {
                let from = hand + step * piece as f64;
                let away_m = eye.distance(from).max(eye.distance(from + step));
                let thick = (away_m * STRING_THIN / f64::from(STRING_THICK_M)).max(1.0) as f32;
                Transform {
                    scale: Vec3::new(thick, thick, step.length() as f32),
                    ..Transform::from_translation(from).with_rotation(lies)
                }
            };
            if let Some([kite, string @ ..]) = self.flown.get(&seed) {
                let _ = render.set_instance_transform(*kite, at_kite);
                for (piece, instance) in string.iter().enumerate() {
                    let _ = render.set_instance_transform(*instance, at_piece(piece));
                }
                continue;
            }
            let mesh = made.kites[(seed >> 16) as usize % COLOURS.len()];
            let mut sail = InstanceDesc::new(mesh, made.cloth, at_kite);
            // Its two sides would lie in each other's shade.
            sail.casts_shadows = false;
            let mut parts = vec![sail];
            for piece in 0..PIECES {
                let mut thin = InstanceDesc::new(made.string, made.cloth, at_piece(piece));
                thin.casts_shadows = false;
                parts.push(thin);
            }
            let shown: Vec<InstanceHandle> = parts
                .into_iter()
                .filter_map(|part| render.spawn_instance(part).ok())
                .collect();
            match <[InstanceHandle; 1 + PIECES]>::try_from(shown) {
                Ok(flown) => {
                    self.flown.insert(seed, flown);
                }
                // One that cannot be drawn whole is left out.
                Err(shown) => {
                    for instance in shown {
                        let _ = render.despawn_instance(instance);
                    }
                }
            }
        }
    }

    /// What they are drawn with, made when first needed.
    fn made(&mut self, render: &mut dyn RenderPort) -> Option<Made> {
        if self.made.is_none() {
            let mut kites = [MeshHandle(0); COLOURS.len()];
            for (mesh, colours) in kites.iter_mut().zip(COLOURS) {
                *mesh = render.create_mesh(kite_mesh(colours)).ok()?;
            }
            let string = render.create_mesh(string_mesh()).ok()?;
            let cloth = render
                .create_material(MaterialDesc {
                    roughness: 0.8,
                    ..MaterialDesc::default()
                })
                .ok()?;
            self.made = Some(Made {
                kites,
                string,
                cloth,
            });
        }
        self.made
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flier() -> Flier {
        Flier {
            seed: 77,
            hand: Geodetic::from_degrees(34.01, -118.5, 5.0).to_ecef(),
        }
    }

    #[test]
    fn a_kite_stands_downwind_over_its_flier_and_goes_smoothly() {
        let flier = flier();
        let frame = LocalFrame::at(Geodetic::from_ecef(flier.hand));
        let mut last: Option<DVec3> = None;
        for step in 0..600 {
            let now = kite_at(&flier, (5.0, 0.0), f64::from(step) / 30.0).unwrap();
            let at = frame.to_local(now);
            assert!(at.x > 8.0 && at.z.abs() < at.x * 0.4, "{at:?} is not east");
            assert!((8.0..STRING_M.1).contains(&at.y), "{at:?}");
            if let Some(last) = last {
                assert!(last.distance(now) < 0.4, "it jumps");
            }
            last = Some(now);
        }
        assert_eq!(kite_at(&flier, (0.5, 0.5), 3.0), None);
    }

    #[test]
    fn kites_go_up_with_the_wind_and_come_down_without() {
        let mut ports = ClientPorts::null();
        let mut layer = KiteLayer::default();
        layer.update(&mut ports, flier().hand, &[flier()], (4.0, 2.0), 1.0);
        layer.update(&mut ports, flier().hand, &[flier()], (4.0, 2.0), 1.1);
        assert_eq!(layer.count(), 1);
        assert_eq!(ports.render.stats().instances, 1 + PIECES);
        layer.update(&mut ports, flier().hand, &[flier()], (0.0, 0.0), 1.2);
        assert_eq!(layer.count(), 0);
        assert_eq!(ports.render.stats().instances, 0);
        for colours in COLOURS {
            assert_eq!(kite_mesh(colours).validate(), Ok(()));
        }
    }
}
