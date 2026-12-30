//! The breath of whales: a cloud of drops that shoots up as one comes to the
//! surface, spreads and falls. Nothing of it is sent: it follows from where the
//! whales are.

use crate::ClientPorts;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, Transform, Vec3};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderPort,
};
use ow_session::{Appearance, NetId, Snapshot, StandIn};
use std::collections::BTreeMap;

/// How far from the eye a whale's breath is drawn, in metres.
const SEEN_WITHIN_M: f64 = 700.0;
/// How far a whale's back is out of the water when it breathes, in metres.
const BREATHES_AT_M: f64 = 0.25;
/// How long a breath hangs in the air, in seconds.
const LASTS_S: f32 = 3.2;
/// How long the whale blows for, in seconds.
const BLOWS_S: f32 = 0.7;
/// How many drops a breath is drawn with.
const DROPS: usize = 150;
/// How fast the drops go up, in metres per second, and out against that.
const UP_M_S: (f32, f32) = (5.0, 9.5);
const OUT_SHARE: f32 = 0.17;
/// How fast mist loses its way and how fast it then falls, per second and in
/// metres per second.
const SLOWS_PER_S: f32 = 2.2;
const FALLS_M_S: f32 = 0.9;
/// How large a drop is drawn, from its middle, in metres: small as it leaves
/// and larger as it spreads.
const DROP_M: (f32, f32) = (0.05, 0.16);
/// How far ahead of its middle a whale's blowholes are, against its length.
const BLOWHOLE_SHARE: f32 = 0.34;
/// The colour of mist, as linear red, green, blue and alpha.
const MIST: [f32; 4] = [0.9, 0.93, 0.95, 1.0];

/// A drop of a breath.
#[derive(Debug, Clone, Copy)]
struct Drop {
    /// How it leaves, in metres per second in the whale's frame, and when, in
    /// seconds after the first.
    leaves: Vec3,
    after_s: f32,
    /// How large it gets, against the rest.
    size: f32,
}

/// A breath.
#[derive(Debug)]
struct Breath {
    frame: LocalFrame,
    drops: Vec<Drop>,
    age_s: f32,
    drawn: Option<(MeshHandle, InstanceHandle)>,
}

/// The breaths there are.
#[derive(Debug, Default)]
pub(crate) struct SpoutLayer {
    /// The whales near by, and whether each was up when it was last seen.
    whales: BTreeMap<NetId, bool>,
    breaths: Vec<Breath>,
    material: Option<MaterialHandle>,
    breathed: u64,
}

impl Breath {
    fn new(at: DVec3, seed: u64) -> Self {
        let mut rng = SeededRng::new(seed);
        let drops = (0..DROPS)
            .map(|_| {
                let mut share = || rng.next_f64() as f32;
                let up = UP_M_S.0 + (UP_M_S.1 - UP_M_S.0) * share();
                let turn = share() * std::f32::consts::TAU;
                // Two blowholes, so the breath parts to both sides.
                let side = if share() < 0.5 { -0.6 } else { 0.6 };
                let out = up * OUT_SHARE * share();
                Drop {
                    leaves: Vec3::new(turn.cos() * out + side, up, turn.sin() * out),
                    after_s: share() * BLOWS_S,
                    size: 0.6 + 0.8 * share(),
                }
            })
            .collect();
        Self {
            frame: LocalFrame::at(Geodetic::from_ecef(at)),
            drops,
            age_s: 0.0,
            drawn: None,
        }
    }

    /// The drops as they are now, round the place the breath left, in metres
    /// east, up and south.
    fn mesh(&self) -> MeshData {
        let mut mesh = MeshData::default();
        for drop in &self.drops {
            let age = self.age_s - drop.after_s;
            let left = 1.0 - age / (LASTS_S - BLOWS_S);
            if age <= 0.0 || left <= 0.0 {
                continue;
            }
            let went = (1.0 - (-SLOWS_PER_S * age).exp()) / SLOWS_PER_S;
            let at = drop.leaves * went - Vec3::Y * (FALLS_M_S * (age - went));
            let grown = DROP_M.0 + (DROP_M.1 - DROP_M.0) * (age * 1.5).min(1.0);
            push_drop(&mut mesh, at, grown * drop.size * left.sqrt());
        }
        mesh
    }

    fn erase(&mut self, render: &mut dyn RenderPort) {
        if let Some((mesh, instance)) = self.drawn.take() {
            let _ = render.despawn_instance(instance);
            let _ = render.destroy_mesh(mesh);
        }
    }
}

/// Adds a drop with four sides round `at`, `radius_m` metres from its middle.
fn push_drop(mesh: &mut MeshData, at: Vec3, radius_m: f32) {
    const CORNERS: [Vec3; 4] = [
        Vec3::new(1.0, 1.0, 1.0),
        Vec3::new(-1.0, -1.0, 1.0),
        Vec3::new(-1.0, 1.0, -1.0),
        Vec3::new(1.0, -1.0, -1.0),
    ];
    let first = mesh.positions.len() as u32;
    for corner in CORNERS {
        mesh.positions.push((at + corner * radius_m).to_array());
        // Mist is lit from every side alike.
        mesh.normals.push([0.0, 1.0, 0.0]);
    }
    for face in [[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]] {
        mesh.indices.extend(face.map(|corner| first + corner));
    }
}

/// Whether something `size` large that stands at `at`, in Earth-centred
/// metres, has its back out of the sea.
fn is_up(at: DVec3, size: Vec3) -> bool {
    Geodetic::from_ecef(at).height_m + f64::from(size.y) > BREATHES_AT_M
}

impl SpoutLayer {
    /// Shows the breath of the whales of `snapshot` near `eye`, `dt` seconds after
    /// the last time.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        snapshot: &Snapshot,
        eye: DVec3,
        dt: f64,
    ) {
        let mut seen = BTreeMap::new();
        for entity in &snapshot.entities {
            let Appearance::Figure {
                kind: StandIn::Whale,
                size,
                ..
            } = entity.appearance
            else {
                continue;
            };
            let at = entity.transform;
            if at.translation.distance(eye) > SEEN_WITHIN_M {
                continue;
            }
            let up = is_up(at.translation, size);
            if up && self.whales.get(&entity.id) == Some(&false) {
                self.breathed += 1;
                let hole = Vec3::new(0.0, size.y, -size.z * BLOWHOLE_SHARE);
                let hole = at.transform_point(hole);
                self.breaths
                    .push(Breath::new(hole, entity.id.0 ^ (self.breathed << 32)));
            }
            seen.insert(entity.id, up);
        }
        self.whales = seen;
        if self.breaths.is_empty() {
            return;
        }
        let render = ports.render.as_mut();
        for breath in &mut self.breaths {
            breath.erase(render);
            breath.age_s += dt.max(0.0) as f32;
        }
        self.breaths.retain(|breath| breath.age_s < LASTS_S);
        for breath in &mut self.breaths {
            let mesh = breath.mesh();
            if mesh.indices.is_empty() {
                continue;
            }
            let material = match self.material {
                Some(material) => material,
                None => {
                    let Ok(material) = render.create_material(MaterialDesc {
                        base_color: MIST,
                        roughness: 1.0,
                        double_sided: true,
                        ..MaterialDesc::default()
                    }) else {
                        return;
                    };
                    self.material = Some(material);
                    material
                }
            };
            let Ok(mesh) = render.create_mesh(mesh) else {
                continue;
            };
            let at = Transform::from_translation(breath.frame.origin)
                .with_rotation(breath.frame.orientation().as_quat());
            let mut instance = InstanceDesc::new(mesh, material, at);
            instance.casts_shadows = false;
            match render.spawn_instance(instance) {
                Ok(instance) => breath.drawn = Some((mesh, instance)),
                Err(_) => {
                    let _ = render.destroy_mesh(mesh);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_session::ReplicatedEntity;

    #[test]
    fn a_whale_breathes_once_each_time_it_comes_up() {
        let mut ports = ClientPorts::null();
        let mut layer = SpoutLayer::default();
        let mut shows = |layer: &mut SpoutLayer, height_m: f64| {
            let place = Geodetic::from_degrees(34.0, -118.52, height_m);
            let frame = LocalFrame::at(place);
            let snapshot = Snapshot {
                tick: 1,
                entities: vec![ReplicatedEntity {
                    id: NetId(9),
                    transform: Transform::from_translation(frame.origin)
                        .with_rotation(frame.orientation().as_quat()),
                    appearance: Appearance::Figure {
                        kind: StandIn::Whale,
                        size: Vec3::new(5.0, 2.6, 12.5),
                        color: [0.2; 4],
                        ground_drop: 0.0,
                        dents: ow_session::Dents::NONE,
                    },
                    guise: None,
                }],
            };
            layer.update(&mut ports, &snapshot, frame.origin, 0.1);
        };
        shows(&mut layer, -5.0);
        assert!(layer.breaths.is_empty());
        for _ in 0..12 {
            shows(&mut layer, -1.9);
        }
        assert_eq!(layer.breaths.len(), 1);
        let breath = &layer.breaths[0];
        assert!(breath.drawn.is_some());
        let tall = breath
            .mesh()
            .positions
            .iter()
            .map(|at| at[1])
            .fold(0.0, f32::max);
        assert!((2.0..5.0).contains(&tall), "{tall} m tall");
        for _ in 0..40 {
            shows(&mut layer, -1.9);
        }
        assert!(layer.breaths.is_empty(), "it hangs there for ever");
        shows(&mut layer, -5.0);
        shows(&mut layer, -1.9);
        assert_eq!(layer.breaths.len(), 1);
    }
}
