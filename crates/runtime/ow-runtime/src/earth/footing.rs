//! The soft shade under what stands on the ground.
//!
//! Where a wheel or a shoe meets the street, little of the light from all around gets in
//! between. Without that shade things seem to float, most of all where the sun does not
//! reach. It is a dark patch with a soft edge, all of them in one mesh, so that it costs next
//! to nothing on any device.

use crate::ClientPorts;
use ow_geo::Geodetic;
use ow_math::{DVec3, Transform, Vec3};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderPort,
};
use ow_session::{Appearance, PrimitiveShape, Snapshot, StandIn};
use std::f32::consts::TAU;

/// How far from the eye things have it, in metres, and from where on it gets fainter.
const SEEN_WITHIN_M: f64 = 60.0;
const FAINTER_FROM_M: f64 = 40.0;
/// How much of the light it takes under something wide that is low over the ground, such as a
/// car, and under someone's feet, as shares.
const UNDER_WIDE: f32 = 0.62;
const UNDER_FEET: f32 = 0.42;
/// Something at least this wide and long is wide, in metres.
const WIDE_FROM_M: f32 = 1.0;
/// How far beyond a thing's edge the shade reaches, as a share of its narrower side, and at the
/// least and the most, in metres.
const BEYOND: f32 = 0.35;
const BEYOND_M: (f32, f32) = (0.08, 0.4);
/// How far in from the edge it is darkest, as a share of the way to the middle.
const DARK_WITHIN: f32 = 0.72;
/// How much of it is left halfway from there to its end.
const HALFWAY: f32 = 0.38;
/// How high over the ground a thing may be before its shade begins to fade, and where there is
/// none, in metres.
const LIFTED_M: (f64, f64) = (0.15, 0.9);
/// How far below the ground, as it is known here, a thing may stand and have shade, in metres.
const SUNK_M: f64 = 0.6;
/// How high over what a thing stands on it lies, in metres, and how much nearer the eye it is
/// taken to be than it is: more than a street with its markings and a puddle.
const LIES_M: f32 = 0.015;
const DEPTH_BIAS_FRACTION: f32 = 0.006;
/// How wide an aeroplane or a helicopter is taken to be, in metres: its wings are too high.
const FUSELAGE_M: f32 = 1.4;
/// The same for a jet and a heavy helicopter.
const LARGE_FUSELAGE_M: f32 = 2.2;
/// How many corners the edge of one has, and of how many one goes on to the next where it is
/// under feet farther off than so many metres.
const CORNERS: usize = 16;
const COARSE: (usize, f64) = (2, 18.0);
/// How square the corners of the shade under a box are: 1 for an ellipse, less for a box.
const SQUARE: f32 = 0.45;
/// The cosine of how far a box may lean and still lie on a side.
const LEVEL_COS: f64 = 0.94;

/// The height of what can be stood on under a place, in metres above the ellipsoid, where it
/// is known.
type GroundM<'a> = &'a dyn Fn(Geodetic) -> Option<f64>;

/// The shade under one thing.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Patch {
    /// The middle of the thing's foot, in Earth-centred metres.
    foot: DVec3,
    /// Two level ways across it and the way up, one metre each.
    across: DVec3,
    along: DVec3,
    up: DVec3,
    /// Half its size along both, in metres.
    half_m: (f32, f32),
    /// Whether it has corners, and is not an ellipse.
    has_corners: bool,
    /// Of how many corners of its edge one goes on to the next.
    step: usize,
    /// How much light it takes, 0 to 1.
    takes: f32,
}

/// The size of a thing's foot across and along in metres, how far its origin is over it, and
/// whether it has corners; `None` for what has no shade of its own.
fn foot_of(kind: StandIn, size: Vec3, ground_drop: f32) -> Option<((f32, f32), f32, bool)> {
    let wide = match kind {
        StandIn::Hole | StandIn::LowerSoil | StandIn::RockFloor => return None,
        StandIn::Head | StandIn::Bird | StandIn::Dolphin => return None,
        StandIn::Plane | StandIn::Seaplane | StandIn::Helicopter => FUSELAGE_M,
        StandIn::Jet | StandIn::HeavyHelicopter => LARGE_FUSELAGE_M,
        _ => size.x,
    };
    let is_wide = wide >= WIDE_FROM_M && size.z >= WIDE_FROM_M;
    Some(((wide, size.z), ground_drop, is_wide))
}

/// The shade under something drawn so at a place, on level ground right under it.
fn patch_of(at: &Transform, appearance: &Appearance, away_m: f64) -> Option<Patch> {
    let up = at.translation.try_normalize()?;
    let axes = [Vec3::X, Vec3::Y, Vec3::Z].map(|axis| at.rotation.rotate(axis));
    let axes = axes.map(|axis| DVec3::new(f64::from(axis.x), f64::from(axis.y), f64::from(axis.z)));
    let [right, _, back] = axes;
    let (foot, (across, along), half_m, has_corners) = match appearance {
        Appearance::Figure {
            kind,
            size,
            ground_drop,
            ..
        } => {
            let ((wide, long), drop, has_corners) = foot_of(*kind, *size, *ground_drop)?;
            let foot = at.transform_point(Vec3::new(0.0, -drop, 0.0));
            (foot, (right, back), (wide / 2.0, long / 2.0), has_corners)
        }
        // A ball stands on its lowest place however far it has rolled.
        Appearance::Primitive {
            shape: PrimitiveShape::Sphere,
            size,
            ..
        } => {
            let half = size.x.max(size.y).max(size.z) / 2.0;
            let foot = at.translation - up * f64::from(half);
            (foot, (right, back), (half, half), false)
        }
        Appearance::Primitive {
            shape: PrimitiveShape::Cuboid,
            size,
            ..
        } => {
            let sizes = size.to_array();
            let stands = (0..3).find(|side| {
                axes.get(*side)
                    .is_some_and(|axis| axis.dot(up).abs() > LEVEL_COS)
            })?;
            let of = |side: usize| {
                let side = (stands + side) % 3;
                let axis = axes.get(side).copied().unwrap_or(DVec3::X);
                (axis, sizes.get(side).copied().unwrap_or(0.0) / 2.0)
            };
            let ((_, high), (a, half_a), (b, half_b)) = (of(0), of(1), of(2));
            let foot = at.translation - up * f64::from(high);
            (foot, (a, b), (half_a, half_b), true)
        }
        _ => return None,
    };
    let level = |way: DVec3| (way - up * way.dot(up)).try_normalize();
    let along = level(along).or_else(|| level(across.cross(up)))?;
    let across = along.cross(up);
    let is_wide = 2.0 * half_m.0.min(half_m.1) >= WIDE_FROM_M;
    let near = (SEEN_WITHIN_M - away_m) / (SEEN_WITHIN_M - FAINTER_FROM_M);
    let takes = if is_wide { UNDER_WIDE } else { UNDER_FEET };
    Some(Patch {
        foot,
        across,
        along,
        up,
        half_m,
        has_corners,
        step: if is_wide || away_m < COARSE.1 {
            1
        } else {
            COARSE.0
        },
        takes: takes * near.clamp(0.0, 1.0) as f32,
    })
}

/// Where the corners of an edge are, across and along: of an ellipse, and of a box. They are the
/// same for every patch, and powers and sines take a page long.
#[derive(Debug)]
struct Edges([[(f32, f32); CORNERS]; 2]);

impl Edges {
    fn new() -> Self {
        Self([1.0, SQUARE].map(|square| {
            std::array::from_fn(|corner| {
                let (sin, cos) = (corner as f32 / CORNERS as f32 * TAU).sin_cos();
                let bent = |side: f32| side.abs().powf(square) * side.signum();
                (bent(cos), bent(sin))
            })
        }))
    }
}

impl Patch {
    /// The same on the ground there, fainter if it is lifted off it, or `None` in the air.
    fn on_ground(self, ground_m: GroundM<'_>) -> Option<Self> {
        let foot = Geodetic::from_ecef(self.foot);
        let over_m = foot.height_m - ground_m(foot)?;
        let (from_m, to_m) = LIFTED_M;
        if over_m >= to_m || over_m < -SUNK_M {
            return None;
        }
        let left = 1.0 - ((over_m - from_m) / (to_m - from_m)).clamp(0.0, 1.0);
        let down_m = if over_m > from_m { over_m } else { 0.0 };
        Some(Self {
            foot: self.foot - self.up * down_m,
            takes: self.takes * left as f32,
            ..self
        })
    }

    /// Adds it to a mesh around `eye`: dark in the middle and nothing at its edge.
    fn push(&self, mesh: &mut MeshData, eye: DVec3, edges: &Edges) {
        let [ellipse, square] = &edges.0;
        let edge = if self.has_corners { square } else { ellipse };
        let from_eye = (self.foot - eye).as_vec3();
        let up = self.up.as_vec3();
        let middle = from_eye + up * LIES_M;
        let (across, along) = (self.across.as_vec3(), self.along.as_vec3());
        let (wide_m, long_m) = self.half_m;
        let beyond_m = (2.0 * wide_m.min(long_m) * BEYOND).clamp(BEYOND_M.0, BEYOND_M.1);
        let first = mesh.positions.len() as u32;
        let mut put = |at: Vec3, takes: f32| {
            mesh.positions.push(at.to_array());
            mesh.normals.push(up.to_array());
            mesh.colors.push([0.0, 0.0, 0.0, takes]);
        };
        put(middle, self.takes);
        // How far out each ring is: as a share of the thing's half size, and in metres past it.
        let rings = [
            (DARK_WITHIN, 0.0, 1.0),
            (1.0, 0.15 * beyond_m, HALFWAY),
            (1.0, beyond_m, 0.0),
        ];
        for (share, past_m, left) in rings {
            for (right, back) in edge.iter().step_by(self.step) {
                let out = across * (right * (wide_m * share + past_m))
                    + along * (back * (long_m * share + past_m));
                put(middle + out, self.takes * left);
            }
        }
        let count = CORNERS.div_ceil(self.step) as u32;
        let at = |ring: u32, corner: u32| first + 1 + ring * count + corner % count;
        for corner in 0..count {
            let next = corner + 1;
            mesh.indices.extend([first, at(0, corner), at(0, next)]);
            for ring in 0..2 {
                let (a, b) = (at(ring, corner), at(ring, next));
                let (c, d) = (at(ring + 1, corner), at(ring + 1, next));
                mesh.indices.extend([a, c, d, a, d, b]);
            }
        }
    }
}

/// The shade under everything near the eye.
#[derive(Debug, Default)]
pub(crate) struct FootingLayer {
    edges: Option<Edges>,
    material: Option<MaterialHandle>,
    drawn: Option<(MeshHandle, InstanceHandle)>,
    count: usize,
}

impl FootingLayer {
    /// How many things have it.
    pub(crate) fn count(&self) -> usize {
        self.count
    }

    /// Draws it for what is in `snapshot` and an eye at `eye`, in Earth-centred metres.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        snapshot: &Snapshot,
        eye: DVec3,
        ground_m: GroundM<'_>,
    ) {
        let render = ports.render.as_mut();
        if let Some((mesh, instance)) = self.drawn.take() {
            let _ = render.despawn_instance(instance);
            let _ = render.destroy_mesh(mesh);
        }
        let mut mesh = MeshData::default();
        self.count = 0;
        let edges = self.edges.get_or_insert_with(Edges::new);
        for entity in &snapshot.entities {
            let away_m = entity.transform.translation.distance(eye);
            if away_m >= SEEN_WITHIN_M {
                continue;
            }
            let patch = patch_of(&entity.transform, &entity.appearance, away_m);
            if let Some(patch) = patch.and_then(|patch| patch.on_ground(ground_m)) {
                patch.push(&mut mesh, eye, edges);
                self.count += 1;
            }
        }
        if !mesh.indices.is_empty() {
            self.show(render, mesh, eye);
        }
    }

    fn show(&mut self, render: &mut dyn RenderPort, mesh: MeshData, eye: DVec3) {
        let material = match self.material {
            Some(material) => material,
            None => {
                let Ok(made) = render.create_material(shade_material(DEPTH_BIAS_FRACTION)) else {
                    return;
                };
                *self.material.insert(made)
            }
        };
        let Ok(mesh) = render.create_mesh(mesh) else {
            return;
        };
        let instance = InstanceDesc {
            casts_shadows: false,
            ..InstanceDesc::new(mesh, material, Transform::from_translation(eye))
        };
        match render.spawn_instance(instance) {
            Ok(instance) => self.drawn = Some((mesh, instance)),
            Err(_) => {
                let _ = render.destroy_mesh(mesh);
            }
        }
    }
}

/// A material that only takes light away, as much as each corner's alpha says.
pub(super) fn shade_material(depth_bias_fraction: f32) -> MaterialDesc {
    MaterialDesc {
        base_color: [0.0, 0.0, 0.0, 1.0],
        unlit: true,
        alpha_blend: true,
        depth_bias_fraction,
        ..MaterialDesc::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_math::{DQuat, hypot};

    /// A place on the equator, where up is along x.
    fn at(up_m: f64) -> Transform {
        Transform {
            translation: DVec3::new(6_378_137.0 + up_m, 0.0, 0.0),
            rotation: DQuat::from_rotation_z(-std::f64::consts::FRAC_PI_2).as_quat(),
            scale: Vec3::ONE,
        }
    }

    fn crate_of(side_m: f32) -> Appearance {
        Appearance::Primitive {
            shape: PrimitiveShape::Cuboid,
            size: Vec3::new(side_m, side_m, side_m),
            color: [1.0; 4],
        }
    }

    #[test]
    fn shade_lies_under_what_stands_and_not_under_what_is_in_the_air() {
        let ground = |_: Geodetic| Some(0.0);
        let shade = |up_m: f64| patch_of(&at(up_m), &crate_of(1.2), 5.0)?.on_ground(&ground);
        let resting = shade(0.6).unwrap();
        assert!((resting.foot.x - 6_378_137.0).abs() < 1e-3, "{resting:?}");
        assert_eq!(resting.takes, UNDER_WIDE);
        let lifted = shade(1.0).unwrap();
        assert!(lifted.takes < resting.takes && lifted.takes > 0.0);
        assert!((lifted.foot.x - 6_378_137.0).abs() < 1e-3, "{lifted:?}");
        assert!(shade(3.0).is_none());
        let unknown = |_: Geodetic| None;
        let patch = patch_of(&at(0.6), &crate_of(1.2), 5.0).unwrap();
        assert!(patch.on_ground(&unknown).is_none());
    }

    #[test]
    fn a_patch_faces_up_is_dark_in_its_middle_and_ends_in_nothing() {
        let patch = patch_of(&at(0.3), &crate_of(0.6), 5.0).unwrap();
        let mut mesh = MeshData::default();
        patch.push(&mut mesh, patch.foot, &Edges::new());
        assert_eq!(mesh.validate(), Ok(()));
        let corner = |index: u32| Vec3::from_array(mesh.positions[index as usize]);
        for [a, b, c] in mesh.indices.as_chunks::<3>().0 {
            let (a, b, c) = (corner(*a), corner(*b), corner(*c));
            assert!((b - a).cross(c - a).x > 0.0, "{a:?} {b:?} {c:?}");
        }
        assert_eq!(mesh.colors[0][3], UNDER_FEET);
        assert!(
            mesh.colors[mesh.colors.len() - CORNERS..]
                .iter()
                .all(|color| color[3] == 0.0)
        );
        let reach = mesh
            .positions
            .iter()
            .map(|at| hypot(f64::from(at[1]), f64::from(at[2])));
        assert!(reach.fold(0.0, f64::max) < 0.9);
    }

    #[test]
    fn a_ball_has_shade_however_far_it_has_rolled() {
        let ball = Appearance::Primitive {
            shape: PrimitiveShape::Sphere,
            size: Vec3::new(0.4, 0.4, 0.4),
            color: [1.0; 4],
        };
        for turn in 0..12 {
            let rolled = Transform {
                rotation: DQuat::from_rotation_z(f64::from(turn) * 0.55).as_quat(),
                ..at(0.2)
            };
            let patch = patch_of(&rolled, &ball, 5.0).unwrap();
            assert!((patch.foot.x - 6_378_137.0).abs() < 1e-3, "{patch:?}");
        }
    }

    #[test]
    fn it_fades_with_distance_and_holes_have_none() {
        let near = patch_of(&at(0.6), &crate_of(1.2), 10.0).unwrap();
        let far = patch_of(&at(0.6), &crate_of(1.2), 55.0).unwrap();
        assert!(far.takes < near.takes * 0.5);
        assert!(foot_of(StandIn::Hole, Vec3::ONE, 0.0).is_none());
        let wings = foot_of(StandIn::Plane, Vec3::new(11.0, 2.0, 8.0), 1.0).unwrap();
        assert!(wings.0.0 < 2.0);
    }
}
