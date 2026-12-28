//! The docks of harbours and the boats moored at them, which float on the tide.
//!
//! Where they are comes from the built tiles. Each tile's are one mesh, made again when the sea
//! has gone up or down by a little, for a gangway turns while a dock only rises.

use crate::earth::built::BuiltLayer;
use ow_built::{BuiltMesh, BuiltTile, docks_mesh, has_docks};
use ow_geo::{GeoRect, Geodetic, MEAN_RADIUS_M, TileId};
use ow_math::{DVec3, Transform};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderPort,
};
use std::collections::BTreeMap;

/// How far from the camera they are drawn, in metres, and how many times farther they are kept.
const REACH_M: f64 = 1_800.0;
const KEEPS: f64 = 1.15;
/// How far the tide goes before they follow it, in metres.
const TIDE_STEP_M: f64 = 0.03;

struct Drawn {
    held: Option<(MeshHandle, InstanceHandle)>,
    /// Where the sea was that it was made for, in metres above the ellipsoid.
    sea_m: f64,
    /// The numbers of the boats that had been taken.
    gone: Vec<u32>,
}

/// The docks and moored boats round the camera.
#[derive(Default)]
pub(crate) struct DockLayer {
    drawn: BTreeMap<TileId, Drawn>,
    material: Option<MaterialHandle>,
    waiting: usize,
}

fn within(at: Geodetic, reach_m: f64) -> GeoRect {
    GeoRect {
        west_rad: at.longitude_rad,
        south_rad: at.latitude_rad,
        east_rad: at.longitude_rad,
        north_rad: at.latitude_rad,
    }
    .expanded(reach_m / MEAN_RADIUS_M / at.latitude_rad.cos().max(0.1))
}

impl DockLayer {
    /// Whether all in reach are drawn.
    pub(crate) fn is_settled(&self) -> bool {
        self.waiting == 0
    }

    /// Runs one frame for an eye at `eye`, in Earth-centred metres, with the sea `sea_m`
    /// metres above the ellipsoid.
    pub(crate) fn update(
        &mut self,
        render: &mut dyn RenderPort,
        eye: DVec3,
        sea_m: f64,
        built: &BuiltLayer,
    ) {
        let eye = Geodetic::from_ecef(eye);
        let is_low = eye.height_m < REACH_M;
        let kept = within(eye, REACH_M * KEEPS);
        let gone: Vec<TileId> = self.drawn.keys().copied().collect();
        for id in gone {
            if (!is_low || !id.bounds().intersects(&kept) || built.areas_of(id).is_none())
                && let Some(drawn) = self.drawn.remove(&id)
            {
                release(render, &drawn);
            }
        }
        self.waiting = 0;
        if !is_low {
            return;
        }
        // One a frame: first of all one that is not there yet.
        let mut next: Option<(bool, TileId)> = None;
        for id in built.shown_in(&within(eye, REACH_M)) {
            let is_new = match self.drawn.get(&id) {
                Some(drawn)
                    if (drawn.sea_m - sea_m).abs() < TIDE_STEP_M
                        && drawn.gone == built.boats_gone(id) =>
                {
                    continue;
                }
                Some(_) => false,
                None => true,
            };
            let mut tile = BuiltTile::empty(id);
            tile.areas = built.areas_of(id).map(<[_]>::to_vec).unwrap_or_default();
            if !has_docks(&tile) {
                continue;
            }
            self.waiting += usize::from(is_new);
            if next.is_none_or(|(known_new, _)| is_new && !known_new) {
                next = Some((is_new, id));
            }
        }
        let Some((is_new, id)) = next else { return };
        self.waiting -= usize::from(is_new);
        let mut tile = BuiltTile::empty(id);
        tile.areas = built.areas_of(id).map(<[_]>::to_vec).unwrap_or_default();
        let gone = built.boats_gone(id);
        let mesh = docks_mesh(&tile, sea_m, &gone);
        let held = self.make(render, mesh);
        if let Some(old) = self.drawn.insert(id, Drawn { held, sea_m, gone }) {
            release(render, &old);
        }
    }

    fn make(
        &mut self,
        render: &mut dyn RenderPort,
        mesh: BuiltMesh,
    ) -> Option<(MeshHandle, InstanceHandle)> {
        if mesh.is_empty() {
            return None;
        }
        if self.material.is_none() {
            let painted = MaterialDesc {
                roughness: 0.45,
                ..MaterialDesc::default()
            };
            self.material = render.create_material(painted).ok();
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
        let instance = render.spawn_instance(InstanceDesc {
            mesh,
            material,
            transform: Transform::from_translation(center),
            casts_shadows: true,
            visible: true,
        });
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
