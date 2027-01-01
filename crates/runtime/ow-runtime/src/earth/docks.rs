//! The docks of harbours and the boats moored at them, which float on the tide.
//!
//! Where they are comes from the built tiles. Each tile's are one mesh, made again when the sea
//! has gone up or down by a little, for a gangway turns while a dock only rises. What stands
//! about on them is drawn near the eye only, each kind once for all of its kind.

use crate::earth::built::BuiltLayer;
use crate::play::sound::{Harbor, is_heard};
use ow_built::{
    BuiltMesh, BuiltTile, DockThing, dock_things, docks_mesh, floats, has_docks, moored_masts,
};
use ow_geo::{GeoRect, Geodetic, LocalFrame, MEAN_RADIUS_M, TileId};
use ow_math::{DVec3, Quat, Transform, Vec3};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderPort,
};
use ow_props::Prop;
use std::collections::BTreeMap;

/// How far from the camera they are drawn, in metres, and how many times farther they are kept.
const REACH_M: f64 = 1_800.0;
const KEEPS: f64 = 1.15;
/// How far the tide goes before they follow it, in metres.
const TIDE_STEP_M: f64 = 0.03;
/// How near the eye what stands on them is drawn, and how far it is kept, in metres.
const THINGS_M: (f64, f64) = (70.0, 78.0);
/// How far the tide goes before those things follow it, in metres.
const THINGS_STEP_M: f64 = 0.005;

struct Drawn {
    held: Option<(MeshHandle, InstanceHandle)>,
    /// Where the sea was that it was made for, in metres above the ellipsoid.
    sea_m: f64,
    /// The numbers of the boats that had been taken.
    gone: Vec<u32>,
    /// What stands on the docks, each with its middle at the level of the ellipsoid, in
    /// Earth-centred metres.
    things: Vec<(DockThing, DVec3)>,
    /// Places along the docks that float and the masts moored at them, for the ear.
    floats: Vec<Geodetic>,
    masts: Vec<(Geodetic, f64)>,
}

/// One thing on a dock that is drawn: its tile, its number there, and how high the sea was it
/// was put down for, in metres above the ellipsoid.
struct Shown {
    of: (TileId, usize),
    instance: InstanceHandle,
    sea_m: f64,
}

/// The docks and moored boats round the camera.
#[derive(Default)]
pub(crate) struct DockLayer {
    drawn: BTreeMap<TileId, Drawn>,
    material: Option<MaterialHandle>,
    waiting: usize,
    things: Vec<Shown>,
    /// The models drawn so far, by what they are and their colour.
    models: Vec<((Prop, [f32; 4]), MeshHandle)>,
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
            self.show_things(render, eye, sea_m);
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
        self.show_things(render, eye, sea_m);
        let Some((is_new, id)) = next else { return };
        self.waiting -= usize::from(is_new);
        let mut tile = BuiltTile::empty(id);
        tile.areas = built.areas_of(id).map(<[_]>::to_vec).unwrap_or_default();
        let gone = built.boats_gone(id);
        let mesh = docks_mesh(&tile, sea_m, &gone);
        let held = self.make(render, mesh);
        let (things, floats, masts) = match self.drawn.get_mut(&id) {
            Some(old) => (
                std::mem::take(&mut old.things),
                std::mem::take(&mut old.floats),
                std::mem::take(&mut old.masts),
            ),
            None => {
                let things = dock_things(&tile).into_iter();
                let placed = things.map(|thing| (thing, place_of(&thing, 0.0).translation));
                (placed.collect(), floats(&tile), moored_masts(&tile))
            }
        };
        let now = Drawn {
            held,
            sea_m,
            gone,
            things,
            floats,
            masts,
        };
        if let Some(old) = self.drawn.insert(id, now) {
            release(render, &old);
        }
    }

    /// What is heard of the docks within `within_m` metres of an ear at `ear`, in Earth-centred
    /// metres.
    pub(crate) fn heard(&self, ear: DVec3, within_m: f64) -> Harbor {
        let mut harbor = Harbor::default();
        let up = ear.normalize_or(DVec3::Y);
        let is_near = |at: &DVec3| at.distance(ear) < within_m;
        let over_sea = |at: &Geodetic, sea_m: f64, up_m: f64| {
            let height_m = sea_m + up_m;
            Geodetic { height_m, ..*at }.to_ecef()
        };
        for drawn in self.drawn.values() {
            let sea_m = drawn.sea_m;
            let floats = drawn.floats.iter().map(|at| over_sea(at, sea_m, 0.0));
            harbor.floats.extend(floats.filter(is_near));
            let masts = drawn.masts.iter();
            let halfway = masts.map(|(at, top_m)| over_sea(at, sea_m, top_m * 0.5));
            harbor.masts.extend(halfway.filter(is_near));
            let things = drawn.things.iter().filter(|(of, _)| is_heard(of.model));
            harbor.things.extend(
                things
                    .map(|(of, at)| (of.model, *at + up * sea_m))
                    .filter(|(_, at)| is_near(at)),
            );
        }
        harbor
    }

    /// Draws what stands on the docks near the eye, at the height of the sea, and nothing
    /// further off. At most one model is made at a time.
    fn show_things(&mut self, render: &mut dyn RenderPort, eye: Geodetic, sea_m: f64) {
        // Their places are level with the ellipsoid, as the docks' are but for the tide.
        let eye = Geodetic {
            height_m: eye.height_m - sea_m,
            ..eye
        };
        let eye = eye.to_ecef();
        let drawn = &self.drawn;
        let thing = |(id, number): (TileId, usize)| drawn.get(&id)?.things.get(number);
        self.things.retain_mut(|shown| {
            let Some((of, _)) = thing(shown.of).filter(|(_, at)| at.distance(eye) < THINGS_M.1)
            else {
                let _ = render.despawn_instance(shown.instance);
                return false;
            };
            if (shown.sea_m - sea_m).abs() > THINGS_STEP_M {
                let _ = render.set_instance_transform(shown.instance, place_of(of, sea_m));
                shown.sea_m = sea_m;
            }
            true
        });
        let Some(material) = self.material else {
            return;
        };
        let mut is_made = false;
        for (id, tile) in &self.drawn {
            for (number, (of, at)) in tile.things.iter().enumerate() {
                let is_shown = || self.things.iter().any(|shown| shown.of == (*id, number));
                if at.distance(eye) > THINGS_M.0 || is_shown() {
                    continue;
                }
                let look = (of.model, of.color);
                let known = self.models.iter().find(|(other, _)| *other == look);
                let mesh = match known {
                    Some((_, mesh)) => *mesh,
                    None if is_made => continue,
                    None => {
                        is_made = true;
                        let solid = of.model.solid(of.color);
                        let made = render.create_mesh(MeshData {
                            positions: solid.positions,
                            normals: solid.normals,
                            uvs: Vec::new(),
                            colors: solid.colors,
                            indices: solid.indices,
                        });
                        let Ok(mesh) = made else { continue };
                        self.models.push((look, mesh));
                        mesh
                    }
                };
                let instance = render.spawn_instance(InstanceDesc {
                    mesh,
                    material,
                    transform: place_of(of, sea_m),
                    casts_shadows: true,
                    visible: true,
                });
                if let Ok(instance) = instance {
                    self.things.push(Shown {
                        of: (*id, number),
                        instance,
                        sea_m,
                    });
                }
            }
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

/// Where a thing on a dock is with the sea so high, in metres above the ellipsoid.
fn place_of(thing: &DockThing, sea_m: f64) -> Transform {
    let foot = Geodetic::from_degrees(
        thing.point.latitude_deg,
        thing.point.longitude_deg,
        sea_m + f64::from(thing.deck_m),
    );
    let frame = LocalFrame::at(foot);
    Transform {
        translation: frame.origin,
        rotation: frame.orientation().as_quat() * Quat::from_rotation_y(-thing.heading_rad as f32),
        scale: Vec3::ONE,
    }
}

fn release(render: &mut dyn RenderPort, drawn: &Drawn) {
    if let Some((mesh, instance)) = drawn.held {
        let _ = render.despawn_instance(instance);
        let _ = render.destroy_mesh(mesh);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_built::GeoPoint;

    #[test]
    fn what_stands_on_a_dock_goes_up_with_the_tide() {
        let thing = DockThing {
            model: Prop::DockBox,
            color: [0.7, 0.7, 0.7, 1.0],
            point: GeoPoint::new(-118.45, 33.98),
            deck_m: 0.5,
            heading_rad: std::f64::consts::FRAC_PI_2,
            is_solid: true,
        };
        let (low, high) = (place_of(&thing, -35.0), place_of(&thing, -34.0));
        assert!((low.translation.distance(high.translation) - 1.0).abs() < 1e-6);
        assert!((Geodetic::from_ecef(low.translation).height_m + 34.5).abs() < 1e-3);
        // Its front, which is against Z, is to the east.
        let frame = LocalFrame::at(Geodetic::from_ecef(low.translation));
        let front = frame.direction_to_local((low.rotation * -Vec3::Z).as_dvec3());
        assert!(front.x > 0.999, "{front:?}");
    }
}
