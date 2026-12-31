//! What trees let fall: petals under a jacaranda in June, leaves under a sweetgum in December.
//!
//! Nothing of it is sent. What lies under a tree follows from its species, its place and the day
//! of the year, so players side by side see the same. Each tree near the camera has a mesh of its
//! own, and one is made in a frame.

use crate::earth::built::BuiltLayer;
use crate::earth::terrain::TerrainLayer;
use ow_built::{GeoPoint, Tree, linear_color};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::{DVec3, SeededRng, Transform, Vec3};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderPort,
};
use std::collections::BTreeMap;
use std::f64::consts::TAU;

/// How far from the camera it is drawn, in metres, and how many times farther it is kept.
const REACH_M: f64 = 42.0;
const KEEPS: f64 = 1.3;
/// It is looked again which trees are near once the eye has gone this far, in metres, or after
/// so many turns, which come every few frames.
const LOOKED_AFTER_M: f64 = 4.0;
const LOOKED_EVERY: u32 = 15;
/// Below which share of all that ever lies there nothing is drawn.
const LEAST: f64 = 0.04;
/// How many petals lie on a square metre at the most, and under one tree.
const PER_M2: f64 = 16.0;
const MOST: f64 = 900.0;
/// How far they lie from the trunk, as a share of the radius of the crown.
const SPREAD: f64 = 1.25;
/// How long one is, or a few that lie together, from and to, in metres, how wide, as a share of
/// that, and how far its ends stand up, as another, so that it is seen from the side.
const LONG_M: (f64, f64) = (0.07, 0.17);
const CURLED: f64 = 0.3;
const WIDE: f64 = 0.62;
/// How far over the ground they lie, in metres, more than a street with its pavement, and how
/// much nearer the eye they are taken to be than they are.
const OVER_M: f64 = 0.14;
const DEPTH_BIAS_FRACTION: f32 = 0.01;
/// The coarsest ground they are laid on, as a level of the terrain.
const GROUND_FROM: u8 = 15;
/// The least and the most of the full colour that one has.
const SHADES: (f64, f64) = (0.65, 1.1);
const ROUGHNESS: f32 = 0.9;

/// A tree by its tile and its place in the tile's list.
type Key = (TileId, u32);

struct Lying {
    /// The day it was made for, how fine the ground was, and where the tree stood.
    made_for: (f64, u8, GeoPoint),
    held: Option<(MeshHandle, InstanceHandle)>,
}

/// The petals and leaves on the ground round the camera.
#[derive(Default)]
pub(crate) struct LitterLayer {
    /// Where the eye was when it was last looked, on which day, and how many turns ago.
    looked: Option<(DVec3, f64, u32)>,
    trees: Vec<(Key, Tree)>,
    lying: BTreeMap<Key, Lying>,
    material: Option<MaterialHandle>,
    waiting: usize,
}

impl LitterLayer {
    /// Whether all there is lies where it should.
    pub(crate) fn is_settled(&self) -> bool {
        self.waiting == 0
    }

    /// Under how many trees something lies.
    pub(crate) fn count(&self) -> usize {
        self.lying.values().filter(|one| one.held.is_some()).count()
    }

    /// Runs one frame for an eye at `eye`, in Earth-centred metres, on a day of the year.
    pub(crate) fn update(
        &mut self,
        render: &mut dyn RenderPort,
        (eye, day): (DVec3, f64),
        terrain: &TerrainLayer,
        built: &BuiltLayer,
    ) {
        let looks = self.looked.is_none_or(|(from, on, ago)| {
            from.distance(eye) > LOOKED_AFTER_M || on != day || ago >= LOOKED_EVERY
        });
        if looks {
            self.looked = Some((eye, day, 0));
            self.trees = built.standing_trees_near(eye, REACH_M * KEEPS);
            self.trees
                .retain(|(_, tree)| tree.species.dress(day).litter.0 > LEAST);
            let trees = &self.trees;
            self.lying.retain(|key, lying| {
                let stays = trees.iter().any(|(near, _)| near == key);
                if !stays {
                    release(render, lying);
                }
                stays
            });
        } else if let Some((_, _, ago)) = &mut self.looked {
            *ago += 1;
        }
        let mut wrong: Vec<(f64, u8, Key, Tree)> = Vec::new();
        for (key, tree) in &self.trees {
            let foot = foot_of(tree);
            let level = terrain.level_at(foot.latitude_rad, foot.longitude_rad);
            let level = level.unwrap_or(0);
            let lying = self.lying.get(key);
            if level < GROUND_FROM
                || lying.is_some_and(|lying| lying.made_for == (day, level, tree.point))
            {
                continue;
            }
            let away_m = foot.to_ecef().distance(eye);
            if away_m < REACH_M || lying.is_some() {
                wrong.push((away_m, level, *key, *tree));
            }
        }
        self.waiting = wrong.len();
        let nearest = wrong.into_iter().min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, level, key, tree)) = nearest {
            self.waiting -= 1;
            let held = self.make(render, &tree, day, &terrain.drawn_height_m());
            if let Some(old) = self.lying.insert(
                key,
                Lying {
                    made_for: (day, level, tree.point),
                    held,
                },
            ) {
                release(render, &old);
            }
        }
    }

    fn make(
        &mut self,
        render: &mut dyn RenderPort,
        tree: &Tree,
        day: f64,
        ground_m: &dyn Fn(f64, f64) -> Option<f64>,
    ) -> Option<(MeshHandle, InstanceHandle)> {
        let mesh = lies_under(tree, day, ground_m);
        if mesh.indices.is_empty() {
            return None;
        }
        if self.material.is_none() {
            let desc = MaterialDesc {
                roughness: ROUGHNESS,
                double_sided: true,
                depth_bias_fraction: DEPTH_BIAS_FRACTION,
                ..MaterialDesc::default()
            };
            self.material = render.create_material(desc).ok();
        }
        let material = self.material?;
        let frame = LocalFrame::at(foot_of(tree));
        let mesh = render.create_mesh(mesh).ok()?;
        let place =
            Transform::from_translation(frame.origin).with_rotation(frame.orientation().as_quat());
        let instance = render.spawn_instance(InstanceDesc {
            casts_shadows: false,
            ..InstanceDesc::new(mesh, material, place)
        });
        if instance.is_err() {
            let _ = render.destroy_mesh(mesh);
        }
        Some((mesh, instance.ok()?))
    }
}

fn foot_of(tree: &Tree) -> Geodetic {
    Geodetic::from_degrees(
        tree.point.latitude_deg,
        tree.point.longitude_deg,
        f64::from(tree.base_m),
    )
}

/// What lies under a tree on a day, in its local frame: east, up and south of its foot, in
/// metres.
fn lies_under(tree: &Tree, day: f64, ground_m: &dyn Fn(f64, f64) -> Option<f64>) -> MeshData {
    let mut mesh = MeshData::default();
    let (share, color) = tree.species.dress(day).litter;
    let reach_m = f64::from(tree.crown_radius_m) * SPREAD;
    let count = (share * PER_M2 * reach_m * reach_m * TAU * 0.5).min(MOST * share);
    let foot = foot_of(tree);
    let frame = LocalFrame::at(foot);
    let seed =
        tree.point.longitude_deg.to_bits() ^ tree.point.latitude_deg.to_bits().rotate_left(9);
    let mut rng = SeededRng::new(seed);
    for _ in 0..count as usize {
        // Thicker toward the trunk than an even spread would be.
        let (sin, cos) = rng.range(0.0, TAU).sin_cos();
        let out_m = reach_m * rng.next_f64().powf(0.62);
        let turn = rng.range(0.0, TAU);
        let long_m = rng.range(LONG_M.0, LONG_M.1);
        let shade = rng.range(SHADES.0, SHADES.1) as f32;
        let (east, south) = (cos * out_m, sin * out_m);
        let at = Geodetic::from_ecef(frame.to_world(DVec3::new(east, 0.0, south)));
        let Some(ground) = ground_m(at.latitude_rad, at.longitude_rad) else {
            continue;
        };
        let up = ground + OVER_M - foot.height_m;
        let Ok(first) = u32::try_from(mesh.positions.len()) else {
            break;
        };
        let [r, g, b, _] = linear_color(color, shade);
        let (sin, cos) = turn.sin_cos();
        let (along, aside) = ((cos * long_m, sin * long_m), (-sin * long_m, cos * long_m));
        let curl_m = long_m * CURLED;
        for (a, s, curled_m) in [
            (0.5, 0.0, curl_m),
            (0.0, 0.5 * WIDE, 0.0),
            (-0.5, 0.0, curl_m),
            (0.0, -0.5 * WIDE, 0.0),
        ] {
            let corner = DVec3::new(
                east + along.0 * a + aside.0 * s,
                up + curled_m,
                south + along.1 * a + aside.1 * s,
            );
            mesh.positions.push(corner.as_vec3().to_array());
            mesh.normals.push(Vec3::Y.to_array());
            mesh.colors.push([r, g, b, 1.0]);
        }
        let corners = [0, 2, 1, 0, 3, 2];
        mesh.indices.extend(corners.map(|corner| first + corner));
    }
    mesh
}

fn release(render: &mut dyn RenderPort, lying: &Lying) {
    if let Some((mesh, instance)) = lying.held {
        let _ = render.despawn_instance(instance);
        let _ = render.destroy_mesh(mesh);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_built::TreeSpecies;

    fn tree(species: TreeSpecies) -> Tree {
        Tree {
            point: GeoPoint::new(-118.5, 34.03),
            base_m: 39.8,
            height_m: 9.0,
            crown_radius_m: 3.5,
            species,
        }
    }

    #[test]
    fn petals_lie_on_the_ground_under_a_jacaranda_in_june_and_not_in_autumn() {
        let ground = |_: f64, _: f64| Some(40.0);
        let june = lies_under(&tree(TreeSpecies::Jacaranda), 157.0, &ground);
        assert!(june.positions.len() > 800, "{}", june.positions.len());
        assert_eq!(
            june,
            lies_under(&tree(TreeSpecies::Jacaranda), 157.0, &ground)
        );
        for [east, up, south] in &june.positions {
            assert!((0.33..0.40).contains(up), "{up}");
            assert!(east.hypot(*south) < 3.5 * 1.25 + 0.1);
        }
        for face in june.indices.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|i| Vec3::from_array(june.positions[face[i] as usize]));
            assert!((b - a).cross(c - a).y > 0.0);
        }
        let autumn = lies_under(&tree(TreeSpecies::Jacaranda), 270.0, &ground);
        assert!(autumn.indices.is_empty());
        let nowhere = lies_under(&tree(TreeSpecies::Jacaranda), 157.0, &|_, _| None);
        assert!(nowhere.indices.is_empty());
    }
}
