//! The headstones of cemeteries round the camera, a square of graves at a time: whole ones near
//! by, and only their fronts farther off.

use crate::earth::built::BuiltLayer;
use crate::earth::terrain::TerrainLayer;
use ow_built::{BURIAL_SQUARE_M, BuiltMesh, BurialSquare, Burials};
use ow_geo::{GeoRect, Geodetic, MEAN_RADIUS_M, TileId};
use ow_math::{DVec3, Transform};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderPort,
};
use std::collections::{BTreeMap, BTreeSet};

/// How far from the camera stones are drawn whole, and at all, in metres.
const WHOLE_WITHIN_M: f64 = 110.0;
const REACH_M: f64 = 480.0;
/// How many times farther than it is made one is kept.
const KEEPS: f64 = 1.12;
/// How far the ground may move under stones that stand, in metres: it does while finer tiles of
/// it come. One square in so many is looked at in a frame.
const GROUND_SLACK_M: f64 = 0.05;
const LOOKS_EVERY: usize = 8;

/// A place in radians north and east, and the height the ground had there, in metres.
type Ground = (f64, f64, f64);

struct Drawn {
    is_far: bool,
    /// The ground under the first and the last of its stones when they were put up.
    ground: Vec<Ground>,
    held: Option<(MeshHandle, InstanceHandle)>,
}

/// The headstones round the camera.
#[derive(Default)]
pub(crate) struct BurialLayer {
    /// The cemeteries of each tile in reach, where it has any.
    tiles: BTreeMap<TileId, Option<Burials>>,
    drawn: BTreeMap<(TileId, BurialSquare), Drawn>,
    material: Option<MaterialHandle>,
    waiting: usize,
    frame: usize,
}

impl BurialLayer {
    /// Whether all in reach are drawn.
    pub(crate) fn is_settled(&self) -> bool {
        self.waiting == 0
    }

    /// Runs one frame for an eye at `eye`, in Earth-centred metres.
    pub(crate) fn update(
        &mut self,
        render: &mut dyn RenderPort,
        eye: DVec3,
        terrain: &TerrainLayer,
        built: &BuiltLayer,
    ) {
        let eye = Geodetic::from_ecef(eye);
        let area = GeoRect {
            west_rad: eye.longitude_rad,
            south_rad: eye.latitude_rad,
            east_rad: eye.longitude_rad,
            north_rad: eye.latitude_rad,
        }
        .expanded(REACH_M / MEAN_RADIUS_M / eye.latitude_rad.cos().max(0.1));
        let near: BTreeSet<TileId> = built.shown_in(&area).into_iter().collect();
        self.tiles.retain(|id, _| near.contains(id));
        self.waiting = 0;
        // One tile a frame, or one square.
        let mut is_busy = false;
        for id in near {
            if self.tiles.contains_key(&id) {
                continue;
            }
            if is_busy {
                self.waiting += 1;
                continue;
            }
            let burials = built.burials_of(id);
            is_busy = burials.is_some();
            self.tiles.insert(id, burials);
        }
        // How high the eye is counts as well.
        let ground_m = terrain.ground_height_m(eye.latitude_rad, eye.longitude_rad);
        let up_m = (eye.height_m - ground_m.unwrap_or(0.0)).max(0.0);
        let mut wanted: BTreeMap<(TileId, BurialSquare), f64> = BTreeMap::new();
        for (id, burials) in &self.tiles {
            let Some(burials) = burials else { continue };
            for (square, away_m) in burials.squares_near(eye, REACH_M * KEEPS) {
                wanted.insert((*id, square), away_m.hypot(up_m));
            }
        }
        self.frame = (self.frame + 1) % LOOKS_EVERY;
        let mut number = self.frame;
        self.drawn.retain(|at, drawn| {
            number += 1;
            let has_moved = |(north, east, was_m): &Ground| {
                let now_m = terrain.ground_height_m(*north, *east);
                now_m.is_none_or(|now_m| (now_m - was_m).abs() > GROUND_SLACK_M)
            };
            let has_moved =
                number.is_multiple_of(LOOKS_EVERY) && drawn.ground.iter().any(has_moved);
            let stays = wanted
                .get(at)
                .is_some_and(|away_m| *away_m < REACH_M * KEEPS && !has_moved);
            if !stays {
                release(render, drawn);
            }
            stays
        });
        let mut next: Option<(f64, (TileId, BurialSquare), bool)> = None;
        for (at, away_m) in &wanted {
            let is_far = match self.drawn.get(at) {
                Some(drawn) if drawn.is_far => {
                    if *away_m > WHOLE_WITHIN_M {
                        continue;
                    }
                    false
                }
                Some(_) => {
                    if *away_m < WHOLE_WITHIN_M * KEEPS + BURIAL_SQUARE_M {
                        continue;
                    }
                    true
                }
                None if *away_m > REACH_M => continue,
                None => *away_m > WHOLE_WITHIN_M,
            };
            self.waiting += 1;
            if next.is_none_or(|(nearest_m, ..)| *away_m < nearest_m) {
                next = Some((*away_m, *at, is_far));
            }
        }
        let Some((_, at, is_far)) = next.filter(|_| !is_busy) else {
            return;
        };
        self.waiting -= 1;
        let (ground, held) = self.make(render, at, is_far, terrain);
        let drawn = Drawn {
            is_far,
            ground,
            held,
        };
        if let Some(old) = self.drawn.insert(at, drawn) {
            release(render, &old);
        }
    }

    fn make(
        &mut self,
        render: &mut dyn RenderPort,
        (id, square): (TileId, BurialSquare),
        is_far: bool,
        terrain: &TerrainLayer,
    ) -> (Vec<Ground>, Option<(MeshHandle, InstanceHandle)>) {
        let Some(Some(burials)) = self.tiles.get(&id) else {
            return (Vec::new(), None);
        };
        let mut ground: Vec<Ground> = Vec::new();
        let mut stones = Vec::new();
        for stone in burials.stones(square) {
            let (north, east) = (stone.point.latitude_deg, stone.point.longitude_deg);
            let (north, east) = (north.to_radians(), east.to_radians());
            match terrain.ground_height_m(north, east) {
                Some(ground_m) => stones.push((stone, ground_m)),
                // It is put up once there is ground for it.
                None => ground = vec![(north, east, f64::INFINITY)],
            }
        }
        let ends = [stones.first(), stones.last()].into_iter().flatten();
        ground.extend(ends.map(|(stone, ground_m)| {
            let (north, east) = (stone.point.latitude_deg, stone.point.longitude_deg);
            (north.to_radians(), east.to_radians(), *ground_m)
        }));
        let mesh = burials.mesh(&stones, is_far);
        if mesh.is_empty() {
            return (ground, None);
        }
        (ground, self.show(render, mesh, is_far))
    }

    fn show(
        &mut self,
        render: &mut dyn RenderPort,
        mesh: BuiltMesh,
        is_far: bool,
    ) -> Option<(MeshHandle, InstanceHandle)> {
        if self.material.is_none() {
            let stone = MaterialDesc {
                roughness: 0.85,
                ..MaterialDesc::default()
            };
            self.material = render.create_material(stone).ok();
        }
        let material = self.material?;
        let center = mesh.center;
        let mesh = MeshData {
            positions: mesh.positions,
            normals: mesh.normals,
            uvs: Vec::new(),
            colors: mesh.colors,
            indices: mesh.indices,
        };
        let mesh = render.create_mesh(mesh).ok()?;
        let mut instance = InstanceDesc::new(mesh, material, Transform::from_translation(center));
        instance.casts_shadows = !is_far;
        let instance = render.spawn_instance(instance);
        if instance.is_err() {
            let _ = render.destroy_mesh(mesh);
        }
        Some((mesh, instance.ok()?))
    }
}

fn release(render: &mut dyn RenderPort, drawn: &Drawn) {
    if let Some((mesh, instance)) = drawn.held {
        let _ = render.despawn_instance(instance);
        let _ = render.destroy_mesh(mesh);
    }
}
