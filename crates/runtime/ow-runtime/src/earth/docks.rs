//! The docks of harbours and the boats moored at them, which float on the tide.
//!
//! Where they are comes from the built tiles. Each tile's are one mesh, made again when the sea
//! has gone up or down by a little, for a gangway turns while a dock only rises. What stands
//! about on them is drawn near the eye only, each kind once for all of its kind.

use crate::earth::built::BuiltLayer;
use crate::play::sound::{Harbor, is_heard};
use ow_built::{
    BuiltMesh, BuiltTile, DockThing, Fitting, FittingKind, MapThing, docks_mesh, floats, has_docks,
    moored_masts,
};
use ow_geo::{GeoRect, Geodetic, LocalFrame, MEAN_RADIUS_M, TileId};
use ow_math::{DVec3, Quat, Transform, Vec3};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderPort,
};
use ow_props::Prop;
use std::collections::BTreeMap;
use std::sync::Arc;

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
    /// What stands on the docks as the tile has it, and where each is with the sea at the level
    /// of the ellipsoid, in Earth-centred metres.
    things: (Arc<[DockThing]>, Vec<DVec3>),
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

/// What a thing is drawn as: its kind, and its model and colour where it has one.
type Looks = (FittingKind, Option<(Prop, [u8; 3])>);

/// The docks and moored boats round the camera.
#[derive(Default)]
pub(crate) struct DockLayer {
    drawn: BTreeMap<TileId, Drawn>,
    material: Option<MaterialHandle>,
    waiting: usize,
    things: Vec<Shown>,
    /// The models drawn so far, by what they look like.
    models: Vec<(Looks, MeshHandle)>,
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
            self.show_things(render, eye, sea_m, built);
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
        self.show_things(render, eye, sea_m, built);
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
            None => (
                <(Arc<[DockThing]>, Vec<DVec3>)>::default(),
                floats(&tile),
                moored_masts(&tile),
            ),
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
    pub(crate) fn heard(&self, ear: DVec3, within_m: f64, built: &BuiltLayer) -> Harbor {
        let mut harbor = Harbor::default();
        let up = ear.normalize_or(DVec3::Y);
        let is_near = |at: &DVec3| at.distance(ear) < within_m;
        let over_sea = |at: &Geodetic, sea_m: f64, up_m: f64| {
            let height_m = sea_m + up_m;
            Geodetic { height_m, ..*at }.to_ecef()
        };
        for (id, drawn) in &self.drawn {
            let sea_m = drawn.sea_m;
            let floats = drawn.floats.iter().map(|at| over_sea(at, sea_m, 0.0));
            harbor.floats.extend(floats.filter(is_near));
            let masts = drawn.masts.iter();
            let halfway = masts.map(|(at, top_m)| over_sea(at, sea_m, top_m * 0.5));
            harbor.masts.extend(halfway.filter(is_near));
            let down = built.afloat_in(*id).map_or(&[][..], |(_, down)| down);
            let things = drawn.things.0.iter().zip(&drawn.things.1);
            harbor
                .things
                .extend(things.filter_map(|(DockThing { thing, .. }, at)| {
                    let (model, _) = thing.kind.look(thing.number)?;
                    let at = *at + up * sea_m;
                    let is_there = is_heard(model) && !down.contains(&thing.number);
                    (is_there && is_near(&at)).then_some((model, at))
                }));
        }
        harbor
    }

    /// Draws what stands on the docks near the eye, at the height of the sea, and nothing
    /// further off. At most one model is made at a time.
    fn show_things(
        &mut self,
        render: &mut dyn RenderPort,
        eye: Geodetic,
        sea_m: f64,
        built: &BuiltLayer,
    ) {
        for (id, drawn) in &mut self.drawn {
            let Some((things, _)) = built.afloat_in(*id) else {
                continue;
            };
            if Arc::ptr_eq(things, &drawn.things.0) {
                continue;
            }
            // The tile is new, or somebody changed it.
            self.things.retain(|shown| {
                let stays = shown.of.0 != *id;
                if !stays {
                    let _ = render.despawn_instance(shown.instance);
                }
                stays
            });
            let places = things.iter().map(|it| place_of(&it.thing, 0.0).translation);
            drawn.things = (things.clone(), places.collect());
        }
        // Their places are level with the ellipsoid, as the docks' are but for the tide.
        let eye = Geodetic {
            height_m: eye.height_m - sea_m,
            ..eye
        };
        let eye = eye.to_ecef();
        let drawn = &self.drawn;
        let down = |id: TileId| built.afloat_in(id).map_or(&[][..], |(_, down)| down);
        let thing = |(id, index): (TileId, usize)| {
            let (things, places) = &drawn.get(&id)?.things;
            let thing = &things.get(index)?.thing;
            (!down(id).contains(&thing.number)).then_some((thing, *places.get(index)?))
        };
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
            let things = tile.things.0.iter().zip(&tile.things.1);
            for (number, (DockThing { thing: of, .. }, at)) in things.enumerate() {
                let is_shown = || self.things.iter().any(|shown| shown.of == (*id, number));
                if at.distance(eye) > THINGS_M.0 || is_shown() || down(*id).contains(&of.number) {
                    continue;
                }
                let look: Looks = (of.kind, of.kind.look(of.number));
                let known = self.models.iter().find(|(other, _)| *other == look);
                let mesh = match known {
                    Some((_, mesh)) => *mesh,
                    None if is_made => continue,
                    None => {
                        is_made = true;
                        let shape = MapThing::Fitting {
                            kind: of.kind,
                            like: of.number,
                        };
                        let solid = shape.mesh();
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
fn place_of(thing: &Fitting, sea_m: f64) -> Transform {
    let foot = Geodetic::from_degrees(
        thing.point.latitude_deg,
        thing.point.longitude_deg,
        sea_m + f64::from(thing.base_m),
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
        let thing = Fitting {
            number: 1,
            kind: FittingKind::Bench,
            point: GeoPoint::new(-118.45, 33.98),
            base_m: 0.5,
            heading_rad: std::f64::consts::FRAC_PI_2,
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
