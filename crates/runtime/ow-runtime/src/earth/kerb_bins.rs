//! The wheeled bins that stand at the kerb on the morning a neighbourhood has them emptied.
//!
//! Which neighbourhoods those are comes from the server, and where the bins stand from the
//! map. Whoever comes against one knocks it over, and each player sees only the ones that
//! fell while they were near.

use crate::ClientPorts;
use crate::bin_mesh::{REST, SORTED, push_wheeled_bin};
use ow_built::{BINS_APART_M, KerbBins};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Quat, SeededRng, Transform, Vec3};
use ow_port_render::{InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshHandle};
use ow_port_render::{MeshData, RenderPort};
use std::collections::{BTreeMap, BTreeSet};
use std::f32::consts::FRAC_PI_2;

/// How far from the eye they are drawn, in metres.
pub(crate) const SEEN_WITHIN_M: f64 = 160.0;
/// How far the eye goes before it is looked again which are near, in metres.
const LOOKED_AFTER_M: f64 = 15.0;
/// How near the middle of a bin whoever comes knocks it over, past half their own width, in
/// metres, and how far above or below it they may be.
const KNOCKS_WITHIN_M: f32 = 0.24;
const LEVEL_WITHIN_M: f32 = 1.6;
/// How near the place a truck reaches for a bin must be for the truck to have it, in metres.
const TAKEN_WITHIN_M: f64 = 1.2;
/// The share of the houses that forget to put theirs out.
const FORGET: f64 = 0.12;
/// How far a bin is turned at most from facing straight over the street, in radians, and
/// how far off its place it stands, in metres.
const TURNED_RAD: f64 = 0.16;
const OFF_M: f64 = 0.05;
/// How far off the ground the middle of one that lies there is, in metres.
const LIES_M: f32 = 0.33;

/// Something that may knock one over: where its middle is, in Earth-centred metres, the way
/// it faces, and half its width and length, in metres.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Comer {
    pub(crate) at: Transform,
    pub(crate) half_m: (f32, f32),
}

/// One bin.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Bin {
    /// Its house's number and which of its two it is.
    id: (u64, u8),
    /// Where its foot is, in Earth-centred metres.
    at: DVec3,
    /// The compass direction its front looks, in radians.
    faces_rad: f64,
    color: [f32; 4],
}

/// The two bins of a house, unless they were forgotten.
fn of_house(bins: &KerbBins) -> Option<[Bin; 2]> {
    let mut rng = SeededRng::new(bins.seed);
    if rng.chance(FORGET) {
        return None;
    }
    let sorted = SORTED.get(rng.index(SORTED.len())).copied()?;
    let middle = LocalFrame::at(Geodetic::from_degrees(
        bins.point.latitude_deg,
        bins.point.longitude_deg,
        f64::from(bins.base_m),
    ));
    // The one the arm takes is to the right of whoever looks the way they face.
    let right = (bins.faces_rad.cos(), -bins.faces_rad.sin());
    let mut bin = |number: u8, side: f64, color: [f32; 4]| {
        let along_m = side * BINS_APART_M * 0.5 + rng.range(-OFF_M, OFF_M);
        Bin {
            id: (bins.seed, number),
            at: middle.to_world(DVec3::new(right.0 * along_m, 0.0, -right.1 * along_m)),
            faces_rad: bins.faces_rad + rng.range(-TURNED_RAD, TURNED_RAD),
            color,
        }
    };
    Some([bin(0, 1.0, REST), bin(1, -1.0, sorted)])
}

/// The bins round the eye.
#[derive(Debug, Default)]
pub(crate) struct BinLayer {
    bins: Vec<Bin>,
    looked: Option<(DVec3, u8, usize)>,
    /// The way each that has been knocked over fell, as a compass direction in radians.
    fallen: BTreeMap<(u64, u8), f64>,
    /// Those in the grip of a truck.
    taken: BTreeSet<(u64, u8)>,
    /// What was drawn last, by the number of the look and of the falls, with what was taken.
    drawn: Option<(MeshHandle, InstanceHandle)>,
    is_stale: bool,
    material: Option<MaterialHandle>,
}

impl BinLayer {
    /// How many stand or lie there.
    pub(crate) fn count(&self) -> usize {
        self.bins.len()
    }

    /// How many lie there.
    pub(crate) fn fallen(&self) -> usize {
        let lies = |bin: &&Bin| self.fallen.contains_key(&bin.id);
        self.bins.iter().filter(lies).count()
    }

    /// Whether it is time to look which are near `eye`, when those of the `rounds` are out
    /// and so many `tiles` of the map are there.
    pub(crate) fn wants_a_look(&self, eye: DVec3, rounds: u8, tiles: usize) -> bool {
        self.looked.is_none_or(|(at, were_out, had)| {
            at.distance(eye) > LOOKED_AFTER_M || were_out != rounds || had != tiles
        })
    }

    /// Takes in the bins that are out near `eye`.
    pub(crate) fn look(&mut self, eye: DVec3, rounds: u8, tiles: usize, out: Vec<KerbBins>) {
        self.looked = Some((eye, rounds, tiles));
        let mut bins: Vec<Bin> = out.iter().filter_map(of_house).flatten().collect();
        bins.sort_by_key(|bin| bin.id);
        if rounds == 0 {
            // They are stood up again when they are taken in.
            self.fallen.clear();
        }
        if bins != self.bins {
            self.bins = bins;
            self.is_stale = true;
        }
    }

    /// Has those fall that somebody comes against, and lets the trucks have those they reach
    /// for at the `gripped` places, in Earth-centred metres.
    fn disturb(&mut self, comers: &[Comer], gripped: &[DVec3]) {
        for comer in comers {
            let turn = comer.at.rotation.inverse();
            for bin in &self.bins {
                if self.fallen.contains_key(&bin.id) {
                    continue;
                }
                let apart = (bin.at - comer.at.translation).as_vec3();
                if apart.length_squared() > 100.0 {
                    continue;
                }
                let from = turn * apart;
                let touches = from.x.abs() < comer.half_m.0 + KNOCKS_WITHIN_M
                    && from.z.abs() < comer.half_m.1 + KNOCKS_WITHIN_M
                    && from.y.abs() < LEVEL_WITHIN_M;
                if touches {
                    let local =
                        LocalFrame::at(Geodetic::from_ecef(bin.at)).to_local(comer.at.translation);
                    self.fallen.insert(bin.id, (-local.x).atan2(local.z));
                    self.is_stale = true;
                }
            }
        }
        let mut taken = BTreeSet::new();
        for at in gripped {
            let nearest = self
                .bins
                .iter()
                .filter(|bin| !self.fallen.contains_key(&bin.id))
                .map(|bin| (bin.at.distance(*at), bin.id))
                .min_by(|a, b| a.0.total_cmp(&b.0));
            taken.extend(
                nearest
                    .filter(|(m, _)| *m < TAKEN_WITHIN_M)
                    .map(|(_, id)| id),
            );
        }
        if taken != self.taken {
            self.taken = taken;
            self.is_stale = true;
        }
    }

    /// Draws them as they are now.
    pub(crate) fn update(&mut self, ports: &mut ClientPorts, comers: &[Comer], gripped: &[DVec3]) {
        self.disturb(comers, gripped);
        if !std::mem::take(&mut self.is_stale) {
            return;
        }
        let render = ports.render.as_mut();
        self.clear(render);
        let Some(first) = self.bins.first() else {
            return;
        };
        let middle = LocalFrame::at(Geodetic::from_ecef(first.at));
        let mut mesh = MeshData::default();
        for bin in self.bins.iter().filter(|bin| !self.taken.contains(&bin.id)) {
            let at = middle.to_local(bin.at).as_vec3();
            let upright = Quat::from_rotation_y(-bin.faces_rad as f32);
            match self.fallen.get(&bin.id) {
                None => push_wheeled_bin(&mut mesh, at, upright, bin.color),
                Some(way_rad) => {
                    // On its side, its foot where it stood.
                    let way = Quat::from_rotation_y(-*way_rad as f32);
                    let over = way * Quat::from_rotation_x(-FRAC_PI_2) * way.inverse();
                    let lifted = at + Vec3::Y * LIES_M;
                    push_wheeled_bin(&mut mesh, lifted, over * upright, bin.color);
                }
            }
        }
        if mesh.positions.is_empty() {
            return;
        }
        let Some(material) = self.material(render) else {
            return;
        };
        let Ok(mesh) = render.create_mesh(mesh) else {
            return;
        };
        let at = Transform::from_translation(middle.origin)
            .with_rotation(middle.orientation().as_quat());
        match render.spawn_instance(InstanceDesc::new(mesh, material, at)) {
            Ok(instance) => self.drawn = Some((mesh, instance)),
            Err(_) => {
                let _ = render.destroy_mesh(mesh);
            }
        }
    }

    fn material(&mut self, render: &mut dyn RenderPort) -> Option<MaterialHandle> {
        if self.material.is_none() {
            self.material = render
                .create_material(MaterialDesc {
                    roughness: 0.55,
                    ..MaterialDesc::default()
                })
                .ok();
        }
        self.material
    }

    fn clear(&mut self, render: &mut dyn RenderPort) {
        if let Some((mesh, instance)) = self.drawn.take() {
            let _ = render.despawn_instance(instance);
            let _ = render.destroy_mesh(mesh);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_built::GeoPoint;

    fn houses() -> Vec<KerbBins> {
        (0..40_u32)
            .map(|number| KerbBins {
                building: number,
                seed: u64::from(number) * 7919,
                point: GeoPoint::new(-118.49 + f64::from(number) * 1e-4, 34.02),
                base_m: 20.0,
                faces_rad: 0.0,
            })
            .collect()
    }

    #[test]
    fn bins_stand_until_someone_comes_against_one_or_a_truck_takes_it() {
        let mut ports = ClientPorts::null();
        let mut layer = BinLayer::default();
        let eye = Geodetic::from_degrees(34.02, -118.49, 20.0).to_ecef();
        assert!(layer.wants_a_look(eye, 1, 4));
        layer.look(eye, 1, 4, houses());
        assert!(!layer.wants_a_look(eye, 1, 4));
        assert!(layer.wants_a_look(eye, 2, 4) && layer.wants_a_look(eye, 1, 5));
        // Most houses have thought of it, and put out two.
        assert!((56..80).contains(&layer.count()) && layer.count().is_multiple_of(2));
        layer.update(&mut ports, &[], &[]);
        assert!(layer.drawn.is_some() && layer.fallen() == 0);

        let bin = layer.bins[0];
        let near = |east_m: f64| {
            let frame = LocalFrame::at(Geodetic::from_ecef(bin.at));
            Comer {
                at: Transform::from_translation(frame.to_world(DVec3::new(0.0, 0.0, east_m)))
                    .with_rotation(frame.orientation().as_quat()),
                half_m: (0.25, 0.15),
            }
        };
        layer.update(&mut ports, &[near(1.0)], &[]);
        assert_eq!(layer.fallen(), 0);
        layer.update(&mut ports, &[near(0.3)], &[]);
        assert_eq!(layer.fallen(), 1);

        let other = layer.bins[1];
        layer.update(&mut ports, &[], &[other.at]);
        assert!(layer.taken.contains(&other.id));
        layer.update(&mut ports, &[], &[]);
        assert!(layer.taken.is_empty());
        layer.look(eye, 0, 4, Vec::new());
        layer.update(&mut ports, &[], &[]);
        assert!(layer.drawn.is_none() && layer.count() == 0 && layer.fallen.is_empty());
    }
}
