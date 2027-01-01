//! Corners round what the use control would do something with.
//!
//! The server says with what, in [`ow_session::Offered`]. What is shown to the client anyway
//! is framed as it is drawn here, so the frame goes with a car that rolls or somebody who
//! walks; what always stands in the street comes with its place and its size. Only the corners
//! of the box are drawn, so that whatever is inside stays easy to see.

use crate::ClientPorts;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DQuat, DVec3, Transform, Vec3};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle,
};
use ow_session::{Appearance, Offered, PrimitiveShape, ReplicatedEntity, StandIn};

/// The colour of the corners: linear red, green, blue, and how much of what is behind them they
/// hide. Yellow is told from grey, green and blue by everybody.
const COLOR: [f32; 4] = [1.0, 0.72, 0.12, 0.9];
/// How far off the thing its corners stand, in metres.
const ROOM_M: f32 = 0.06;
/// How thick the bars are, as a share of how far off they are, and at least, in metres. With a
/// dark ground behind text they are so much thicker.
const THICK_SHARE: f64 = 0.0032;
const THICK_LEAST_M: f64 = 0.01;
const THICKER: f64 = 1.8;
/// How long the bars are, as a share of the side they lie along, and at most, in metres.
const LONG_SHARE: f32 = 0.24;
const LONG_MOST_M: f32 = 0.6;
/// The steps the thickness goes in, as a share, so that not every step of a walk makes the
/// corners anew.
const THICK_STEP: f64 = 1.25;
/// Nothing larger than this is framed, in metres: the frame would say nothing.
const LARGEST_M: f32 = 25.0;

/// The space something takes up: where its own axes lie, its middle along them, and half its
/// size, in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Space {
    place: Transform,
    half_m: Vec3,
}

/// The corners round what is offered.
#[derive(Debug, Default)]
pub(super) struct Outlines {
    material: Option<MaterialHandle>,
    /// Half the size and the thickness they were made for, in metres.
    drawn: Option<((Vec3, f32), MeshHandle, InstanceHandle)>,
}

impl Outlines {
    /// Draws corners round what is offered, or takes them away when nothing is.
    pub fn draw(
        &mut self,
        ports: &mut ClientPorts,
        eye: DVec3,
        is_bold: bool,
        offered: Option<Offered>,
        things: &[ReplicatedEntity],
    ) {
        let render = ports.render.as_mut();
        let space = offered
            .and_then(|offered| space_of(offered, things))
            .filter(|space| {
                (space.half_m * 2.0)
                    .to_array()
                    .iter()
                    .all(|m| *m < LARGEST_M)
            });
        let looks = space.map(|space| {
            let away_m = space.place.translation.distance(eye);
            (space.half_m, thickness_m(away_m, is_bold))
        });
        if let (Some((was, _, instance)), Some(looks), Some(space)) = (&self.drawn, looks, space)
            && *was == looks
        {
            let _ = render.set_instance_transform(*instance, space.place);
            return;
        }
        if let Some((_, mesh, instance)) = self.drawn.take() {
            let _ = render.despawn_instance(instance);
            let _ = render.destroy_mesh(mesh);
        }
        let (Some(looks), Some(space)) = (looks, space) else {
            return;
        };
        let material = match self.material {
            Some(material) => material,
            None => {
                let made = render.create_material(MaterialDesc {
                    base_color: [1.0; 4],
                    unlit: true,
                    alpha_blend: true,
                    ..MaterialDesc::default()
                });
                let Ok(made) = made else {
                    return;
                };
                *self.material.insert(made)
            }
        };
        let Ok(mesh) = render.create_mesh(corners(looks.0, looks.1)) else {
            return;
        };
        match render.spawn_instance(InstanceDesc::new(mesh, material, space.place)) {
            Ok(instance) => self.drawn = Some((looks, mesh, instance)),
            Err(_) => {
                let _ = render.destroy_mesh(mesh);
            }
        }
    }
}

/// How thick the bars of corners are that are so far off, in metres.
fn thickness_m(away_m: f64, is_bold: bool) -> f32 {
    let bold = if is_bold { THICKER } else { 1.0 };
    let wanted_m = (away_m * THICK_SHARE).max(THICK_LEAST_M) * bold;
    THICK_STEP.powf((wanted_m.ln() / THICK_STEP.ln()).round()) as f32
}

/// The space that what is offered takes up, if it is there to be seen.
fn space_of(offered: Offered, things: &[ReplicatedEntity]) -> Option<Space> {
    match offered {
        Offered::Place(it) => {
            let frame = LocalFrame::at(Geodetic::from_ecef(it.foot));
            let turned = DQuat::from_rotation_y(-f64::from(it.heading_rad));
            let [wide_m, high_m, deep_m] = it.size_m;
            let middle = it.foot + frame.up * f64::from(high_m) * 0.5;
            Some(Space {
                place: Transform::from_translation(middle)
                    .with_rotation((frame.orientation() * turned).as_quat()),
                half_m: Vec3::new(wide_m, high_m, deep_m) * 0.5,
            })
        }
        Offered::Thing(id) => {
            let thing = things.iter().find(|thing| thing.id == id)?;
            let (size_m, lowest_m) = extent(&thing.appearance)?;
            let scale = thing.transform.scale;
            let middle = Vec3::new(0.0, (lowest_m + size_m.y * 0.5) * scale.y, 0.0);
            let turned = thing.transform.rotation;
            let at = thing.transform.translation + turned.rotate(middle).as_dvec3();
            let size = Vec3::new(size_m.x * scale.x, size_m.y * scale.y, size_m.z * scale.z);
            Some(Space {
                place: Transform::from_translation(at).with_rotation(turned),
                half_m: size * 0.5,
            })
        }
    }
}

/// How large something is drawn and how high its lowest point is over its origin, in metres.
fn extent(appearance: &Appearance) -> Option<(Vec3, f32)> {
    let in_the_middle = |size: Vec3| (size, -size.y * 0.5);
    match appearance {
        Appearance::Primitive { shape, size, .. } => match shape {
            PrimitiveShape::Plane => Some((Vec3::new(size.x, 0.02, size.z), 0.0)),
            _ => Some(in_the_middle(*size)),
        },
        Appearance::Figure {
            kind,
            size,
            ground_drop,
            ..
        } => Some(match kind {
            StandIn::Flier
            | StandIn::Submersible
            | StandIn::Torso
            | StandIn::Hips
            | StandIn::Stone
            | StandIn::Cone => in_the_middle(*size),
            // They are measured as they are standing.
            StandIn::Sitting => (Vec3::new(size.x, size.y * 0.75, size.z * 2.0), 0.0),
            _ => (*size, -ground_drop),
        }),
        Appearance::Machine { kind, .. } => {
            let [wide, high, long] = kind.body_m().map(|size| size as f32);
            Some((Vec3::new(wide, high, long), 0.0))
        }
        Appearance::Screen { size, .. } => Some(in_the_middle(Vec3::new(size[0], size[1], 0.05))),
        Appearance::Carried { size, .. } => Some(in_the_middle(*size)),
        Appearance::Hidden | Appearance::Model { .. } | Appearance::Chessmen { .. } => None,
    }
}

/// Three bars at each of the eight corners of a box of half such a size, `thick_m` thick.
fn corners(half_m: Vec3, thick_m: f32) -> MeshData {
    let half = half_m + Vec3::splat(ROOM_M);
    let mut mesh = MeshData::default();
    let long = |side_m: f32| {
        (side_m * 2.0 * LONG_SHARE)
            .min(LONG_MOST_M)
            .max(thick_m * 2.0)
    };
    for corner in 0..8 {
        let sign = |bit: u32| if corner >> bit & 1 == 0 { -1.0 } else { 1.0 };
        let way = Vec3::new(sign(0), sign(1), sign(2));
        let at = Vec3::new(half.x * way.x, half.y * way.y, half.z * way.z);
        for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
            let long_m = long(half.dot(axis));
            let middle = at - axis * (way.dot(axis) * (long_m - thick_m) * 0.5);
            let bar = Vec3::splat(thick_m) + axis * (long_m - thick_m);
            push_box(&mut mesh, middle, bar * 0.5);
        }
    }
    mesh
}

fn push_box(mesh: &mut MeshData, middle: Vec3, half: Vec3) {
    for (out, along) in [
        (Vec3::X, Vec3::Y),
        (Vec3::Y, Vec3::Z),
        (Vec3::Z, Vec3::X),
        (-Vec3::X, Vec3::Z),
        (-Vec3::Y, Vec3::X),
        (-Vec3::Z, Vec3::Y),
    ] {
        let across = out.cross(along);
        let base = mesh.positions.len() as u32;
        for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let at = out + along * a + across * b;
            let at = middle + Vec3::new(at.x * half.x, at.y * half.y, at.z * half.z);
            mesh.positions.push(at.to_array());
            mesh.normals.push(out.to_array());
            mesh.colors.push(COLOR);
        }
        mesh.indices
            .extend([0, 1, 2, 0, 2, 3].map(|corner| base + corner));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_session::{NetId, OfferedPlace};

    #[test]
    fn corners_stand_round_a_thing_and_leave_its_sides_open() {
        let half = Vec3::new(0.9, 0.7, 2.2);
        let mesh = corners(half, 0.02);
        assert_eq!(mesh.positions.len(), 8 * 3 * 24);
        let farthest = |axis: usize| {
            let far = mesh.positions.iter().map(|at| at[axis].abs());
            far.fold(0.0, f32::max)
        };
        for (axis, half_m) in half.to_array().into_iter().enumerate() {
            let over_m = farthest(axis) - half_m;
            assert!((ROOM_M..ROOM_M + 0.02).contains(&over_m), "{over_m}");
        }
        // Nothing lies over the middle of any side.
        let is_in_the_middle = |at: &[f32; 3]| {
            let near = (0..3).filter(|axis| at[*axis].abs() < half.to_array()[*axis] * 0.4);
            near.count() >= 2
        };
        assert!(!mesh.positions.iter().any(is_in_the_middle));
    }

    #[test]
    fn bars_are_as_thick_to_the_eye_near_and_far() {
        let seen = |away_m: f64| f64::from(thickness_m(away_m, false)) / away_m;
        assert!((seen(5.0) / seen(20.0) - 1.0).abs() < 0.25);
        assert!(thickness_m(3.0, true) > thickness_m(3.0, false) * 1.4);
        assert!(thickness_m(0.1, false) > 0.008);
    }

    #[test]
    fn a_place_is_framed_from_its_foot_up_and_what_is_gone_is_not() {
        let foot = Geodetic::from_degrees(34.01, -118.49, 20.0).to_ecef();
        let place = OfferedPlace {
            foot,
            heading_rad: 0.0,
            size_m: [1.7, 0.9, 0.6],
        };
        let space = space_of(Offered::Place(place), &[]).expect("it is there");
        let over_m = space.place.translation.distance(foot);
        assert!((over_m - 0.45).abs() < 1e-3);
        assert_eq!(space_of(Offered::Thing(NetId(4)), &[]), None);
    }
}
