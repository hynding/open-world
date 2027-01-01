//! The arms of the cranes over building sites, as they stand while nobody works them. Near the
//! players the server has each as a machine, and then that is drawn instead.

use crate::earth::built::BuiltLayer;
use crate::machine_mesh::{Drawn, TOWER_CRANE_COLOR, machine_of};
use ow_built::SiteCrane;
use ow_geo::{GeoRect, Geodetic, LocalFrame, MEAN_RADIUS_M, TileId};
use ow_math::{DQuat, DVec3, Transform};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderPort,
};
use ow_props::MachinePart;
use ow_session::{ReplicatedEntity, Snapshot};
use ow_vehicles::{Machine, MachineKind};
use std::collections::BTreeMap;

/// How far from the camera they are drawn, in metres, and how many times farther they are kept.
const REACH_M: f64 = 2_500.0;
const KEEPS: f64 = 1.1;
/// How near the foot of one a machine is that is the same crane, in metres.
const SAME_M: f64 = 3.0;

struct Arm {
    foot: DVec3,
    parts: Vec<InstanceHandle>,
    is_shown: bool,
}

/// The arms round the camera.
#[derive(Default)]
pub(crate) struct CraneLayer {
    drawn: BTreeMap<(TileId, usize), Arm>,
    meshes: Vec<(MachinePart, MeshHandle)>,
    material: Option<MaterialHandle>,
}

/// Where the foot of a crane is and which way it faces.
fn stands(crane: &SiteCrane) -> Transform {
    let foot = Geodetic::from_degrees(
        crane.point.latitude_deg,
        crane.point.longitude_deg,
        f64::from(crane.base_m),
    );
    let frame = LocalFrame::at(foot);
    let turned = frame.orientation() * DQuat::from_rotation_y(-crane.heading_rad);
    Transform::from_translation(frame.origin).with_rotation(turned.as_quat())
}

/// The parts of a crane that nobody works and where each is.
fn parts_of(crane: &SiteCrane) -> Vec<(MachinePart, Transform)> {
    let kind = MachineKind::TowerCrane;
    let machine = Machine::at_rest(kind, crane.heading_rad, f64::from(crane.jib_m));
    let at = stands(crane);
    let parts = Drawn::at(machine.told(false)).parts(kind);
    let placed = parts.into_iter().map(|(part, on)| {
        let off = at.rotation.as_dquat() * on.translation;
        let whole = Transform {
            translation: at.translation + off,
            rotation: at.rotation * on.rotation,
            scale: on.scale,
        };
        (part, whole)
    });
    placed.collect()
}

/// Where the tower cranes are that the server has as machines.
fn worked(snapshot: &Snapshot) -> Vec<DVec3> {
    let is_one = |entity: &&ReplicatedEntity| {
        machine_of(entity).is_some_and(|(kind, _)| kind == MachineKind::TowerCrane)
    };
    let cranes = snapshot.entities.iter().filter(is_one);
    cranes.map(|entity| entity.transform.translation).collect()
}

impl CraneLayer {
    /// Runs one frame for an eye at `eye`, in Earth-centred metres.
    pub(crate) fn update(
        &mut self,
        render: &mut dyn RenderPort,
        eye: DVec3,
        snapshot: &Snapshot,
        built: &BuiltLayer,
    ) {
        let at = Geodetic::from_ecef(eye);
        let area = GeoRect {
            west_rad: at.longitude_rad,
            south_rad: at.latitude_rad,
            east_rad: at.longitude_rad,
            north_rad: at.latitude_rad,
        }
        .expanded(REACH_M * KEEPS / MEAN_RADIUS_M / at.latitude_rad.cos().max(0.1));
        let tiles = if at.height_m < REACH_M {
            built.shown_in(&area)
        } else {
            Vec::new()
        };
        self.drawn.retain(|(tile, _), arm| {
            let stays = tiles.contains(tile) && arm.foot.distance(eye) < REACH_M * KEEPS;
            if !stays {
                for part in &arm.parts {
                    let _ = render.despawn_instance(*part);
                }
            }
            stays
        });
        for tile in tiles {
            for (number, crane) in built.cranes_of(tile).iter().enumerate() {
                let foot = stands(crane).translation;
                if foot.distance(eye) < REACH_M && !self.drawn.contains_key(&(tile, number)) {
                    let parts = self.put_up(render, crane);
                    let arm = Arm {
                        foot,
                        parts,
                        is_shown: true,
                    };
                    self.drawn.insert((tile, number), arm);
                }
            }
        }
        let worked = worked(snapshot);
        for arm in self.drawn.values_mut() {
            let is_shown = !worked.iter().any(|at| at.distance(arm.foot) < SAME_M);
            if is_shown != arm.is_shown {
                arm.is_shown = is_shown;
                for part in &arm.parts {
                    let _ = render.set_instance_visible(*part, is_shown);
                }
            }
        }
    }

    fn put_up(&mut self, render: &mut dyn RenderPort, crane: &SiteCrane) -> Vec<InstanceHandle> {
        if self.material.is_none() {
            let painted = MaterialDesc {
                roughness: 0.45,
                ..MaterialDesc::default()
            };
            self.material = render.create_material(painted).ok();
        }
        let Some(material) = self.material else {
            return Vec::new();
        };
        let mut instances = Vec::new();
        for (part, transform) in parts_of(crane) {
            let known = self.meshes.iter().find(|(of, _)| *of == part);
            let mesh = known.map(|(_, mesh)| *mesh).or_else(|| {
                let solid = part.solid(TOWER_CRANE_COLOR);
                let data = MeshData {
                    positions: solid.positions,
                    normals: solid.normals,
                    uvs: Vec::new(),
                    colors: solid.colors,
                    indices: solid.indices,
                };
                let mesh = render.create_mesh(data).ok()?;
                self.meshes.push((part, mesh));
                Some(mesh)
            });
            let Some(mesh) = mesh else { continue };
            let instance = render.spawn_instance(InstanceDesc {
                mesh,
                material,
                transform,
                casts_shadows: true,
                visible: true,
            });
            instances.extend(instance);
        }
        instances
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_built::GeoPoint;

    #[test]
    fn an_arm_stands_on_its_mast_and_points_where_the_map_has_it() {
        let crane = SiteCrane {
            point: GeoPoint::new(10.0, 50.0),
            base_m: 12.0,
            jib_m: 26.0,
            heading_rad: std::f64::consts::FRAC_PI_2,
        };
        let parts = parts_of(&crane);
        let (arm, at) = parts[0];
        assert_eq!(arm, MachinePart::TowerCraneArm);
        let frame = LocalFrame::at(Geodetic::from_degrees(50.0, 10.0, 12.0));
        let foot = frame.to_local(at.translation);
        assert!((foot.y - 26.0).abs() < 1e-3 && foot.x.abs() < 1e-3);
        // Its trolley is out along it, to the east.
        let trolley = frame.to_local(parts[1].1.translation);
        assert!(trolley.x > 5.0 && trolley.z.abs() < 1e-3, "{trolley:?}");
    }
}
