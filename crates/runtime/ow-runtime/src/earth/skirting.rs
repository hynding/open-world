//! The soft shade at the foot of walls, and the light of doors and shop windows before them.
//!
//! The walls come from the built tiles and the ground from the terrain, as finely as it is drawn.
//! The land near the camera is cut into patches, each one mesh, and one is made in a frame.

use crate::earth::built::BuiltLayer;
use crate::earth::footing::shade_material;
use crate::earth::terrain::TerrainLayer;
use ow_built::{Building, BuiltMesh, BuiltTile, LampFront, Place, foot_shade_mesh, shine_mesh};
use ow_geo::{GeoRect, Geodetic, MEAN_RADIUS_M, Quarter, TileId};
use ow_math::{DVec3, Transform, hypot};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderPort,
};
use std::collections::{BTreeMap, BTreeSet};

/// The level of the tiles that are patches: they are 76 m across.
const LEVEL: u8 = 18;
/// How far from the camera they are drawn, in metres, and how many times farther one is kept.
const REACH_M: f64 = 110.0;
const KEEPS: f64 = 1.25;
/// The coarsest ground it is laid on.
const GROUND_FROM: u8 = 15;
/// How much nearer the eye it is taken to be than it is: more than a street with its slabs.
const DEPTH_BIAS_FRACTION: f32 = 0.005;
/// How brightly the glass of a lantern beside a door shines, in candela per square metre, as red,
/// green and blue. What it lights is as much weaker as it is less opaque.
const SHINE_CD_M2: [f32; 3] = [17.0, 11.2, 5.6];
/// How far from the middle of a patch a door in it may be, in metres.
const DOORS_WITHIN_M: f64 = 90.0;

/// What a patch was made of: how fine the ground was, and a number that changes with the walls.
type MadeOf = (u8, u64);

struct Patch {
    shade: Option<Laid>,
    /// The light there after dark, and whether it is shown.
    shine: Option<Laid>,
    shines: bool,
    made_of: MadeOf,
}

/// A mesh that lies on the walls and the ground.
type Laid = (MeshHandle, InstanceHandle);

/// The buildings of a built tile by the patch they are in, as places in the tile's list.
struct Known {
    patches: BTreeMap<TileId, Vec<u32>>,
    /// How often the tile had been made anew then.
    renewals: u32,
    /// The wall sections that were knocked out then.
    walls_lost: Vec<(u32, u64)>,
}

/// The shade at the foot of the walls round the camera.
#[derive(Default)]
pub(crate) struct SkirtingLayer {
    known: BTreeMap<TileId, Known>,
    patches: BTreeMap<TileId, Patch>,
    material: Option<MaterialHandle>,
    shining: Option<MaterialHandle>,
    waiting: usize,
}

/// The patch that a building is in.
fn patch_of(building: &Building) -> Option<TileId> {
    let first = building.footprint.first()?;
    let (latitude, longitude) = (
        first.latitude_deg.to_radians(),
        first.longitude_deg.to_radians(),
    );
    Some(TileId::containing(LEVEL, latitude, longitude))
}

impl SkirtingLayer {
    /// Whether every patch in reach is drawn.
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
        let above_m = terrain
            .ground_height_m(eye.latitude_rad, eye.longitude_rad)
            .map_or(f64::INFINITY, |ground| (eye.height_m - ground).max(0.0));
        let shown = if above_m < REACH_M {
            built.shown_in(&GeoRect::around(eye, REACH_M * KEEPS))
        } else {
            Vec::new()
        };
        self.know(built, &shown);

        // What each patch in reach would be made of now.
        let mut around: BTreeMap<TileId, u64> = BTreeMap::new();
        for known in self.known.values() {
            for (id, buildings) in &known.patches {
                let walls = around.entry(*id).or_insert(0);
                let renewals = u64::from(known.renewals) << 32;
                *walls = walls.wrapping_add(buildings.len() as u64 + renewals);
                for (index, lost) in &known.walls_lost {
                    if buildings.binary_search(index).is_ok() {
                        *walls = walls
                            .wrapping_mul(31)
                            .wrapping_add(lost ^ u64::from(*index));
                    }
                }
            }
        }
        let mut kept = BTreeSet::new();
        let mut next: Option<(f64, TileId, MadeOf)> = None;
        self.waiting = 0;
        for (id, walls) in around {
            let bounds = id.bounds();
            let (latitude, longitude) = bounds.clamp(eye.latitude_rad, eye.longitude_rad);
            let east = (longitude - eye.longitude_rad) * eye.latitude_rad.cos();
            let away_m = hypot(latitude - eye.latitude_rad, east) * MEAN_RADIUS_M;
            let patch = self.patches.get(&id);
            let reach_m = REACH_M * if patch.is_some() { KEEPS } else { 1.0 };
            if hypot(away_m, above_m) >= reach_m {
                continue;
            }
            kept.insert(id);
            let middle = bounds.center();
            let level = terrain.level_at(middle.latitude_rad, middle.longitude_rad);
            let made_of = (level.unwrap_or(0), walls);
            if made_of.0 < GROUND_FROM || patch.is_some_and(|patch| patch.made_of == made_of) {
                continue;
            }
            self.waiting += 1;
            if next.is_none_or(|(nearest_m, ..)| away_m < nearest_m) {
                next = Some((away_m, id, made_of));
            }
        }
        self.patches.retain(|id, patch| {
            let stays = kept.contains(id);
            if !stays {
                release(render, patch);
            }
            stays
        });
        if let Some((_, id, made_of)) = next {
            self.waiting -= 1;
            let [shade, shine] = self.make(render, id, terrain, built);
            let patch = Patch {
                shade,
                shine,
                shines: false,
                made_of,
            };
            if let Some(old) = self.patches.insert(id, patch) {
                release(render, &old);
            }
        }
        for (id, patch) in &mut self.patches {
            let Some((_, instance)) = patch.shine else {
                continue;
            };
            let shines = built.shines_in(Quarter::of(*id));
            if shines != patch.shines && render.set_instance_visible(instance, shines).is_ok() {
                patch.shines = shines;
            }
        }
    }

    /// Learns which patches the buildings of the tiles in reach are in, and what they have lost.
    fn know(&mut self, built: &BuiltLayer, shown: &[TileId]) {
        self.known.retain(|id, _| shown.contains(id));
        for id in shown {
            let Some(standing) = built.walls_in(*id) else {
                continue;
            };
            let renewals = built.renewals_of(*id);
            if (self.known.get(id)).is_some_and(|known| known.renewals != renewals) {
                self.known.remove(id);
            }
            let known = self.known.entry(*id).or_insert_with(|| {
                let mut patches: BTreeMap<TileId, Vec<u32>> = BTreeMap::new();
                for (index, building) in standing.buildings.iter().enumerate() {
                    if let Some(patch) = patch_of(building) {
                        patches.entry(patch).or_default().push(index as u32);
                    }
                }
                Known {
                    patches,
                    renewals,
                    walls_lost: Vec::new(),
                }
            });
            if known.walls_lost != standing.walls_lost() {
                known.walls_lost = standing.walls_lost().to_vec();
            }
        }
    }

    fn make(
        &mut self,
        render: &mut dyn RenderPort,
        id: TileId,
        terrain: &TerrainLayer,
        built: &BuiltLayer,
    ) -> [Option<Laid>; 2] {
        let mut tile = BuiltTile::empty(id);
        let mut lost: Vec<u64> = Vec::new();
        for (on, known) in &self.known {
            let (Some(standing), Some(buildings)) = (built.walls_in(*on), known.patches.get(&id))
            else {
                continue;
            };
            for index in buildings {
                let Some(building) = standing.buildings.get(*index as usize) else {
                    continue;
                };
                let number = tile.buildings.len() as u32;
                let places = standing.places.iter();
                let places = places.filter(|place| place.building == *index);
                tile.places.extend(places.map(|place| Place {
                    building: number,
                    ..*place
                }));
                tile.buildings.push(building.clone());
                lost.push(standing.lost(*index));
            }
        }
        let lost_of = |index: u32| lost.get(index as usize).copied().unwrap_or(0);
        let ground = terrain.drawn_height_m();
        let shade = foot_shade_mesh(&tile, &lost_of, &ground);
        let shade = lay(render, shade, &mut self.material, true, &|| {
            shade_material(DEPTH_BIAS_FRACTION)
        });
        // What has been knocked about has no light.
        let middle = id.bounds().center();
        let base_m = tile
            .buildings
            .first()
            .map_or(0.0, |it| f64::from(it.base_m));
        let middle = Geodetic::new(middle.latitude_rad, middle.longitude_rad, base_m).to_ecef();
        let stands = |number: u64| {
            let mut buildings = (0_u32..).zip(&tile.buildings);
            buildings.any(|(index, it)| it.number() == number && lost_of(index) == 0)
        };
        let facades = built.facades_near(middle, DOORS_WITHIN_M);
        let fronts: Vec<LampFront> = facades
            .iter()
            .filter(|facade| stands(facade.house))
            .filter_map(|facade| facade.lamp_front())
            .collect();
        let is_whole = |place: &Place| lost.get(place.building as usize) == Some(&0);
        tile.places.retain(is_whole);
        let shine = shine_mesh(&tile, &fronts, &ground);
        let shine = lay(render, shine, &mut self.shining, false, &|| MaterialDesc {
            base_color: [0.0, 0.0, 0.0, 1.0],
            emissive: SHINE_CD_M2,
            roughness: 1.0,
            alpha_blend: true,
            depth_bias_fraction: DEPTH_BIAS_FRACTION,
            ..MaterialDesc::default()
        });
        [shade, shine]
    }
}

/// Hands the renderer a mesh that lies on walls and the ground, of a material that is made the
/// first time. An empty one is not there.
fn lay(
    render: &mut dyn RenderPort,
    mesh: BuiltMesh,
    material: &mut Option<MaterialHandle>,
    visible: bool,
    desc: &dyn Fn() -> MaterialDesc,
) -> Option<Laid> {
    if mesh.is_empty() {
        return None;
    }
    if material.is_none() {
        *material = render.create_material(desc()).ok();
    }
    let material = (*material)?;
    let center = mesh.center;
    let mesh = MeshData {
        positions: mesh.positions,
        normals: mesh.normals,
        colors: mesh.colors,
        indices: mesh.indices,
        ..MeshData::default()
    };
    let mesh = render.create_mesh(mesh).ok()?;
    let instance = render.spawn_instance(InstanceDesc {
        casts_shadows: false,
        visible,
        ..InstanceDesc::new(mesh, material, Transform::from_translation(center))
    });
    if instance.is_err() {
        let _ = render.destroy_mesh(mesh);
    }
    Some((mesh, instance.ok()?))
}

fn release(render: &mut dyn RenderPort, patch: &Patch) {
    for (mesh, instance) in patch.shade.into_iter().chain(patch.shine) {
        let _ = render.despawn_instance(instance);
        let _ = render.destroy_mesh(mesh);
    }
}
