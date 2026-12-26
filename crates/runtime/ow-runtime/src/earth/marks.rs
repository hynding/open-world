//! The marks the player leaves on the ground: the tracks of tyres on earth and sand,
//! black lines where they slid on a road, and footprints on the beach. They wear away
//! after a few minutes.

use crate::ClientPorts;
use crate::play::sound::Underfoot;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Transform};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderPort,
};
use ow_session::{Appearance, PlayerActivity, PlayerStatus, Snapshot, StandIn};
use ow_terrain::Ground;

/// How far a track goes on before the next piece of it is laid, in metres.
const PIECE_M: f64 = 0.5;
/// A wheel that went further than this since the last frame was put somewhere else,
/// in metres.
const PUT_ELSEWHERE_M: f64 = 8.0;
/// How high over the ground a mark lies, in metres, and how much nearer the eye it is
/// taken to be than it is: more than a road and the markings on it.
const LIES_M: f64 = 0.1;
const DEPTH_BIAS_FRACTION: f32 = 0.005;
/// Wheels further from the ground than this leave nothing: the car flies, or is on a
/// deck, in metres.
const TOUCHES_WITHIN_M: f64 = 0.7;
/// How wide the track of a tyre is, as a share of the width of the vehicle, and at
/// least, in metres.
const TYRE_SHARE: f64 = 0.12;
const TYRE_LEAST_M: f64 = 0.05;
/// How far beside and behind the middle of a car its rear wheels are, as shares of
/// its width and its length.
const WHEEL_ASIDE: f64 = 0.42;
const WHEEL_BEHIND: f64 = 0.3;
/// Tyres mark a road when they are slowed by more than this, in metres per second
/// squared, or slip sideways faster than this, in metres per second, for so many
/// seconds after; and none does so below this speed, in metres per second.
const SLIDES_FROM_M_S2: f64 = 6.5;
const SLIPS_FROM_M_S: f64 = 2.5;
const SLIDES_ON_S: f64 = 0.15;
const SLIDES_ABOVE_M_S: f64 = 3.0;
/// The sole and the heel of a footprint: where each begins and ends along the foot, from
/// the middle toward the heel, and how wide it is, and how far beside the middle of the
/// body a foot is put, all in metres.
const FOOT_M: [(f64, f64, f64); 2] = [(-0.14, 0.03, 0.11), (0.055, 0.14, 0.075)];
const FOOT_ASIDE_M: f64 = 0.11;
/// The colour of each mark, as linear red, green and blue, and how much of what is
/// under it it hides.
const ON_EARTH: [f32; 4] = [0.17, 0.12, 0.07, 0.6];
const ON_SAND: [f32; 4] = [0.2, 0.155, 0.1, 0.5];
const ON_ROAD: [f32; 4] = [0.008, 0.008, 0.009, 0.6];
/// The marks drawn as one thing, and the most such things: the oldest goes first.
const IN_A_PATCH: usize = 60;
const MOST_PATCHES: usize = 40;
/// How long marks last, and over how much of the end of that they fade, in seconds,
/// in how many steps.
const LASTS_S: f64 = 240.0;
const FADES_S: f64 = 40.0;
const FADES_IN: f64 = 20.0;

/// The height of the ground at a latitude and longitude in radians, in metres above
/// the ellipsoid, where it is known.
type GroundM<'a> = &'a dyn Fn(f64, f64) -> Option<f64>;

/// Whether a place, in Earth-centred metres, is on a road, a path or a pavement.
type IsPaved<'a> = &'a dyn Fn(DVec3) -> bool;

/// A flat four-sided mark: its corners in Earth-centred metres, and its colour.
type Mark = ([DVec3; 4], [f32; 4]);

/// Marks drawn as one.
#[derive(Debug)]
struct Patch {
    marks: Vec<Mark>,
    /// When the newest was made, by the layer's own clock, in seconds.
    newest_s: f64,
    /// How far it has faded as it is drawn, in steps.
    faded: u32,
    drawn: Option<(MeshHandle, InstanceHandle)>,
}

/// One wheel's track: where the edges of its last piece are, left and right.
type Edge = [DVec3; 2];

/// The marks there are.
#[derive(Debug, Default)]
pub(crate) struct MarkLayer {
    patches: Vec<Patch>,
    material: Option<MaterialHandle>,
    seconds: f64,
    /// The last edge of the track behind each wheel, while there is one.
    tracks: [Option<Edge>; 2],
    /// The tick, the speed in metres per second and the place of the vehicle then.
    before: Option<(u64, f64)>,
    was: Option<DVec3>,
    sliding_s: f64,
    footsteps: Option<u32>,
}

/// What the player goes on, and on how many tracks.
struct OnWheels {
    transform: Transform,
    width_m: f64,
    length_m: f64,
    two_tracks: bool,
}

fn on_wheels(status: &PlayerStatus, snapshot: &Snapshot) -> Option<OnWheels> {
    let entity = snapshot
        .entities
        .iter()
        .find(|entity| Some(entity.id) == status.follow)?;
    let Appearance::Figure { kind, size, .. } = entity.appearance else {
        return None;
    };
    let two_tracks = match kind {
        StandIn::Car => true,
        StandIn::Bike => false,
        _ => return None,
    };
    Some(OnWheels {
        transform: entity.transform,
        width_m: f64::from(size.x),
        length_m: f64::from(size.z),
        two_tracks,
    })
}

/// A place on the ground under `at`, lifted so that a mark on it is seen, if `at` is
/// near enough to the ground, in Earth-centred metres.
fn on_ground(at: DVec3, within_m: f64, ground_m: GroundM<'_>) -> Option<DVec3> {
    let place = Geodetic::from_ecef(at);
    let height_m = ground_m(place.latitude_rad, place.longitude_rad)?;
    ((place.height_m - height_m).abs() < within_m).then(|| {
        Geodetic {
            height_m: height_m + LIES_M,
            ..place
        }
        .to_ecef()
    })
}

impl MarkLayer {
    fn lay(&mut self, mark: Mark) {
        let full = self
            .patches
            .last()
            .is_none_or(|patch| patch.marks.len() >= IN_A_PATCH || patch.faded > 0);
        if full {
            self.patches.push(Patch {
                marks: Vec::with_capacity(IN_A_PATCH),
                newest_s: self.seconds,
                faded: 0,
                drawn: None,
            });
        }
        if let Some(patch) = self.patches.last_mut() {
            patch.marks.push(mark);
            patch.newest_s = self.seconds;
            // Drawn again with the new one.
            patch.faded = u32::MAX;
        }
    }

    /// Whether the tyres of what the player drives slide, on something hard.
    fn slides(&mut self, status: &PlayerStatus, on: &OnWheels, went: DVec3, dt: f64) -> bool {
        let speed_m_s = f64::from(status.speed_m_s.abs());
        let before = self.before.replace((status.tick, speed_m_s));
        if let Some((tick, was_m_s)) = before {
            if tick == status.tick {
                self.before = before;
            } else {
                let took_s = status.tick.saturating_sub(tick).max(1) as f64 / 60.0;
                if (was_m_s - speed_m_s) / took_s > SLIDES_FROM_M_S2 {
                    self.sliding_s = SLIDES_ON_S;
                }
            }
        }
        let right = on.transform.rotation.rotate(ow_math::Vec3::X).as_dvec3();
        if dt > 0.0 && went.dot(right).abs() / dt > SLIPS_FROM_M_S {
            self.sliding_s = SLIDES_ON_S;
        }
        self.sliding_s = (self.sliding_s - dt).max(0.0);
        self.sliding_s > 0.0 && speed_m_s > SLIDES_ABOVE_M_S
    }

    /// Goes on with the tracks behind the wheels, or ends them.
    fn roll(
        &mut self,
        status: &PlayerStatus,
        on: &OnWheels,
        dt: f64,
        (ground_m, is_paved): (GroundM<'_>, IsPaved<'_>),
    ) {
        let now = on.transform.translation;
        let went = self.was.replace(now).map_or(DVec3::ZERO, |was| now - was);
        let slides = self.slides(status, on, went, dt);
        if went.length() >= PUT_ELSEWHERE_M {
            self.tracks = [None; 2];
            return;
        }
        // The server says what is under the middle of the vehicle. A wheel may already be
        // on a path, or still on the grass beside a road.
        let color_at = |at: DVec3| match status.ground {
            Ground::Paved => slides.then_some(ON_ROAD),
            _ if is_paved(at) => slides.then_some(ON_ROAD),
            Ground::Earth => Some(ON_EARTH),
            Ground::Sand => Some(ON_SAND),
        };
        let half_m = (on.width_m * TYRE_SHARE).max(TYRE_LEAST_M) * 0.5;
        // The middle of a vehicle is higher over the ground than its wheels.
        let within_m = TOUCHES_WITHIN_M + 0.8;
        let sides: &[f64] = if on.two_tracks { &[-1.0, 1.0] } else { &[0.0] };
        for (side, index) in sides.iter().zip(0..) {
            let middle = on.width_m * WHEEL_ASIDE * side;
            let edge = [middle - half_m, middle + half_m].map(|aside| {
                let own = DVec3::new(aside, 0.0, on.length_m * WHEEL_BEHIND);
                let at = now + on.transform.rotation.rotate(own.as_vec3()).as_dvec3();
                on_ground(at, within_m, ground_m)
            });
            let edge = match edge {
                [Some(left), Some(right)] => Some([left, right]),
                _ => None,
            };
            let Some(track) = self.tracks.get_mut(index) else {
                continue;
            };
            match (*track, edge) {
                (Some([left, right]), Some(to)) => {
                    if to[0].distance(left).max(to[1].distance(right)) >= PIECE_M {
                        *track = Some(to);
                        let middle = (left + right + to[0] + to[1]) * 0.25;
                        if let Some(color) = color_at(middle) {
                            self.lay(([left, right, to[1], to[0]], color));
                        }
                    }
                }
                _ => *track = edge,
            }
        }
    }

    /// Leaves a footprint for each step taken on sand.
    fn walk(
        &mut self,
        status: &PlayerStatus,
        snapshot: &Snapshot,
        underfoot: Underfoot,
        ground_m: GroundM<'_>,
    ) {
        let before = self.footsteps.replace(status.footsteps);
        if before.is_none_or(|before| before == status.footsteps)
            || underfoot != Underfoot::Sand
            || status.activity != PlayerActivity::OnFoot
        {
            return;
        }
        let Some(entity) = snapshot
            .entities
            .iter()
            .find(|entity| Some(entity.id) == status.follow)
        else {
            return;
        };
        let turned = |x: f64, z: f64| {
            let own = DVec3::new(x, 0.0, z).as_vec3();
            entity.transform.translation + entity.transform.rotation.rotate(own).as_dvec3()
        };
        let side = if status.footsteps.is_multiple_of(2) {
            -1.0
        } else {
            1.0
        };
        let middle = FOOT_ASIDE_M * side;
        for (front, back, wide) in FOOT_M {
            let half = wide * 0.5;
            let corners = [
                (middle - half, back),
                (middle + half, back),
                (middle + half, front),
                (middle - half, front),
            ]
            .map(|(x, z)| on_ground(turned(x, z), TOUCHES_WITHIN_M + 1.0, ground_m));
            if let [Some(a), Some(b), Some(c), Some(d)] = corners {
                self.lay(([a, b, c, d], ON_SAND));
            }
        }
    }

    /// Shows the marks, with those made since the last frame, `dt` seconds ago.
    /// `underfoot` is what the player walks on. `is_paved` is asked for each wheel.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        (status, snapshot): (Option<&PlayerStatus>, &Snapshot),
        underfoot: Underfoot,
        dt: f64,
        (ground_m, is_paved): (GroundM<'_>, IsPaved<'_>),
    ) {
        let dt = dt.clamp(0.0, 1.0);
        self.seconds += dt;
        let wheels = status.and_then(|status| Some((status, on_wheels(status, snapshot)?)));
        if let Some((status, on)) = wheels {
            self.roll(status, &on, dt, (ground_m, is_paved));
        } else {
            (self.tracks, self.was, self.before) = ([None; 2], None, None);
        }
        if let Some(status) = status {
            self.walk(status, snapshot, underfoot, ground_m);
        }
        self.draw(ports.render.as_mut());
    }

    fn draw(&mut self, render: &mut dyn RenderPort) {
        let over = self.patches.len().saturating_sub(MOST_PATCHES);
        let seconds = self.seconds;
        let mut index = 0;
        self.patches.retain_mut(|patch| {
            index += 1;
            let stays = index > over && seconds - patch.newest_s < LASTS_S;
            if !stays {
                patch.erase(render);
            }
            stays
        });
        for patch in &mut self.patches {
            let left = ((patch.newest_s + LASTS_S - seconds) / FADES_S).clamp(0.0, 1.0);
            let faded = ((1.0 - left) * FADES_IN) as u32;
            if faded == patch.faded {
                continue;
            }
            let material = match self.material {
                Some(material) => material,
                None => {
                    let Ok(material) = render.create_material(MaterialDesc {
                        base_color: [1.0; 4],
                        roughness: 1.0,
                        double_sided: true,
                        alpha_blend: true,
                        depth_bias_fraction: DEPTH_BIAS_FRACTION,
                        ..MaterialDesc::default()
                    }) else {
                        return;
                    };
                    self.material = Some(material);
                    material
                }
            };
            patch.erase(render);
            patch.faded = faded;
            patch.show(render, material, (1.0 - f64::from(faded) / FADES_IN) as f32);
        }
    }
}

impl Patch {
    fn erase(&mut self, render: &mut dyn RenderPort) {
        if let Some((mesh, instance)) = self.drawn.take() {
            let _ = render.despawn_instance(instance);
            let _ = render.destroy_mesh(mesh);
        }
    }

    /// Draws the marks, `strong` 0 to 1.
    fn show(&mut self, render: &mut dyn RenderPort, material: MaterialHandle, strong: f32) {
        let Some(([first, ..], _)) = self.marks.first() else {
            return;
        };
        let frame = LocalFrame::at(Geodetic::from_ecef(*first));
        let mut mesh = MeshData::default();
        for (corners, [red, green, blue, hides]) in &self.marks {
            let base = mesh.positions.len() as u32;
            for corner in corners {
                let at = frame.to_local(*corner).as_vec3();
                mesh.positions.push(at.to_array());
                mesh.normals.push([0.0, 1.0, 0.0]);
                mesh.colors.push([*red, *green, *blue, hides * strong]);
            }
            mesh.indices
                .extend([0, 1, 2, 0, 2, 3].map(|corner| base + corner));
        }
        let Ok(mesh) = render.create_mesh(mesh) else {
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
    use ow_math::Vec3;
    use ow_session::{Dents, NetId, ReplicatedEntity};

    const DT: f64 = 1.0 / 60.0;

    struct Scene {
        ports: ClientPorts,
        layer: MarkLayer,
        frame: LocalFrame,
        status: PlayerStatus,
        /// Where a path begins, in metres south: north of that all is path.
        path_from_m: f64,
    }

    impl Scene {
        fn new(ground: Ground, activity: PlayerActivity) -> Self {
            Self {
                ports: ClientPorts::null(),
                layer: MarkLayer::default(),
                frame: LocalFrame::at(Geodetic::from_degrees(34.0, -118.5, 5.0)),
                status: PlayerStatus {
                    follow: Some(NetId(4)),
                    activity,
                    ground,
                    ..PlayerStatus::default()
                },
                path_from_m: f64::NEG_INFINITY,
            }
        }

        /// The player so far north of the start, in metres, at such a speed.
        fn at(&mut self, north_m: f64, speed_m_s: f32, kind: StandIn) {
            self.status.tick += 1;
            self.status.speed_m_s = speed_m_s;
            let at = self.frame.to_world(DVec3::new(0.0, 0.9, -north_m));
            let snapshot = Snapshot {
                tick: self.status.tick,
                entities: vec![ReplicatedEntity {
                    id: NetId(4),
                    transform: Transform::from_translation(at)
                        .with_rotation(self.frame.orientation().as_quat()),
                    appearance: Appearance::Figure {
                        kind,
                        size: Vec3::new(1.8, 1.4, 4.4),
                        color: [0.5; 4],
                        ground_drop: 0.0,
                        dents: Dents::NONE,
                    },
                }],
            };
            self.layer.update(
                &mut self.ports,
                (Some(&self.status), &snapshot),
                Underfoot::Sand,
                DT,
                (&|_, _| Some(5.0), &|at| {
                    self.frame.to_local(at).z < self.path_from_m
                }),
            );
        }

        fn marks(&self) -> usize {
            self.layer
                .patches
                .iter()
                .map(|patch| patch.marks.len())
                .sum()
        }
    }

    #[test]
    fn a_car_leaves_two_tracks_on_earth_and_none_on_a_road_until_it_slides() {
        for (ground, on_the_way) in [(Ground::Earth, 36..=42), (Ground::Paved, 0..=0)] {
            let mut scene = Scene::new(ground, PlayerActivity::Driving);
            for step in 0..60 {
                scene.at(f64::from(step) * 0.2, 12.0, StandIn::Car);
            }
            assert!(on_the_way.contains(&scene.marks()), "{}", scene.marks());
            // Hard on the brakes: 9 m/s lost each second.
            let (mut north_m, mut speed) = (12.0, 12.0_f32);
            let before = scene.marks();
            while speed > 1.0 {
                speed -= 9.0 / 60.0;
                north_m += f64::from(speed) * DT;
                scene.at(north_m, speed, StandIn::Car);
            }
            assert!(scene.marks() > before + 20, "{}", scene.marks());
        }
    }

    #[test]
    fn tracks_end_where_a_wheel_comes_onto_a_path() {
        let mut scene = Scene::new(Ground::Earth, PlayerActivity::Driving);
        scene.path_from_m = -6.0;
        for step in 0..60 {
            scene.at(f64::from(step) * 0.2, 12.0, StandIn::Car);
        }
        // From 1.3 m behind the start to 6 m north of it, on two sides.
        assert!((22..=30).contains(&scene.marks()), "{}", scene.marks());
    }

    #[test]
    fn steps_on_sand_leave_prints_that_wear_away() {
        let mut scene = Scene::new(Ground::Paved, PlayerActivity::OnFoot);
        for step in 0..100 {
            scene.status.footsteps = step / 20;
            scene.at(f64::from(step) * 0.05, 3.0, StandIn::Person);
        }
        // Four steps, each a sole and a heel.
        assert_eq!(scene.marks(), 8);
        for _ in 0..(LASTS_S + 1.0) as u32 {
            scene.layer.seconds += 1.0;
            scene.at(5.0, 0.0, StandIn::Person);
        }
        assert_eq!(scene.marks(), 0);
    }
}
