//! The water out of fire hoses, broken hydrants, lawn sprinklers and fountains. Nothing of it is sent: it follows
//! from who holds a hose and where they stand, from where a hydrant is broken, and from
//! which sprinklers run and where the map has fountains.

use super::flames::{across, lit};
use super::materials::once;
use crate::ClientPorts;
use crate::body::hand_of;
use ow_destruction::leaves_m_s;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Quat, SeededRng, Transform, Vec3};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderPort,
};
use ow_session::{Appearance, Snapshot, StandIn};
use std::f32::consts::TAU;

/// How far from the eye the water is drawn, in metres.
const SEEN_WITHIN_M: f64 = 400.0;
/// How many drops a jet is drawn with, and how long each is in the air, in seconds.
const DROPS: usize = 260;
const LASTS_S: f64 = 1.0;
/// How fast the water comes out, forward and up, in metres per second.
const LEAVES_M_S: (f32, f32) = (9.4, 8.6);
/// The same for a hose held at a burning car, how long a drop is in the air then, in
/// seconds, and how near that car is at most, in metres.
const AT_A_CAR_M_S: (f32, f32) = (11.5, 2.9);
const AT_A_CAR_LASTS_S: f64 = 0.66;
const CAR_WITHIN_M: f64 = 11.0;
/// How fast it falls, in metres per second squared.
const GRAVITY_M_S2: f32 = 9.81;
/// How much of its speed goes astray, and how large a drop is when it leaves and at
/// the end, from its middle, in metres.
const STRAYS: f32 = 0.07;
const DROP_M: (f32, f32) = (0.05, 0.5);
/// The same for the water out of a broken hydrant.
const HYDRANT_DROPS: usize = 420;
const HYDRANT_STRAYS: f32 = 0.08;
const HYDRANT_DROP_M: (f32, f32) = (0.16, 0.6);
/// The same for a lawn sprinkler, how many arms one has, and how fast it turns, in
/// radians per second.
const SPRINKLER_M_S: (f32, f32) = (3.1, 3.4);
const SPRINKLER_DROPS: usize = 90;
const SPRINKLER_STRAYS: f32 = 0.12;
const SPRINKLER_DROP_M: (f32, f32) = (0.025, 0.13);
const ARMS: usize = 3;
const TURNS_RAD_S: f64 = 2.4;
/// How high over the ground its head is, in metres.
const HEAD_UP_M: f32 = 0.12;
/// How high a fountain goes against the room it has in its basin, and at least and at
/// most, in metres, how much of its speed goes astray, and how large its drops are at
/// first and, for each metre it goes up, at the end, in metres.
const FOUNTAIN_SHARE: f32 = 1.1;
const FOUNTAIN_M: (f32, f32) = (0.5, 5.0);
const FOUNTAIN_STRAYS: f32 = 0.12;
const FOUNTAIN_DROP_M: (f32, f32) = (0.05, 0.07);
/// The same for the water out of a bucket under a helicopter, and how fast it leaves, in
/// metres per second.
const BUCKET_DROPS: usize = 520;
const BUCKET_STRAYS: f32 = 0.9;
const BUCKET_DROP_M: (f32, f32) = (0.45, 1.5);
const BUCKET_M_S: f32 = 1.6;
/// How many sides the spray of a drop has.
const SIDES: usize = 6;
/// What falls no wider than so many metres is the shower of a car wash: fine drops, which one
/// sees through, and how many there are, how large and how far astray.
const SHOWER_WIDE_M: f32 = 0.25;
const SHOWER_DROPS: usize = 130;
const SHOWER_DROP_M: (f32, f32) = (0.06, 0.28);
const SHOWER_STRAYS: f32 = 0.28;
/// How much of what is behind it the water hides, as it leaves and at the end.
const HIDES: (f32, f32) = (0.75, 0.07);
/// How far before the hand the nozzle ends, in metres.
const NOZZLE_M: f32 = 0.35;
/// The colour of white water by day, as linear red, green and blue.
const WATER: [f32; 3] = [0.72, 0.79, 0.84];

/// The jets there are.
#[derive(Debug, Default)]
pub(crate) struct HoseLayer {
    drawn: Vec<(MeshHandle, InstanceHandle)>,
    material: Option<MaterialHandle>,
}

/// Water at a fixed place.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Spray {
    /// A lawn sprinkler.
    Sprinkler,
    /// A fountain with so many metres to the nearest edge of its basin.
    Fountain(f64),
}

/// Water that comes out of something: from where, how fast forward and up in metres per
/// second, how much of that goes astray, how long a drop is in the air in seconds, how
/// many there are, and how large they are at first and last, in metres.
struct Jet {
    from: Vec3,
    leaves_m_s: (f32, f32),
    strays: f32,
    lasts_s: f64,
    drops: usize,
    drop_m: (f32, f32),
    /// Whether it comes out of the turning arms of a sprinkler.
    is_turning: bool,
}

impl Jet {
    /// Out of a hose held at `hand`, in metres from the feet of whoever holds it, who
    /// faces -Z: up into a tree, or at a car if what burns is low.
    fn of_hose(hand: Vec3, is_low: bool) -> Self {
        Self {
            from: hand + Vec3::new(0.0, 0.0, -NOZZLE_M),
            leaves_m_s: if is_low { AT_A_CAR_M_S } else { LEAVES_M_S },
            strays: STRAYS,
            lasts_s: if is_low { AT_A_CAR_LASTS_S } else { LASTS_S },
            drops: DROPS,
            drop_m: DROP_M,
            is_turning: false,
        }
    }

    /// Straight up out of a broken hydrant, `high_m` metres high.
    fn of_hydrant(high_m: f32) -> Self {
        let up = leaves_m_s(f64::from(high_m), f64::from(GRAVITY_M_S2));
        Self {
            from: Vec3::Y * 0.1,
            leaves_m_s: (0.0, up as f32),
            strays: HYDRANT_STRAYS,
            // Up and down again.
            lasts_s: 2.0 * up / f64::from(GRAVITY_M_S2),
            drops: HYDRANT_DROPS,
            drop_m: HYDRANT_DROP_M,
            is_turning: false,
        }
    }

    /// Down out of a bucket, `high_m` metres high.
    fn of_bucket(high_m: f32) -> Self {
        Self {
            from: Vec3::Y * high_m,
            leaves_m_s: (0.0, BUCKET_M_S),
            strays: BUCKET_STRAYS,
            lasts_s: f64::from((2.0 * high_m.max(0.1) / GRAVITY_M_S2).sqrt() * 1.1),
            drops: BUCKET_DROPS,
            drop_m: BUCKET_DROP_M,
            is_turning: false,
        }
    }

    /// Down out of the nozzles of a car wash, `high_m` metres high.
    fn of_shower(high_m: f32) -> Self {
        Self {
            strays: SHOWER_STRAYS,
            drops: SHOWER_DROPS,
            drop_m: SHOWER_DROP_M,
            ..Self::of_bucket(high_m)
        }
    }

    /// Up out of the basin of a fountain, so high that it falls back into it.
    fn of_fountain(room_m: f32) -> Self {
        let high_m = (room_m * FOUNTAIN_SHARE).clamp(FOUNTAIN_M.0, FOUNTAIN_M.1);
        Self {
            from: Vec3::ZERO,
            strays: FOUNTAIN_STRAYS,
            drop_m: (FOUNTAIN_DROP_M.0, FOUNTAIN_DROP_M.1 * high_m),
            ..Self::of_hydrant(high_m)
        }
    }

    /// All round a lawn sprinkler.
    fn of_sprinkler() -> Self {
        Self {
            from: Vec3::Y * HEAD_UP_M,
            leaves_m_s: SPRINKLER_M_S,
            strays: SPRINKLER_STRAYS,
            lasts_s: 2.0 * f64::from(SPRINKLER_M_S.1) / f64::from(GRAVITY_M_S2),
            drops: SPRINKLER_DROPS,
            drop_m: SPRINKLER_DROP_M,
            is_turning: true,
        }
    }

    /// As it looks from `eye`, with so much light as a share of by day.
    fn mesh(&self, eye: Vec3, seconds: f64, lit: f32) -> MeshData {
        let mut mesh = MeshData::default();
        let mut rng = SeededRng::new(self.drops as u64);
        let (ahead, up) = self.leaves_m_s;
        for number in 0..self.drops {
            let share =
                (number as f64 / self.drops as f64 + seconds / self.lasts_s).rem_euclid(1.0) as f32;
            let mut stray = || rng.range(-1.0, 1.0) as f32 * self.strays;
            let fast = ahead.max(up);
            let leaves = Vec3::new(
                stray() * fast,
                up * (1.0 + stray()),
                stray() * (fast - ahead) - ahead * (1.0 + stray()),
            );
            let age = share * self.lasts_s as f32;
            let leaves = if self.is_turning {
                // Each left the way its arm pointed at the time.
                let arm = (number % ARMS) as f64 / ARMS as f64 * std::f64::consts::TAU;
                let turned = arm + (seconds - f64::from(age)) * TURNS_RAD_S;
                Quat::from_rotation_y((turned % std::f64::consts::TAU) as f32).rotate(leaves)
            } else {
                leaves
            };
            let at = self.from + leaves * age - Vec3::Y * (0.5 * GRAVITY_M_S2 * age * age);
            if at.y < 0.0 {
                continue;
            }
            let radius_m = self.drop_m.0 + (self.drop_m.1 - self.drop_m.0) * share;
            let hides = HIDES.0 + (HIDES.1 - HIDES.0) * share.sqrt();
            let [r, g, b] = WATER.map(|part| part * lit);
            let (right, up) = across(at, eye);
            let first = mesh.positions.len() as u32;
            mesh.positions.push(at.to_array());
            mesh.colors.push([r, g, b, hides]);
            for side in 0..SIDES {
                let (sin, cos) = (side as f32 / SIDES as f32 * TAU).sin_cos();
                mesh.positions
                    .push((at + (right * cos + up * sin) * radius_m).to_array());
                mesh.colors.push([r, g, b, 0.0]);
                let (this, next) = (side as u32 + 1, (side as u32 + 1) % SIDES as u32 + 1);
                mesh.indices.extend([first, first + this, first + next]);
            }
        }
        mesh.normals = vec![[0.0, 1.0, 0.0]; mesh.positions.len()];
        mesh
    }
}

/// Whether a car burns beside a place in Earth-centred metres.
fn burns_low(snapshot: &Snapshot, at: DVec3) -> bool {
    snapshot.entities.iter().any(|entity| {
        let is_car = matches!(
            entity.appearance,
            Appearance::Figure {
                kind: StandIn::CarFire,
                ..
            }
        );
        is_car && entity.transform.translation.distance(at) < CAR_WITHIN_M
    })
}

impl HoseLayer {
    fn material(&mut self, render: &mut dyn RenderPort) -> Option<MaterialHandle> {
        once(
            &mut self.material,
            render,
            MaterialDesc {
                base_color: [1.0; 4],
                unlit: true,
                alpha_blend: true,
                double_sided: true,
                ..MaterialDesc::default()
            },
        )
    }

    /// Shows the water of everyone in `snapshot` near `eye` who holds a hose, and of
    /// broken hydrants and what comes up at some places in Earth-centred metres, as it is
    /// `seconds` after the start, with the sun `sun_rad` up, in radians.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        (snapshot, sprays): (&Snapshot, &[(DVec3, Spray)]),
        eye: DVec3,
        seconds: f64,
        sun_rad: f64,
    ) {
        let render = ports.render.as_mut();
        for (mesh, instance) in self.drawn.drain(..) {
            let _ = render.despawn_instance(instance);
            let _ = render.destroy_mesh(mesh);
        }
        let jets = snapshot.entities.iter().filter_map(|entity| {
            let jet = match entity.appearance {
                Appearance::Figure {
                    kind: StandIn::Hosing,
                    size,
                    ..
                } => {
                    let is_low = burns_low(snapshot, entity.transform.translation);
                    Jet::of_hose(hand_of(StandIn::Hosing, size.y), is_low)
                }
                Appearance::Figure {
                    kind: StandIn::BrokenHydrant,
                    size,
                    ..
                } => Jet::of_hydrant(size.y),
                Appearance::Figure {
                    kind: StandIn::FallingWater,
                    size,
                    ..
                } if size.x <= SHOWER_WIDE_M => Jet::of_shower(size.y),
                Appearance::Figure {
                    kind: StandIn::FallingWater,
                    size,
                    ..
                } => Jet::of_bucket(size.y),
                _ => return None,
            };
            Some((jet, entity.transform))
        });
        let sprays = sprays.iter().map(|(at, spray)| {
            let up = LocalFrame::at(Geodetic::from_ecef(*at)).orientation();
            let place = Transform::from_translation(*at).with_rotation(up.as_quat());
            let jet = match spray {
                Spray::Sprinkler => Jet::of_sprinkler(),
                Spray::Fountain(room_m) => Jet::of_fountain(*room_m as f32),
            };
            (jet, place)
        });
        let jets: Vec<(Jet, Transform)> = jets
            .chain(sprays)
            .filter(|(_, place)| place.translation.distance(eye) < SEEN_WITHIN_M)
            .collect();
        for (jet, place) in jets {
            let Some(material) = self.material(render) else {
                return;
            };
            let away = (eye - place.translation).as_vec3();
            let from = place.rotation.inverse() * away;
            let Ok(mesh) = render.create_mesh(jet.mesh(from, seconds, lit(sun_rad))) else {
                continue;
            };
            let mut instance = InstanceDesc::new(mesh, material, place);
            instance.casts_shadows = false;
            match render.spawn_instance(instance) {
                Ok(instance) => self.drawn.push((mesh, instance)),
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
    use ow_session::{NetId, ReplicatedEntity};

    #[test]
    fn water_goes_up_and_comes_down_well_ahead() {
        let mesh = Jet::of_hose(Vec3::new(0.2, 1.0, -0.4), false).mesh(
            Vec3::new(20.0, 2.0, 5.0),
            3.7,
            1.0,
        );
        let far = mesh.positions.iter().map(|at| -at[2]).fold(0.0, f32::max);
        let high = mesh.positions.iter().map(|at| at[1]).fold(0.0, f32::max);
        assert!((8.0..13.0).contains(&far), "{far} m far");
        assert!((3.5..6.0).contains(&high), "{high} m high");
    }

    #[test]
    fn a_hydrant_sends_it_straight_up_and_it_falls_round_about() {
        let mesh = Jet::of_hydrant(9.0).mesh(Vec3::new(20.0, 2.0, 5.0), 3.7, 1.0);
        let high = mesh.positions.iter().map(|at| at[1]).fold(0.0, f32::max);
        let wide = mesh.positions.iter().map(|at| at[0].hypot(at[2]));
        let wide = wide.fold(0.0, f32::max);
        assert!((8.0..11.5).contains(&high), "{high} m high");
        assert!((1.0..4.0).contains(&wide), "{wide} m from the middle");
    }

    #[test]
    fn a_bucket_wets_the_ground_under_it() {
        let mesh = Jet::of_bucket(25.0).mesh(Vec3::new(20.0, 2.0, 5.0), 3.7, 1.0);
        let heights = || mesh.positions.iter().map(|at| at[1]);
        let (high, low) = (
            heights().fold(0.0, f32::max),
            heights().fold(99.0, f32::min),
        );
        assert!(high < 27.0 && low < 1.5, "from {high} m to {low} m");
        let wide = mesh.positions.iter().map(|at| at[0].hypot(at[2]));
        let wide = wide.fold(0.0, f32::max);
        assert!((2.0..8.0).contains(&wide), "{wide} m from the middle");
    }

    #[test]
    fn a_fountain_falls_back_into_its_basin() {
        for room_m in [0.8, 2.5, 9.0] {
            let mesh = Jet::of_fountain(room_m).mesh(Vec3::new(20.0, 2.0, 5.0), 3.7, 1.0);
            let high = mesh.positions.iter().map(|at| at[1]).fold(0.0, f32::max);
            let wide = mesh.positions.iter().map(|at| at[0].hypot(at[2]));
            let wide = wide.fold(0.0, f32::max);
            assert!((0.7..6.5).contains(&high), "{high} m high");
            assert!(wide < room_m, "{wide} m from the middle of {room_m} m");
        }
    }

    #[test]
    fn a_sprinkler_wets_the_grass_all_round_it() {
        let mesh = Jet::of_sprinkler().mesh(Vec3::new(20.0, 2.0, 5.0), 3.7, 1.0);
        let far = |from: usize, sign: f32| {
            let all = mesh.positions.iter().map(|at| at[from] * sign);
            all.fold(0.0, f32::max)
        };
        for (axis, sign) in [(0, 1.0), (0, -1.0), (2, 1.0), (2, -1.0)] {
            assert!((0.9..3.2).contains(&far(axis, sign)), "{}", far(axis, sign));
        }
        assert!(far(1, 1.0) < 1.2);
    }

    #[test]
    fn there_is_water_only_while_someone_holds_a_hose() {
        let mut ports = ClientPorts::null();
        let mut layer = HoseLayer::default();
        for (kind, jets) in [
            (StandIn::Hosing, 1),
            (StandIn::BrokenHydrant, 1),
            (StandIn::FallingWater, 1),
            (StandIn::Person, 0),
        ] {
            let snapshot = Snapshot {
                tick: 1,
                entities: vec![ReplicatedEntity {
                    id: NetId(3),
                    transform: Transform::from_translation(DVec3::ZERO),
                    appearance: Appearance::Figure {
                        kind,
                        size: Vec3::new(0.5, 1.8, 0.3),
                        color: [0.5; 4],
                        ground_drop: 0.0,
                        dents: ow_session::Dents::NONE,
                    },
                    guise: None,
                }],
            };
            layer.update(&mut ports, (&snapshot, &[]), DVec3::ZERO, 1.0, 0.5);
            assert_eq!(layer.drawn.len(), jets);
            layer.update(
                &mut ports,
                (&snapshot, &[(DVec3::X, Spray::Sprinkler)]),
                DVec3::ZERO,
                1.0,
                0.5,
            );
            assert_eq!(layer.drawn.len(), jets + 1);
        }
    }
}
