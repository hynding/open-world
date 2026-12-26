//! The dust wheels and hooves throw up where the ground is dry and not paved, and the
//! spray wheels throw up from a wet road. Only what the
//! player drives or rides does it: the server says what is under that.

use super::flames::{as_one, puff};
use crate::ClientPorts;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, Transform, Vec3};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshHandle, RenderPort,
};
use ow_session::{Appearance, PlayerStatus, Snapshot, StandIn};
use ow_terrain::Ground;

/// How far a car goes from one puff of dust to the next, in metres.
const EVERY_M: f64 = 0.9;
/// It throws up none slower than this and the most from this on, in metres per
/// second.
const FROM_M_S: (f32, f32) = (2.5, 14.0);
/// How wet the ground is when there is no dust any more, 0 to 1.
const WET_FROM: f64 = 0.25;
/// How long a puff is seen, in seconds, and how large it is at first and in the end,
/// in metres.
const LASTS_S: f32 = 2.4;
const PUFF_M: (f32, f32) = (0.45, 1.9);
/// How fast it rises, in metres per second, and the share of the wind's speed it
/// goes with.
const RISES_M_S: f32 = 0.45;
const DRIFTS_SHARE: f32 = 0.6;
/// How far the middle of a puff is over the ground at least, as a share of its size, so
/// that the ground does not cut it in two.
const OVER_GROUND: f32 = 0.4;
/// How much of what is behind the middle of a fresh puff it hides.
const HIDES: f32 = 0.5;
/// The most puffs there are at once.
const MOST: usize = 130;
/// How far beside and behind the middle of a car its rear wheels are, as shares of
/// its width and its length.
const WHEEL_ASIDE: f32 = 0.42;
const WHEEL_BEHIND: f32 = 0.34;
/// Which sides dust rises on: behind both rear wheels of a car, and the one of a
/// motorcycle or a bicycle.
const TWO_TRAILS: [f32; 2] = [-1.0, 1.0];
const ONE_TRAIL: [f32; 1] = [0.0];
/// A car that went further than this since the last frame was put somewhere else, in
/// metres.
const PUT_ELSEWHERE_M: f64 = 8.0;
/// The dust of earth and of sand, as linear red, green and blue.
const EARTH: [f32; 3] = [0.42, 0.32, 0.21];
const SAND: [f32; 3] = [0.6, 0.51, 0.36];
/// The colour of spray, how wet a road is before wheels throw any up, 0 to 1, how fast
/// they go when they begin to and when they throw up the most, in metres per second, and
/// how much of it there is at most, against dust.
const SPRAY: [f32; 3] = [0.6, 0.63, 0.66];
const SPRAY_WET_FROM: f64 = 0.45;
const SPRAY_FROM_M_S: (f32, f32) = (6.0, 24.0);
const SPRAY_SHARE: f32 = 0.7;

/// One puff.
#[derive(Debug, Clone, Copy)]
struct Puff {
    at: DVec3,
    age_s: f32,
    color: [f32; 3],
    /// How much it hides, against the most.
    thick: f32,
    /// What its ragged edge is made from.
    seed: u64,
}

/// The dust there is.
#[derive(Debug, Default)]
pub(crate) struct DustLayer {
    puffs: Vec<Puff>,
    /// Where the car was, and how far it has gone since the last puff, in metres.
    was: Option<DVec3>,
    gone_m: f64,
    thrown: u64,
    drawn: Option<(MeshHandle, InstanceHandle)>,
    material: Option<MaterialHandle>,
}

/// How thick the dust or the spray is behind a car, 0 to 1, and its colour, if there is
/// any.
fn thrown_up(status: &PlayerStatus) -> Option<(f32, [f32; 3])> {
    let color = match status.ground {
        Ground::Paved => {
            let (from, to) = SPRAY_FROM_M_S;
            let fast = ((status.speed_m_s.abs() - from) / (to - from)).clamp(0.0, 1.0);
            let wet = (status.weather.wetness - SPRAY_WET_FROM) / (1.0 - SPRAY_WET_FROM);
            let thick = SPRAY_SHARE * fast.sqrt() * wet.clamp(0.0, 1.0) as f32;
            return (thick > 0.0).then_some((thick, SPRAY));
        }
        Ground::Earth => EARTH,
        Ground::Sand => SAND,
    };
    let (from, to) = FROM_M_S;
    let fast = ((status.speed_m_s.abs() - from) / (to - from)).clamp(0.0, 1.0);
    let dry = (1.0 - status.weather.wetness / WET_FROM).clamp(0.0, 1.0) as f32;
    (fast * dry > 0.0).then_some(((0.35 + 0.65 * fast) * dry, color))
}

impl DustLayer {
    /// Throws dust up behind the car the player drives, if it does.
    fn throw(&mut self, status: Option<&PlayerStatus>, snapshot: &Snapshot) {
        let car = status.and_then(|status| {
            let entity = snapshot
                .entities
                .iter()
                .find(|entity| Some(entity.id) == status.follow)?;
            match entity.appearance {
                Appearance::Figure {
                    kind: StandIn::Car,
                    size,
                    ..
                } => Some((status, entity.transform, size, &TWO_TRAILS[..])),
                Appearance::Figure {
                    kind: StandIn::Bike | StandIn::Horse,
                    size,
                    ..
                } => Some((status, entity.transform, size, &ONE_TRAIL[..])),
                _ => None,
            }
        });
        let Some((status, transform, size, sides)) = car else {
            self.was = None;
            return;
        };
        let now = transform.translation;
        let was = self.was.replace(now).unwrap_or(now);
        let went_m = was.distance(now);
        if went_m > PUT_ELSEWHERE_M {
            return;
        }
        let Some((thick, color)) = thrown_up(status) else {
            return;
        };
        self.gone_m += went_m;
        while self.gone_m >= EVERY_M {
            self.gone_m -= EVERY_M;
            // Along the way the car came since the last frame, not all in one place.
            let back = (was - now) * (self.gone_m / went_m.max(f64::MIN_POSITIVE)).min(1.0);
            for side in sides {
                self.thrown += 1;
                let wheel = Vec3::new(
                    size.x * WHEEL_ASIDE * side,
                    size.y * -0.4,
                    size.z * WHEEL_BEHIND,
                );
                self.puffs.push(Puff {
                    at: transform.transform_point(wheel) + back,
                    age_s: 0.0,
                    color,
                    thick,
                    seed: self.thrown,
                });
            }
        }
        let over = self.puffs.len().saturating_sub(MOST);
        self.puffs.drain(..over);
    }

    fn erase(&mut self, render: &mut dyn RenderPort) {
        if let Some((mesh, instance)) = self.drawn.take() {
            let _ = render.despawn_instance(instance);
            let _ = render.destroy_mesh(mesh);
        }
    }

    /// Shows the dust as `eye` sees it, `dt` seconds after the last time. `lit` is how
    /// light it is as a share of by day.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        (status, snapshot): (Option<&PlayerStatus>, &Snapshot),
        eye: DVec3,
        dt: f64,
        lit: f32,
    ) {
        self.throw(status, snapshot);
        let render = ports.render.as_mut();
        self.erase(render);
        let seconds = dt.clamp(0.0, 1.0) as f32;
        self.puffs.retain_mut(|puff| {
            puff.age_s += seconds;
            puff.age_s < LASTS_S
        });
        let Some(first) = self.puffs.first() else {
            return;
        };
        let frame = LocalFrame::at(Geodetic::from_ecef(first.at));
        let wind = status.map_or(Vec3::ZERO, |status| {
            Vec3::new(
                status.weather.wind_east_m_s as f32,
                0.0,
                -status.weather.wind_north_m_s as f32,
            )
        });
        let from = frame.to_local(eye).as_vec3();
        let pieces = self
            .puffs
            .iter()
            .map(|dust| {
                let share = dust.age_s / LASTS_S;
                let mut rng = SeededRng::new(dust.seed);
                let mut rough = || rng.next_f64() as f32;
                let size = PUFF_M.0 + (PUFF_M.1 - PUFF_M.0) * share.sqrt();
                let foot = frame.to_local(dust.at).as_vec3();
                let at = foot
                    + Vec3::Y * (RISES_M_S * dust.age_s).max(size * OVER_GROUND)
                    + wind * (DRIFTS_SHARE * dust.age_s);
                let hides = HIDES * dust.thick * (1.0 - share) * (share * 30.0).min(1.0);
                let [red, green, blue] = dust.color.map(|part| part * lit);
                let mut piece = puff(at, from, size, [red, green, blue, hides], &mut rough);
                // Its edge, where it has thinned out, ends on the ground and not in it.
                for [_, up, _] in &mut piece.1.positions {
                    *up = up.max(foot.y);
                }
                piece
            })
            .collect();
        let material = match self.material {
            Some(material) => material,
            None => {
                let Ok(material) = render.create_material(MaterialDesc {
                    base_color: [1.0; 4],
                    unlit: true,
                    double_sided: true,
                    alpha_blend: true,
                    ..MaterialDesc::default()
                }) else {
                    return;
                };
                self.material = Some(material);
                material
            }
        };
        let Ok(mesh) = render.create_mesh(as_one(pieces)) else {
            return;
        };
        let at =
            Transform::from_translation(frame.origin).with_rotation(frame.orientation().as_quat());
        let mut instance = InstanceDesc::new(mesh, material, at);
        instance.casts_shadows = false;
        match render.spawn_instance(instance) {
            Ok(instance) => self.drawn = Some((mesh, instance)),
            Err(_) => {
                let _ = render.destroy_mesh(mesh);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_session::{Dents, NetId, PlayerActivity, ReplicatedEntity};

    /// How much dust there is after driving a while on some ground.
    fn dust_after(ground: Ground, wetness: f64) -> usize {
        let mut ports = ClientPorts::null();
        let mut layer = DustLayer::default();
        let mut status = PlayerStatus {
            follow: Some(NetId(4)),
            activity: PlayerActivity::Driving,
            speed_m_s: 12.0,
            ground,
            ..PlayerStatus::default()
        };
        status.weather.wetness = wetness;
        let frame = LocalFrame::at(Geodetic::from_degrees(34.0, -118.5, 5.0));
        for step in 0..60_u32 {
            let at = frame.to_world(DVec3::new(0.0, 0.0, -0.2 * f64::from(step)));
            let snapshot = Snapshot {
                tick: step.into(),
                entities: vec![ReplicatedEntity {
                    id: NetId(4),
                    transform: Transform::from_translation(at)
                        .with_rotation(frame.orientation().as_quat()),
                    appearance: Appearance::Figure {
                        kind: StandIn::Car,
                        size: Vec3::new(1.8, 1.4, 4.4),
                        color: [0.5; 4],
                        ground_drop: 0.0,
                        dents: Dents::NONE,
                    },
                }],
            };
            layer.update(
                &mut ports,
                (Some(&status), &snapshot),
                frame.origin,
                1.0 / 60.0,
                1.0,
            );
        }
        assert_eq!(layer.drawn.is_some(), !layer.puffs.is_empty());
        layer.puffs.len()
    }

    #[test]
    fn dust_flies_on_dry_ground_and_on_no_other() {
        assert!((20..=30).contains(&dust_after(Ground::Earth, 0.0)));
        assert!(dust_after(Ground::Sand, 0.0) > 0);
        assert_eq!(dust_after(Ground::Paved, 0.0), 0);
        assert_eq!(dust_after(Ground::Earth, 0.8), 0);
    }

    #[test]
    fn wheels_throw_up_spray_from_a_wet_road() {
        assert!(dust_after(Ground::Paved, 0.9) > 0);
        assert_eq!(dust_after(Ground::Paved, 0.3), 0);
    }
}
