//! The white water boats leave behind them, and animals that come up.
//!
//! Every boat near the eye that is under way throws up flecks of foam: a
//! churned trail from its stern, and a line from each side of its bow that
//! runs outward as it is left behind. A fleck lies on the swell, grows as it
//! spreads and shrinks to nothing. They are drawn whole, not see-through, so
//! that they need no place in the order see-through water is drawn in.
//! An aeroplane on floats leaves two such trails while its floats are in the
//! water.
//! An animal that leaps out of the water throws up a splash where it leaves it and
//! a larger one where it falls back, whose drops fly up and come down.
//! Nothing of this is sent: it follows from where the boats are.

use crate::ClientPorts;
use crate::plane_mesh::FLOAT_OUT_M;
use crate::sea::{sea_map, swell_trains, waves};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, Transform, Vec3};
use ow_ocean::{Ocean, SwellTrain};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderPort,
    SeaDesc,
};
use ow_session::{Appearance, NetId, Snapshot, StandIn};
use std::collections::{BTreeMap, VecDeque};

/// How far from the eye a boat may be to leave a wake that is seen, in
/// metres, and how many do at one time.
const SEEN_WITHIN_M: f64 = 350.0;
const BOATS_AT_MOST: usize = 8;
/// A boat's middle is no farther than this from the level of the sea, in
/// metres, or it is ashore or aboard something.
const AFLOAT_WITHIN_M: f64 = 6.0;
/// How wide and long a float of an aeroplane is where it is in the water, in
/// metres, and how far over the level of the sea its keel may be and still
/// touch the swell.
const FLOAT_M: (f32, f32) = (0.7, 5.5);
const SKIMS_WITHIN_M: f64 = 0.4;
/// The slowest a boat goes that leaves a wake, and the speed it is at its
/// whitest from, in metres per second.
const WHITE_FROM_M_S: (f32, f32) = (1.2, 8.0);
/// A boat that moves farther than this in a frame was put there, in metres.
const PUT_THERE_M: f64 = 25.0;
/// How far a boat goes between one set of flecks and the next, in metres
/// and in seconds, whichever is farther.
const APART_M: f64 = 0.4;
const APART_S: f64 = 0.045;
/// How many flecks a set has behind the stern.
const BEHIND: usize = 28;
/// The most flecks one boat has, and the most sets it leaves in one frame.
const FLECKS: usize = 1_600;
const SETS_IN_FRAME: usize = 40;
/// The slowest an animal goes up or down through the surface that throws up a
/// splash, in metres per second.
const SPLASH_FROM_M_S: f64 = 2.5;
/// How many drops a splash has, and how many more for each metre of the animal.
const SPLASH_DROPS: (f32, f32) = (40.0, 45.0);
/// How high the highest of them fly, as a share of the animal's length, and how
/// much larger they are for each metre of it.
const SPLASH_HIGH: f32 = 0.24;
const SPLASH_LARGER_PER_M: f32 = 0.13;
/// How much of a splash there is where it comes out, against where it falls in.
const COMING_OUT: f32 = 0.35;
/// How fast things fall, in metres per second squared.
const GRAVITY_M_S2: f32 = 9.81;
/// How large the foam of an animal is, against its body.
const SWIMMER_FOAM: f32 = 0.35;
/// How long a fleck of the trail and one of the lines from the bow last, in
/// seconds.
const TRAIL_S: f32 = 6.0;
const LINE_S: f32 = 4.0;
/// How large a fleck gets, from its middle to its edge, in metres.
const FLECK_M: (f32, f32) = (0.05, 0.22);
/// How fast the lines from the bow run outward, as a share of the boat's
/// speed, and how long it takes most of that to be lost, in seconds.
const OUTWARD: f32 = 0.3;
const OUTWARD_S: f32 = 1.6;
/// How far over the water a fleck lies, in metres, and how much nearer than
/// it is it counts as when deciding what hides what.
const OVER_M: f64 = 0.03;
const BIAS_FRACTION: f32 = 0.004;
/// The colour of foam, as linear red, green, blue and alpha.
const FOAM: [f32; 4] = [0.93, 0.96, 0.97, 1.0];
/// The light of the brightest glowing tide, as linear red, green and blue, and
/// how many steps there are up to it.
pub(super) const GLOW: [f32; 3] = [0.02, 0.36, 0.72];
pub(super) const GLOW_STEPS: u8 = 6;
/// Marks the numbers of boats that nothing is sent of, which no number that is sent has.
const NOT_SENT: u64 = 1 << 63;
/// How many corners a fleck has.
const CORNERS: u32 = 8;

/// A patch of foam.
#[derive(Debug, Clone, Copy)]
struct Fleck {
    /// Where it was thrown up, at the level of the sea, in Earth-centred
    /// metres, and on the sea's own map.
    at: DVec3,
    on_map: (f64, f64),
    /// How it is thrown outward, in metres per second.
    drift: Vec3,
    /// How fast it is thrown up, in metres per second; 0 for one that lies on the
    /// water.
    up_m_s: f32,
    /// Its age, how long it lasts and how large it gets.
    age_s: f32,
    lasts_s: f32,
    size_m: f32,
    /// How it is turned, in radians.
    turned_rad: f32,
}

impl Fleck {
    /// How far its edge is from its middle by now, in metres.
    fn radius_m(&self) -> f32 {
        let share = (self.age_s / self.lasts_s).clamp(0.0, 1.0);
        self.size_m * (0.7 + self.age_s).min(1.0) * (1.0 - share * share)
    }

    /// How high it flies over the water by now, in metres.
    fn flies_m(&self) -> f32 {
        (self.up_m_s * self.age_s - 0.5 * GRAVITY_M_S2 * self.age_s * self.age_s).max(0.0)
    }

    /// How far it has been thrown outward by now, for each metre per second it was
    /// thrown with, in seconds.
    fn gone_s(&self) -> f32 {
        if self.up_m_s > 0.0 {
            self.age_s
        } else {
            OUTWARD_S * (1.0 - (-self.age_s / OUTWARD_S).exp())
        }
    }
}

/// The wake of one boat.
#[derive(Debug)]
struct Wake {
    /// Where the boat was, and how far it has come since the last flecks.
    was: DVec3,
    came_m: f64,
    flecks: VecDeque<Fleck>,
    rng: SeededRng,
    drawn: Option<(MeshHandle, InstanceHandle)>,
}

/// The wakes of the boats near the eye.
#[derive(Debug, Default)]
pub(crate) struct WakeLayer {
    wakes: BTreeMap<NetId, Wake>,
    trains: Vec<SwellTrain>,
    /// The foam's material for each step of how it glows.
    materials: BTreeMap<u8, MaterialHandle>,
}

/// A boat as its wake sees it.
#[derive(Debug, Clone, Copy)]
struct Hull {
    id: NetId,
    at: Transform,
    size: Vec3,
    /// How long one that leaps is, in metres; 0 for all else.
    leaper_m: f32,
    /// How far out to each side its floats are, in metres; 0 for a boat,
    /// which has the one hull.
    floats_out_m: f32,
}

/// The step a glow from 0 to 1 is drawn at.
pub(super) fn glow_step(glow: f32) -> u8 {
    (glow.clamp(0.0, 1.0) * f32::from(GLOW_STEPS)).round() as u8
}

/// The boats of `snapshot` that are in the water near `eye`, and the animals
/// that break its surface, with the `voyages` that nothing is sent of, nearest first. Where the sea `glows` people who swim
/// are among them. The sea stands at `level_m`.
fn hulls(
    (snapshot, voyages): (&Snapshot, &[(u64, Transform, Vec3)]),
    eye: DVec3,
    level_m: f64,
    glows: bool,
) -> Vec<Hull> {
    let mut near: Vec<(f64, Hull)> = snapshot
        .entities
        .iter()
        .filter_map(|entity| match entity.appearance {
            Appearance::Figure {
                kind:
                    StandIn::Boat
                    | StandIn::Dinghy
                    | StandIn::JetSki
                    | StandIn::Paddleboard
                    | StandIn::Kayak
                    | StandIn::WindBoardSailed,
                size,
                ..
            } => Some((
                entity.transform.translation.distance(eye),
                Hull {
                    id: entity.id,
                    at: entity.transform,
                    size,
                    leaper_m: 0.0,
                    floats_out_m: 0.0,
                },
            )),
            Appearance::Figure {
                kind: StandIn::Seaplane,
                size,
                ground_drop,
                ..
            } => {
                let at = entity.transform.translation;
                let keel_m = Geodetic::from_ecef(at).height_m - f64::from(ground_drop);
                (keel_m < level_m + SKIMS_WITHIN_M).then_some((
                    at.distance(eye),
                    Hull {
                        id: entity.id,
                        at: entity.transform,
                        size: Vec3::new(FLOAT_M.0, size.y, FLOAT_M.1),
                        leaper_m: 0.0,
                        floats_out_m: FLOAT_OUT_M,
                    },
                ))
            }
            _ => None,
        })
        .chain(snapshot.entities.iter().filter_map(|entity| {
            let Appearance::Figure { kind, size, .. } = entity.appearance else {
                return None;
            };
            let swims = match kind {
                StandIn::Dolphin
                | StandIn::Whale
                | StandIn::SeaLion
                | StandIn::HarbourSeal
                | StandIn::Shark => true,
                // People stir up little foam, but enough to glow.
                StandIn::Swimming | StandIn::Struggling | StandIn::Floating => glows,
                _ => false,
            };
            if !swims {
                return None;
            }
            // Only while some of it is out of the water.
            let at = entity.transform.translation;
            let under_m = level_m - Geodetic::from_ecef(at).height_m;
            (under_m < f64::from(size.y)).then_some((
                at.distance(eye),
                Hull {
                    id: entity.id,
                    at: entity.transform,
                    size: size * SWIMMER_FOAM,
                    leaper_m: if matches!(kind, StandIn::Dolphin | StandIn::Whale) {
                        size.z
                    } else {
                        0.0
                    },
                    floats_out_m: 0.0,
                },
            ))
        }))
        .chain(voyages.iter().map(|(id, at, size)| {
            let hull = Hull {
                id: NetId(id | NOT_SENT),
                at: *at,
                size: *size,
                leaper_m: 0.0,
                floats_out_m: 0.0,
            };
            (at.translation.distance(eye), hull)
        }))
        .filter(|(away_m, _)| *away_m < SEEN_WITHIN_M)
        .filter(|(_, hull)| {
            (Geodetic::from_ecef(hull.at.translation).height_m - level_m).abs() < AFLOAT_WITHIN_M
        })
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    near.truncate(BOATS_AT_MOST);
    near.into_iter().map(|(_, hull)| hull).collect()
}

impl Wake {
    fn new(hull: &Hull) -> Self {
        Self {
            was: hull.at.translation,
            came_m: 0.0,
            flecks: VecDeque::new(),
            rng: SeededRng::new(hull.id.0),
            drawn: None,
        }
    }

    /// Ages the foam there is by `dt` seconds and drops what is gone.
    fn ages(&mut self, dt: f32) {
        for fleck in &mut self.flecks {
            fleck.age_s += dt;
        }
        self.flecks.retain(|fleck| fleck.age_s < fleck.lasts_s);
    }

    /// Leaves flecks along the way the boat has come in the last `dt`
    /// seconds.
    fn follows(&mut self, hull: &Hull, dt: f32) {
        let went = hull.at.translation - self.was;
        let went_m = went.length();
        let from = self.was;
        self.was = hull.at.translation;
        if dt <= 0.0 || went_m > PUT_THERE_M {
            self.came_m = 0.0;
            return;
        }
        let speed = went_m as f32 / dt;
        let (least, whitest) = WHITE_FROM_M_S;
        if speed < least {
            return;
        }
        let apart_m = APART_M.max(f64::from(speed) * APART_S);
        let white = ((speed - least) / (whitest - least)).clamp(0.0, 1.0);
        let ahead = hull.at.rotation.rotate(-Vec3::Z);
        let right = hull.at.rotation.rotate(Vec3::X);
        let half_m = hull.size * 0.5;
        let mut left_m = self.came_m + went_m;
        for _ in 0..SETS_IN_FRAME {
            if left_m < apart_m {
                break;
            }
            left_m -= apart_m;
            // Each set where the boat was when it was due.
            let share = 1.0 - (left_m / went_m).clamp(0.0, 1.0);
            let middle = from + went * share;
            let already_s = dt * (1.0 - share as f32);
            let out_m = hull.floats_out_m;
            let each = [-out_m, out_m];
            // A boat has the one hull, in its middle.
            let floats = if out_m > 0.0 { &each[..] } else { &each[..1] };
            for float_m in floats {
                let middle = middle + (right * *float_m).as_dvec3();
                let stern = middle - (ahead * half_m.z).as_dvec3();
                for _ in 0..BEHIND / floats.len() {
                    let aside = right * ((self.share() - 0.5) * half_m.x * 1.5)
                        - ahead * (self.share() * apart_m as f32);
                    // Most of the churn is gone soon.
                    let lasts = self.share();
                    self.throw(
                        stern + aside.as_dvec3(),
                        Vec3::ZERO,
                        TRAIL_S * (0.05 + 0.95 * lasts.powi(4)),
                        white,
                        already_s,
                    );
                }
                for side in [-1.0, 1.0] {
                    let out = right * side;
                    let bow =
                        middle + (ahead * (half_m.z * 0.35) + out * (half_m.x * 0.9)).as_dvec3();
                    self.throw(bow, out * (speed * OUTWARD), LINE_S, white, already_s);
                }
            }
        }
        self.came_m = left_m.min(apart_m);
    }

    /// Throws up a splash if an animal goes through the surface of a sea that stands
    /// at `level_m`. Call before [`Wake::follows`].
    fn splashes(&mut self, hull: &Hull, level_m: f64, dt: f32) {
        let height_m = |at: DVec3| Geodetic::from_ecef(at).height_m - level_m;
        let (was_m, is_m) = (height_m(self.was), height_m(hull.at.translation));
        let falls_m_s = (was_m - is_m) / f64::from(dt.max(1e-3));
        let goes_through = (was_m > 0.0) != (is_m > 0.0) && falls_m_s.abs() > SPLASH_FROM_M_S;
        let was_put_there = self.was.distance(hull.at.translation) > PUT_THERE_M;
        if hull.leaper_m <= 0.0 || !goes_through || was_put_there {
            return;
        }
        let much = if falls_m_s > 0.0 { 1.0 } else { COMING_OUT };
        let frame = LocalFrame::at(Geodetic::from_ecef(hull.at.translation));
        let ahead = hull.at.rotation.rotate(-Vec3::Z).as_dvec3();
        let ahead = ahead - frame.up * ahead.dot(frame.up);
        let fastest = (2.0 * GRAVITY_M_S2 * SPLASH_HIGH * hull.leaper_m * much).sqrt();
        let larger = 1.0 + SPLASH_LARGER_PER_M * hull.leaper_m;
        let drops = (SPLASH_DROPS.0 + SPLASH_DROPS.1 * hull.leaper_m) * much;
        for _ in 0..drops as u32 {
            let turn = f64::from(self.share()) * std::f64::consts::TAU;
            let out = frame.east * turn.cos() + frame.north * turn.sin();
            // From along its body, outward and up.
            let along_m = f64::from((self.share() - 0.5) * hull.leaper_m * 0.6);
            let from = hull.at.translation
                + ahead * along_m
                + out * f64::from(hull.leaper_m * 0.12 * self.share());
            let up_m_s = fastest * (0.25 + 0.75 * self.share());
            let drift = out.as_vec3() * (up_m_s * (0.15 + 0.4 * self.share()));
            self.throw(from, drift, 1.0, 1.0, 0.0);
            if let Some(drop) = self.flecks.back_mut() {
                drop.up_m_s = up_m_s;
                drop.lasts_s = 2.0 * up_m_s / GRAVITY_M_S2;
                drop.size_m *= larger * 0.6;
            }
            // And foam that stays on the water.
            let lasts = self.share();
            self.throw(from, drift * 0.3, TRAIL_S * lasts, 1.0, 0.0);
            if let Some(fleck) = self.flecks.back_mut() {
                fleck.size_m *= larger;
            }
        }
    }

    /// A random share, 0 to 1.
    fn share(&mut self) -> f32 {
        self.rng.next_f64() as f32
    }

    fn throw(&mut self, at: DVec3, drift: Vec3, lasts_s: f32, white: f32, age_s: f32) {
        let place = Geodetic::from_ecef(at);
        let level = Geodetic {
            height_m: 0.0,
            ..place
        };
        let (small, large) = FLECK_M;
        let size_m = (small + (large - small) * self.share()) * (0.5 + 0.5 * white);
        if self.flecks.len() >= FLECKS {
            self.flecks.pop_front();
        }
        let fleck = Fleck {
            at: level.to_ecef(),
            on_map: sea_map(level),
            drift: drift * (0.8 + 0.4 * self.share()),
            up_m_s: 0.0,
            age_s,
            lasts_s: lasts_s * (0.4 + 0.6 * white) * (0.7 + 0.3 * self.share()),
            size_m,
            turned_rad: self.share() * std::f32::consts::TAU,
        };
        self.flecks.push_back(fleck);
    }

    /// The foam as one mesh round `middle`, lying on `sea` as it is at
    /// `seconds`. What flies is drawn as `eye` sees it.
    fn mesh(&self, middle: &LocalFrame, sea: &Ocean, seconds: f64, eye: DVec3) -> MeshData {
        let mut mesh = MeshData::default();
        let (east, up, north) = (
            middle.east.as_vec3(),
            middle.up.as_vec3(),
            middle.north.as_vec3(),
        );
        for fleck in &self.flecks {
            let height_m = sea.height_m(fleck.on_map.0, fleck.on_map.1, seconds) + OVER_M;
            let at = (fleck.at - middle.origin).as_vec3()
                + up * (height_m as f32 + fleck.flies_m())
                + fleck.drift * fleck.gone_s();
            // One on the water lies flat, and one that flies stands to the eye.
            let (east, north, up) = if fleck.up_m_s > 0.0 {
                let to_eye = (eye - middle.origin).as_vec3() - at;
                let aside = up.cross(to_eye).normalize_or(east);
                let toward = aside.cross(up);
                (aside, up, toward)
            } else {
                (east, north, up)
            };
            let radius_m = fleck.radius_m();
            let first = mesh.positions.len() as u32;
            for corner in 0..CORNERS {
                let turn = corner as f32 / CORNERS as f32 * std::f32::consts::TAU;
                // No two flecks are of one shape.
                let out = radius_m * (0.75 + 0.25 * (turn * 2.0 + fleck.turned_rad * 3.0).sin());
                let way = turn + fleck.turned_rad;
                let edge = at + (east * way.cos() + north * way.sin()) * out;
                mesh.positions.push(edge.to_array());
                mesh.normals.push(up.to_array());
            }
            for corner in 1..CORNERS - 1 {
                mesh.indices
                    .extend([first, first + corner, first + corner + 1]);
            }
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

impl WakeLayer {
    /// Moves the wakes of the boats in `snapshot` near `eye` on by `dt`
    /// seconds and draws them on the sea `sea` says there is, which stands at
    /// `level_m` and glows where it is stirred by `glow`, from 0 to 1.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        (snapshot, voyages): (&Snapshot, &[(u64, Transform, Vec3)]),
        eye: DVec3,
        (sea, level_m, glow): (&SeaDesc, f64, f32),
        dt: f64,
    ) {
        let render = ports.render.as_mut();
        let dt = dt.max(0.0) as f32;
        for wake in self.wakes.values_mut() {
            wake.ages(dt);
        }
        let hulls = hulls((snapshot, voyages), eye, level_m, glow_step(glow) > 0);
        for hull in &hulls {
            let wake = self.wakes.entry(hull.id).or_insert_with(|| Wake::new(hull));
            wake.splashes(hull, level_m, dt);
            wake.follows(hull, dt);
        }
        // A boat that has gone out of sight leaves its foam to fade.
        self.wakes.retain(|id, wake| {
            let stays = !wake.flecks.is_empty() || hulls.iter().any(|hull| hull.id == *id);
            if !stays {
                wake.erase(render);
            }
            stays
        });
        if self.wakes.is_empty() {
            return;
        }
        if self.trains.is_empty() {
            self.trains = swell_trains();
        }
        let mut ocean = Ocean::calm(level_m);
        ocean.waves = waves(&self.trains, f64::from(sea.swell_m));
        for wake in self.wakes.values_mut() {
            wake.erase(render);
            let Some(newest) = wake.flecks.back() else {
                continue;
            };
            let middle = LocalFrame::at(Geodetic::from_ecef(newest.at));
            let mesh = wake.mesh(&middle, &ocean, sea.seconds, eye);
            let step = glow_step(glow);
            let material = match self.materials.get(&step) {
                Some(material) => *material,
                None => {
                    let share = f32::from(step) / f32::from(GLOW_STEPS);
                    let [r, g, b] = GLOW.map(|channel| channel * share);
                    // Light needs none, so foam that glows is seen in the dark.
                    let glows = step > 0;
                    let Ok(material) = render.create_material(MaterialDesc {
                        base_color: if glows { [r, g, b, 1.0] } else { FOAM },
                        unlit: glows,
                        roughness: 1.0,
                        depth_bias_fraction: BIAS_FRACTION,
                        ..MaterialDesc::default()
                    }) else {
                        return;
                    };
                    self.materials.insert(step, material);
                    material
                }
            };
            let Ok(mesh) = render.create_mesh(mesh) else {
                continue;
            };
            let mut instance =
                InstanceDesc::new(mesh, material, Transform::from_translation(middle.origin));
            instance.casts_shadows = false;
            match render.spawn_instance(instance) {
                Ok(instance) => wake.drawn = Some((mesh, instance)),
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

    fn upright(at: Geodetic) -> Transform {
        let frame = LocalFrame::at(at);
        Transform::from_translation(frame.origin).with_rotation(frame.orientation().as_quat())
    }

    /// A boat `along_m` metres north of a place at sea, heading north.
    fn at_sea(along_m: f64) -> Snapshot {
        let start = LocalFrame::at(Geodetic::from_degrees(34.0, -118.52, 0.0));
        let here = Geodetic::from_ecef(start.to_world(DVec3::new(0.0, 0.0, -along_m)));
        Snapshot {
            tick: 1,
            entities: vec![ReplicatedEntity {
                id: NetId(7),
                transform: upright(Geodetic {
                    height_m: 0.2,
                    ..here
                }),
                appearance: Appearance::Figure {
                    kind: StandIn::Boat,
                    size: Vec3::new(2.2, 1.3, 6.0),
                    color: [1.0; 4],
                    ground_drop: 0.45,
                    dents: ow_session::Dents::NONE,
                },
                guise: None,
            }],
        }
    }

    #[test]
    fn a_boat_under_way_leaves_foam_that_spreads_and_fades() {
        let mut ports = ClientPorts::null();
        let mut layer = WakeLayer::default();
        let sea = SeaDesc {
            swell_m: 0.6,
            ..SeaDesc::default()
        };
        let mut goes = |layer: &mut WakeLayer, along_m: f64| {
            let snapshot = at_sea(along_m);
            let eye = snapshot.entities[0].transform.translation;
            layer.update(&mut ports, (&snapshot, &[]), eye, (&sea, 0.0, 0.0), 0.1);
        };
        // Lying still, it leaves none.
        for _ in 0..10 {
            goes(&mut layer, 0.0);
        }
        assert!(layer.wakes[&NetId(7)].flecks.is_empty());
        for frame in 0..40 {
            goes(&mut layer, f64::from(frame) * 0.9);
        }
        let wake = &layer.wakes[&NetId(7)];
        assert!(wake.drawn.is_some());
        assert!((300..=FLECKS).contains(&wake.flecks.len()));
        // All of it is behind the bow, and the lines have run outward.
        let start = LocalFrame::at(Geodetic::from_degrees(34.0, -118.52, 0.0));
        let middle = LocalFrame::at(Geodetic::from_ecef(start.origin));
        let mut ocean = Ocean::calm(0.0);
        ocean.waves = waves(&swell_trains(), 0.6);
        let mesh = wake.mesh(&middle, &ocean, 0.0, DVec3::ZERO);
        let places: Vec<DVec3> = mesh
            .positions
            .iter()
            .map(|at| middle.direction_to_local(Vec3::from_array(*at).as_dvec3()))
            .collect();
        let widest = places.iter().map(|at| at.x.abs()).fold(0.0, f64::max);
        assert!((2.5..9.0).contains(&widest), "{widest} m wide");
        assert!(places.iter().all(|at| -at.z < 38.0 && at.y.abs() < 0.5));
        // It stops, and the water closes.
        for _ in 0..80 {
            goes(&mut layer, 35.1);
        }
        assert!(layer.wakes[&NetId(7)].flecks.is_empty());
        assert!(layer.wakes[&NetId(7)].drawn.is_none());
    }

    #[test]
    fn a_seaplane_leaves_two_trails_until_its_floats_are_out_of_the_water() {
        let mut ports = ClientPorts::null();
        let mut layer = WakeLayer::default();
        let sea = SeaDesc::default();
        let start = LocalFrame::at(Geodetic::from_degrees(34.0, -118.52, 0.0));
        let ground_drop = 2.1;
        let mut goes = |layer: &mut WakeLayer, along_m: f64, keel_m: f64| {
            let mut snapshot = at_sea(along_m);
            let there = Geodetic::from_ecef(snapshot.entities[0].transform.translation);
            snapshot.entities[0].transform = upright(Geodetic {
                height_m: keel_m + f64::from(ground_drop),
                ..there
            });
            snapshot.entities[0].appearance = Appearance::Figure {
                kind: StandIn::Seaplane,
                size: Vec3::new(11.0, 3.54, 8.3),
                color: [1.0; 4],
                ground_drop,
                dents: ow_session::Dents::NONE,
            };
            let eye = snapshot.entities[0].transform.translation;
            layer.update(&mut ports, (&snapshot, &[]), eye, (&sea, 0.0, 0.0), 0.1);
        };
        for frame in 0..20 {
            goes(&mut layer, f64::from(frame) * 1.5, -0.4);
        }
        let flecks = &layer.wakes[&NetId(7)].flecks;
        assert!(flecks.len() > 100, "{}", flecks.len());
        // The churn is behind each float and none of it between them.
        let churned = flecks.iter().filter(|fleck| fleck.drift == Vec3::ZERO);
        let aside: Vec<f64> = churned.map(|it| start.to_local(it.at).x).collect();
        assert!(aside.iter().any(|m| *m > 0.8) && aside.iter().any(|m| *m < -0.8));
        assert!(aside.iter().all(|m| (0.8..1.9).contains(&m.abs())));
        // Ten metres up it leaves nothing, and what it left fades.
        for frame in 20..100 {
            goes(&mut layer, f64::from(frame) * 1.5, 10.0);
        }
        assert!(layer.wakes.is_empty());
    }

    #[test]
    fn a_whale_that_falls_back_throws_up_a_splash() {
        let hull = |height_m: f64| Hull {
            id: NetId(3),
            at: upright(Geodetic::from_degrees(34.0, -118.52, height_m)),
            size: Vec3::new(5.0, 2.6, 12.5) * SWIMMER_FOAM,
            leaper_m: 12.5,
            floats_out_m: 0.0,
        };
        let mut wake = Wake::new(&hull(2.0));
        wake.splashes(&hull(0.4), 0.0, 0.2);
        assert!(wake.flecks.is_empty(), "it is still over the water");
        wake.follows(&hull(0.4), 0.2);
        wake.splashes(&hull(-0.9), 0.0, 0.2);
        let drops = wake
            .flecks
            .iter()
            .filter(|fleck| fleck.up_m_s > 0.0)
            .count();
        assert!(drops > 400, "{drops}");
        wake.ages(0.4);
        let highest = wake.flecks.iter().map(Fleck::flies_m).fold(0.0, f32::max);
        assert!((1.5..3.2).contains(&highest), "{highest} m high");
        wake.ages(1.8);
        assert!(wake.flecks.iter().all(|fleck| fleck.up_m_s <= 0.0));
    }
}
