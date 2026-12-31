//! What is drawn of the things nobody planned beside their figures: the bees that fly about a
//! swarm, and the smoke of an aeroplane whose engine has quit. The holes in the roads come
//! from here as well, for what is drawn of the ground to be open there.

use super::flames::across;
use super::ribbons::{Puff, push_ribbon};
use crate::ClientPorts;
use crate::opening::Opening;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Transform, Vec3};
use ow_port_render::{
    InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderPort,
};
use ow_session::{Appearance, NetId, Snapshot, StandIn};
use ow_wildlife::{BEES_SHOWN, bee};
use std::collections::{BTreeMap, VecDeque};

/// How far off bees are drawn, in metres.
const BEES_WITHIN_M: f64 = 70.0;
/// How far they fly from the middle of a swarm that rests, one that is restless and one that
/// is after somebody, in metres.
const OUT_M: [f64; 3] = [0.55, 1.0, 0.95];
/// How large a bee is from its middle, in metres, and at the least as a share of how far off
/// it is: a smaller one would only flicker.
const BEE_M: f32 = 0.009;
const BEE_SHARE: f32 = 0.0011;
const BEE: [f32; 4] = [0.035, 0.018, 0.004, 1.0];
/// How far off smoke is drawn, in metres.
const SMOKE_WITHIN_M: f64 = 4_000.0;
/// How often smoke is let out, in seconds, how long it is seen, how wide it is at first, in
/// metres, how much wider it gets each second, and how fast it goes up, in metres per second.
const PUFFS_EVERY_S: f64 = 0.3;
const PUFFS_FOR_S: f64 = 15.0;
const SMOKE_M: f32 = 0.9;
const SMOKE_WIDENS_M_S: f32 = 0.32;
const SMOKE_UP_M_S: f64 = 0.9;
/// How much of what is behind it fresh smoke hides, and how dark it is.
const SMOKE_HIDES: f32 = 0.72;
const SMOKE_DARK: f32 = 0.16;
/// Where the engine is, in metres up and ahead of the middle of the aeroplane, as shares of
/// its height and its length.
const ENGINE: (f32, f32) = (0.12, 0.42);

/// Where smoke was let out, and when.
type Trail = VecDeque<(f64, DVec3)>;

/// What there is to be seen of all that.
#[derive(Debug, Default)]
pub(super) struct SurpriseLayer {
    trails: BTreeMap<NetId, Trail>,
    /// The holes by the figures they come from: a hole stays as it first was.
    holes: BTreeMap<NetId, Opening>,
    drawn: Option<(MeshHandle, InstanceHandle)>,
    material: Option<MaterialHandle>,
    /// How many bees are drawn.
    bees: usize,
}

impl SurpriseLayer {
    /// How many bees are drawn.
    pub(super) fn bees(&self) -> usize {
        self.bees
    }

    /// The holes there are in the ground, by the figures of them.
    pub(super) fn openings(&mut self, snapshot: &Snapshot) -> Vec<Opening> {
        let figures = snapshot
            .entities
            .iter()
            .filter_map(|entity| match entity.appearance {
                Appearance::Figure {
                    kind: StandIn::Sinkhole,
                    size,
                    ..
                } => Some((entity.id, entity.transform, size)),
                _ => None,
            });
        let mut holes = BTreeMap::new();
        for (id, at, size) in figures {
            let known = self.holes.remove(&id);
            holes.insert(id, known.unwrap_or_else(|| Opening::new(at, size)));
        }
        self.holes = holes;
        self.holes.values().cloned().collect()
    }

    /// Draws the bees and the smoke as they are `seconds` into the time everybody shares, in a
    /// wind in metres per second east and north, with light of a colour on them.
    pub(super) fn update(
        &mut self,
        ports: &mut ClientPorts,
        snapshot: &Snapshot,
        eye: DVec3,
        (seconds, wind): (f64, (f64, f64)),
        light: [f32; 3],
    ) {
        let render = ports.render.as_mut();
        if let Some((mesh, instance)) = self.drawn.take() {
            let _ = render.despawn_instance(instance);
            let _ = render.destroy_mesh(mesh);
        }
        let frame = LocalFrame::at(Geodetic::from_ecef(eye));
        let mut mesh = MeshData::default();
        self.bees = 0;
        let mut seen: BTreeMap<NetId, Trail> = BTreeMap::new();
        for entity in &snapshot.entities {
            let Appearance::Figure { kind, size, .. } = entity.appearance else {
                continue;
            };
            let at = entity.transform.translation;
            let away_m = at.distance(eye);
            let out_m = match kind {
                StandIn::Bees => OUT_M[0],
                StandIn::BeesRestless => OUT_M[1],
                StandIn::BeesRoused => OUT_M[2],
                StandIn::TroubledPlane if away_m < SMOKE_WITHIN_M => {
                    let trail = self.trails.remove(&entity.id).unwrap_or_default();
                    let engine = Vec3::new(0.0, size.y * ENGINE.0, -size.z * ENGINE.1);
                    let engine = at + entity.transform.rotation.rotate(engine).as_dvec3();
                    seen.insert(entity.id, let_out(trail, engine, seconds));
                    continue;
                }
                _ => continue,
            };
            if away_m < BEES_WITHIN_M {
                let middle = frame.to_local(at).as_vec3();
                push_bees(&mut mesh, middle, seconds, out_m);
                self.bees += BEES_SHOWN as usize;
            }
        }
        self.trails = seen;
        let dark = light.map(|part| part * SMOKE_DARK);
        for trail in self.trails.values() {
            let puffs: Vec<Puff> = trail
                .iter()
                .rev()
                .map(|(when_s, from)| {
                    let old_s = (seconds - when_s).max(0.0);
                    let rises = SMOKE_UP_M_S * old_s;
                    let drift = DVec3::new(wind.0 * old_s, rises, -wind.1 * old_s);
                    let age = (old_s / PUFFS_FOR_S).min(1.0) as f32;
                    Puff {
                        at: (frame.to_local(*from) + drift).as_vec3(),
                        half_m: (SMOKE_M + SMOKE_WIDENS_M_S * old_s as f32) * 0.5,
                        hides: SMOKE_HIDES * (1.0 - age).powf(1.2),
                    }
                })
                .collect();
            push_ribbon(&mut mesh, &puffs, Vec3::ZERO, dark);
        }
        if mesh.indices.is_empty() {
            return;
        }
        let Some(material) = self.made(render) else {
            return;
        };
        mesh.normals = vec![[0.0, 1.0, 0.0]; mesh.positions.len()];
        let at =
            Transform::from_translation(frame.origin).with_rotation(frame.orientation().as_quat());
        self.drawn = super::ribbons::draw(render, mesh, material, at);
    }

    fn made(&mut self, render: &mut dyn RenderPort) -> Option<MaterialHandle> {
        if self.material.is_none() {
            self.material = render
                .create_material(MaterialDesc {
                    base_color: [1.0; 4],
                    unlit: true,
                    double_sided: true,
                    alpha_blend: true,
                    ..MaterialDesc::default()
                })
                .ok();
        }
        self.material
    }
}

/// The trail of an engine that smokes at a place, a little later.
fn let_out(mut trail: Trail, engine: DVec3, seconds: f64) -> Trail {
    // Whoever looks at a kept moment goes back in time.
    if trail.back().is_some_and(|(last_s, _)| *last_s > seconds) {
        trail.clear();
    }
    let is_due = trail
        .back()
        .is_none_or(|(last_s, _)| seconds - last_s >= PUFFS_EVERY_S);
    if is_due {
        trail.push_back((seconds, engine));
    }
    while trail
        .front()
        .is_some_and(|(first_s, _)| seconds - first_s > PUFFS_FOR_S)
    {
        trail.pop_front();
    }
    trail
}

/// Adds the bees that fly about a place, as they are seen from the middle.
fn push_bees(mesh: &mut MeshData, middle: Vec3, seconds: f64, out_m: f64) {
    for number in 0..BEES_SHOWN {
        let [right, up, back] = bee(number, seconds, out_m).map(|part| part as f32);
        let at = middle + Vec3::new(right, up, back);
        let (across, over) = across(at, Vec3::ZERO);
        let size_m = BEE_M.max(at.length() * BEE_SHARE);
        let first = mesh.positions.len() as u32;
        for (side, height) in [(-1.3, 0.0), (0.0, -0.8), (1.3, 0.0), (0.0, 0.8)] {
            let corner = at + (across * side + over * height) * size_m;
            mesh.positions.push(corner.to_array());
            mesh.colors.push(BEE);
        }
        mesh.indices
            .extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_session::{Dents, ReplicatedEntity};

    fn figure(id: u64, kind: StandIn, at: DVec3, size: Vec3) -> ReplicatedEntity {
        ReplicatedEntity {
            id: NetId(id),
            transform: Transform::from_translation(at),
            appearance: Appearance::Figure {
                kind,
                size,
                color: [0.5; 4],
                ground_drop: 0.0,
                dents: Dents::NONE,
            },
            guise: None,
        }
    }

    #[test]
    fn bees_and_smoke_are_drawn_while_there_and_holes_are_known() {
        let mut ports = ClientPorts::null();
        let mut layer = SurpriseLayer::default();
        let eye = Geodetic::from_degrees(34.01, -118.5, 10.0).to_ecef();
        let mut snapshot = Snapshot {
            tick: 1,
            entities: vec![
                figure(1, StandIn::Bees, eye + DVec3::X * 6.0, Vec3::splat(0.4)),
                figure(2, StandIn::Sinkhole, eye, Vec3::new(5.0, 2.2, 5.0)),
            ],
        };
        for step in 0..100_u32 {
            let along = DVec3::X * f64::from(step) * 3.0;
            snapshot.entities.truncate(2);
            let size = Vec3::new(11.0, 2.6, 8.0);
            snapshot
                .entities
                .push(figure(3, StandIn::TroubledPlane, eye + along, size));
            let now = (f64::from(step) * 0.1, (3.0, 1.0));
            layer.update(&mut ports, &snapshot, eye, now, [1.0; 3]);
            assert_eq!(layer.openings(&snapshot).len(), 1);
        }
        assert_eq!(layer.bees(), BEES_SHOWN as usize);
        assert!(layer.trails.values().all(|trail| trail.len() > 25));
        assert_eq!(ports.render.stats().instances, 1);
        snapshot.entities.clear();
        layer.update(&mut ports, &snapshot, eye, (12.0, (0.0, 0.0)), [1.0; 3]);
        assert!(layer.openings(&snapshot).is_empty());
        assert_eq!(ports.render.stats().instances, 0);
    }
}
