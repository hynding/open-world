//! The dust wheels and hooves throw up where the ground is dry and not paved, and the
//! spray wheels throw up from a wet road. Only what the
//! player drives or rides does it: the server says what is under that. A wall that comes
//! down, and a building all the more, leaves a cloud of plaster and brick dust.

use super::flames::{as_one, puff};
use crate::ClientPorts;
use ow_destruction::Material;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, Transform, Vec3};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshHandle, RenderPort,
};
use ow_session::{Appearance, PlayerStatus, Snapshot, StandIn};
use ow_sound::{Noise, NoiseKind};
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

/// The dust of plaster, brick and mortar.
const PLASTER: [f32; 3] = [0.5, 0.46, 0.4];
/// How hard what is made of masonry and of timber has to come down to leave a cloud, in
/// joules: what is cut from a tree or knocked off a fence leaves none.
const CLOUD_FROM_J: (f32, f32) = (2.0e3, 9.0e5);
/// How far a cloud reaches from its middle for each cube root of a joule, and the least and
/// the most, in metres.
const CLOUD_M_J: f32 = 0.055;
const CLOUD_M: (f32, f32) = (1.0, 15.0);
/// What comes down harder than makes such a cloud is a large building: its cloud reaches so far
/// for each cube root of a joule, up to so many metres, and wells up while it falls, for so many
/// seconds for each metre more.
const LARGE_CLOUD_M_J: f32 = 0.035;
const LARGE_CLOUD_MOST_M: f32 = 34.0;
const WELLS_UP_S_M: f32 = 0.15;
/// How far from its middle the puffs of a cloud are at first at most, as a share of how far it
/// reaches, and at least when it is that of a large building, which hides what is within it.
const CLOUD_OUT_SHARE: f32 = 0.7;
const LARGE_CLOUD_OUT_SHARE: f32 = 0.4;
/// Every other puff of such a cloud rolls out along the ground: how large those are in the end
/// and how far they go, as shares of how far the cloud reaches.
const ROLLS_SIZE_SHARE: (f32, f32) = (0.16, 0.3);
const ROLLS_OUT_SHARE: f32 = 0.85;
/// How many puffs one is made of: so many for each metre it reaches, and the most.
const CLOUD_PUFFS_M: f32 = 5.0;
const MOST_CLOUD_PUFFS: usize = 64;
/// How large its puffs are in the end, as a share of how far it reaches, how long they are
/// seen, in seconds, with more for each metre, and how much they hide.
const CLOUD_PUFF_SHARE: (f32, f32) = (0.3, 0.6);
const CLOUD_LASTS_S: (f32, f32) = (3.0, 0.45);
const CLOUD_THICK: f32 = 1.5;
/// The most puffs of clouds there are at once.
const MOST_IN_CLOUDS: usize = 150;

/// One puff.
#[derive(Debug, Clone, Copy)]
struct Puff {
    at: DVec3,
    age_s: f32,
    color: [f32; 3],
    /// How much it hides, against the most.
    thick: f32,
    /// How long it is seen, in seconds, and how large it is at first and in the end, in
    /// metres.
    lasts_s: f32,
    size_m: (f32, f32),
    /// How it is thrown, in metres per second in the world's axes; it soon comes to rest.
    thrown_m_s: Vec3,
    /// What its ragged edge is made from.
    seed: u64,
}

/// The dust there is.
#[derive(Debug, Default)]
pub(crate) struct DustLayer {
    puffs: Vec<Puff>,
    /// Those of what has come down.
    clouds: Vec<Puff>,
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
                    lasts_s: LASTS_S,
                    size_m: PUFF_M,
                    thrown_m_s: Vec3::ZERO,
                    seed: self.thrown,
                });
            }
        }
        let over = self.puffs.len().saturating_sub(MOST);
        self.puffs.drain(..over);
    }

    /// Leaves clouds where walls have come down.
    pub(crate) fn comes_down(&mut self, noises: &[Noise]) {
        for noise in noises {
            let from_j = match noise.kind {
                NoiseKind::Broke(Material::Masonry | Material::Concrete) => CLOUD_FROM_J.0,
                NoiseKind::Broke(Material::Wood) => CLOUD_FROM_J.1,
                _ => continue,
            };
            if noise.energy_j < from_j {
                continue;
            }
            let energy = noise.energy_j.cbrt();
            let reach_m = (CLOUD_M_J * energy)
                .clamp(CLOUD_M.0, CLOUD_M.1)
                .max((LARGE_CLOUD_M_J * energy).min(LARGE_CLOUD_MOST_M));
            let wells_up_s = (reach_m - CLOUD_M.1).max(0.0) * WELLS_UP_S_M;
            let count = ((reach_m * CLOUD_PUFFS_M) as usize).min(MOST_CLOUD_PUFFS);
            let out_share = if wells_up_s > 0.0 {
                LARGE_CLOUD_OUT_SHARE
            } else {
                0.0
            };
            let frame = LocalFrame::at_ecef(noise.at);
            for number in 0..count {
                let rolls = wells_up_s > 0.0 && number % 2 == 0;
                self.thrown += 1;
                let mut rng = SeededRng::new(self.thrown ^ noise.at.x.to_bits());
                let mut within =
                    |least: f32, most: f32| rng.range(f64::from(least), f64::from(most)) as f32;
                let (sin, cos) = within(0.0, std::f32::consts::TAU).sin_cos();
                let out = within(out_share, CLOUD_OUT_SHARE) * reach_m;
                let up = if rolls {
                    0.0
                } else {
                    within(0.0, 0.35) * reach_m
                };
                let lasts_s = CLOUD_LASTS_S.0 + CLOUD_LASTS_S.1 * reach_m;
                let (least, most) = if rolls {
                    ROLLS_SIZE_SHARE
                } else {
                    CLOUD_PUFF_SHARE
                };
                let size_m = within(least, most) * reach_m;
                let way = if rolls {
                    Vec3::new(cos, 0.0, sin) * (reach_m * within(0.2, ROLLS_OUT_SHARE))
                } else {
                    Vec3::new(cos, within(0.0, 0.3), sin) * (reach_m * 0.5)
                };
                // Nothing is seen of one before its time.
                let age_s = -within(0.0, 1.0) * wells_up_s;
                self.clouds.push(Puff {
                    at: frame.to_world(Vec3::new(cos * out, up, sin * out).as_dvec3()),
                    age_s,
                    color: PLASTER,
                    thick: CLOUD_THICK,
                    lasts_s: lasts_s * within(0.6, 1.0),
                    size_m: (size_m * 0.5, size_m),
                    thrown_m_s: frame.direction_to_world(way.as_dvec3()).as_vec3(),
                    seed: self.thrown,
                });
            }
        }
        let over = self.clouds.len().saturating_sub(MOST_IN_CLOUDS);
        self.clouds.drain(..over);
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
        for puffs in [&mut self.puffs, &mut self.clouds] {
            puffs.retain_mut(|puff| {
                puff.age_s += seconds;
                puff.age_s < puff.lasts_s
            });
        }
        let Some(first) = self.clouds.first().or(self.puffs.first()) else {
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
            .chain(&self.clouds)
            .filter(|dust| dust.age_s >= 0.0)
            .map(|dust| {
                let share = dust.age_s / dust.lasts_s;
                let mut rng = SeededRng::new(dust.seed);
                let mut rough = || rng.next_f64() as f32;
                let size = dust.size_m.0 + (dust.size_m.1 - dust.size_m.0) * share.sqrt();
                let foot = frame.to_local(dust.at).as_vec3();
                // The air stops what is thrown within about a second.
                let thrown = dust.thrown_m_s * (1.0 - (-dust.age_s).exp());
                let foot = foot + frame.direction_to_local(thrown.as_dvec3()).as_vec3();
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
            .collect::<Vec<_>>();
        if pieces.is_empty() {
            return;
        }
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
                    guise: None,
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
    fn a_house_that_falls_leaves_a_large_cloud_and_a_felled_tree_none() {
        let after = |material: Material, energy_j: f32, seconds: f64| {
            let mut ports = ClientPorts::null();
            let mut layer = DustLayer::default();
            let frame = LocalFrame::at(Geodetic::from_degrees(34.0, -118.5, 5.0));
            let noise = Noise {
                kind: NoiseKind::Broke(material),
                at: frame.origin,
                energy_j,
            };
            layer.comes_down(&[noise]);
            let begun = layer.clouds.len();
            let nothing = Snapshot {
                tick: 0,
                entities: Vec::new(),
            };
            for _ in 0..(seconds * 10.0) as usize {
                layer.update(&mut ports, (None, &nothing), frame.origin, 0.1, 1.0);
            }
            assert_eq!(layer.drawn.is_some(), !layer.clouds.is_empty());
            (begun, layer.clouds.len())
        };
        let (house, left) = after(Material::Masonry, 1.0e7, 2.0);
        assert!(house >= 40 && left > 0);
        assert_eq!(after(Material::Masonry, 1.0e7, 11.0).1, 0);
        let (wall, _) = after(Material::Masonry, 8.0e3, 0.1);
        assert!(wall > 0 && wall < house / 2);
        assert_eq!(after(Material::Wood, 3.0e5, 0.1).0, 0);
        assert_eq!(after(Material::Glass, 1.0e7, 0.1).0, 0);
    }

    #[test]
    fn wheels_throw_up_spray_from_a_wet_road() {
        assert!(dust_after(Ground::Paved, 0.9) > 0);
        assert_eq!(dust_after(Ground::Paved, 0.3), 0);
    }
}
