//! The marks the player leaves on the ground: the tracks of tyres on earth and sand,
//! black lines where they slid on a road, footprints on the beach, and the prints of a
//! ridden horse's hooves. They wear away after a few minutes, or are gone with the next waves
//! that run over them. Fires and blasts scorch the ground under them for longer.

use crate::ClientPorts;
use crate::horse_mesh::horse_stride_m;
use crate::play::sound::Underfoot;
use crate::sea::sea_map;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, Transform};
use ow_ocean::{Strand, Swash};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderPort,
};
use ow_session::{Appearance, NetId, PlayerActivity, PlayerStatus, Snapshot, StandIn};
use ow_terrain::Ground;
use std::collections::BTreeMap;
use std::f64::consts::TAU;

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
/// The front and the back of a hoof's print: where each begins and ends along the hoof,
/// from the middle toward the heel, and how wide it is at either end, in metres.
const HOOF_M: [(f64, f64, f64, f64); 2] = [(-0.075, -0.02, 0.06, 0.13), (-0.02, 0.06, 0.13, 0.1)];
/// How far beside the middle of a horse its hooves come down, as a share of its width, and
/// how far behind the middle the fore and the hind ones do, as shares of its length.
const HOOF_ASIDE: f64 = 0.24;
const HOOVES_BEHIND: [f64; 2] = [-0.2, 0.24];
/// The colour of each mark, as linear red, green and blue, and how much of what is
/// under it it hides.
const ON_EARTH: [f32; 4] = [0.17, 0.12, 0.07, 0.6];
const ON_SAND: [f32; 4] = [0.2, 0.155, 0.1, 0.5];
const ON_WET_SAND: [f32; 4] = [0.05, 0.036, 0.024, 0.62];
const ON_ROAD: [f32; 4] = [0.008, 0.008, 0.009, 0.6];
/// The colour of scorched ground, and how much of what is under it that hides where it is
/// blackest.
const SCORCHED: [f32; 4] = [0.006, 0.005, 0.0045, 0.82];
/// How many ways soot goes out from where something burnt, how far it is as black as it
/// gets, as a share of the way, and how far the ways reach, as shares of the middling one.
const SOOT_WAYS: usize = 26;
const BLACK_WITHIN: f64 = 0.4;
const SOOT_REACHES: (f64, f64) = (0.6, 1.25);
/// How far from it a blast scorches the ground, in metres for a joule to the third part.
const BLAST_SCORCHES_M: f64 = 0.016;
/// How long something burns before the ground under it is scorched, in seconds, and how
/// near to a scorched place another fire adds nothing, in metres.
const SCORCHES_AFTER_S: f64 = 6.0;
const SCORCHED_ALREADY_M: f64 = 1.5;
/// How high over the ground a tree may burn and still scorch it, in metres, and how far
/// off a fire may be from the eye.
const SCORCHES_FROM_M: f64 = 40.0;
const SCORCHES_SEEN_M: f64 = 250.0;
/// How long the ground stays scorched, in seconds.
const SCORCHED_S: f64 = 1200.0;
/// How high over the still sea a mark may be for waves to be looked for there, in metres, how
/// often that is done, in seconds, how much of a mark one wave leaves, and how little is
/// nothing.
const WAVES_REACH_M: f64 = 3.0;
const WASHED_EVERY_S: f64 = 0.1;
const WAVE_LEAVES: f32 = 0.3;
const LEAST_LEFT: f32 = 0.1;
/// Sand that a wave was on within so many seconds is still dark, and that is looked for in
/// steps of so many.
const DARK_FOR_S: f64 = 24.0;
const DARK_STEP_S: f64 = 1.5;
/// Others leave prints within so many metres of the eye, and no more of them than this, on
/// sand no higher over the sea than this, in metres.
const OTHERS_WITHIN_M: f64 = 30.0;
const MOST_OTHERS: usize = 8;
const BEACH_UP_TO_M: f64 = 4.0;
/// How far one of them goes from one print to the next, in metres: people, and dogs, whose
/// paws are so much smaller than feet.
const STEP_M: f64 = 0.72;
const DOG_STEP_M: f64 = 0.36;
const PAW_SHARE: f64 = 0.35;
/// The marks drawn as one thing, and the most such things: the oldest goes first.
const IN_A_PATCH: usize = 60;
const MOST_PATCHES: usize = 40;
/// How long marks last, and over how much of the end of that they fade, in seconds,
/// in how many steps.
const LASTS_S: f64 = 240.0;
const FADES_S: f64 = 40.0;
const FADES_IN: f64 = 20.0;
/// Stands for the step of marks that are not yet drawn as they are now.
const TO_DRAW: u32 = u32::MAX;

/// The height of the ground at a latitude and longitude in radians, in metres above
/// the ellipsoid, where it is known.
type GroundM<'a> = &'a dyn Fn(f64, f64) -> Option<f64>;

/// Whether a place, in Earth-centred metres, is on a road, a path or a pavement.
type IsPaved<'a> = &'a dyn Fn(DVec3) -> bool;

/// A flat four-sided mark: its corners in Earth-centred metres, and the colour of each.
type Mark = ([DVec3; 4], [[f32; 4]; 4]);

/// Where the waves may get at a mark.
#[derive(Debug, Clone, Copy)]
struct AtSea {
    /// How high the sand is there, in metres above the ellipsoid.
    height_m: f64,
    strand: Strand,
    /// Whether there is water over it now.
    is_covered: bool,
}

/// A mark that lies on the ground.
#[derive(Debug)]
struct Laid {
    mark: Mark,
    /// How much of it the waves have left, 0 to 1.
    left: f32,
    at_sea: Option<AtSea>,
}

/// The sea by the marks: its waves on the sand, what its clock shows, in seconds, and how
/// high it stands without them, in metres above the ellipsoid.
pub(crate) type Shore = (Swash, f64, f64);

/// Marks drawn as one.
#[derive(Debug)]
struct Patch {
    marks: Vec<Laid>,
    /// When the newest was made, by the layer's own clock, in seconds.
    newest_s: f64,
    /// How long after that they are gone, in seconds.
    lasts_s: f64,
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
    /// Where each of the others last left a print, and how many they left.
    others: BTreeMap<NetId, (DVec3, u32)>,
    /// The sea, while its waves run up any sand near, and when it was last looked at what it
    /// has washed away, by the layer's own clock, in seconds.
    shore: Option<Shore>,
    washed_s: f64,
    /// How many half strides the ridden horse has gone, and where it was.
    ridden: Option<(f64, DVec3)>,
    /// Where something burns or burnt, in Earth-centred metres, when that was first seen,
    /// and whether the ground there is scorched.
    burnt: Vec<(DVec3, f64, bool)>,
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
    /// Lays a mark that is gone after so many seconds.
    fn lay(&mut self, mark: Mark, lasts_s: f64) {
        let full = self.patches.last().is_none_or(|patch| {
            let fades = patch.faded > 0 && patch.faded != TO_DRAW;
            patch.marks.len() >= IN_A_PATCH || fades || patch.lasts_s != lasts_s
        });
        if full {
            self.patches.push(Patch {
                marks: Vec::with_capacity(IN_A_PATCH),
                newest_s: self.seconds,
                lasts_s,
                faded: 0,
                drawn: None,
            });
        }
        let at_sea = self.at_sea(mark.0[0]);
        if let Some(patch) = self.patches.last_mut() {
            patch.marks.push(Laid {
                mark,
                left: 1.0,
                at_sea,
            });
            patch.newest_s = self.seconds;
            patch.faded = TO_DRAW;
        }
    }

    /// Where the waves get at a mark with a corner at `at`, if they may.
    fn at_sea(&self, at: DVec3) -> Option<AtSea> {
        let (waves, _, level_m) = self.shore?;
        let place = Geodetic::from_ecef(at);
        let height_m = place.height_m - LIES_M;
        let (east_m, north_m) = sea_map(place);
        (height_m - level_m < WAVES_REACH_M).then(|| AtSea {
            height_m,
            strand: Strand::new(&waves.surf, east_m, north_m),
            is_covered: false,
        })
    }

    /// Whether sand at `at` is dark from a wave that was there a little while ago.
    fn is_wet(&self, at: DVec3) -> bool {
        let Some(((waves, seconds, level_m), place)) = self.shore.zip(self.at_sea(at)) else {
            return false;
        };
        let steps = (DARK_FOR_S / DARK_STEP_S) as u32;
        (0..steps)
            .map(|step| seconds - f64::from(step) * DARK_STEP_S)
            .any(|then| waves.at(&place.strand, then).edge_m > place.height_m - level_m)
    }

    /// Has the waves that run up the sand by now take what lies there: no mark is seen through
    /// the water, little of it is left after a wave, and nothing where the sea stays.
    fn wash(&mut self) {
        let Some((waves, seconds, level_m)) = self.shore else {
            return;
        };
        if (0.0..WASHED_EVERY_S).contains(&(self.seconds - self.washed_s)) {
            return;
        }
        self.washed_s = self.seconds;
        for patch in &mut self.patches {
            let mut is_changed = false;
            patch.marks.retain_mut(|laid| {
                let Some(place) = &mut laid.at_sea else {
                    return true;
                };
                let over_m = place.height_m - level_m;
                let is_covered = waves.at(&place.strand, seconds).edge_m > over_m;
                if is_covered != place.is_covered {
                    is_changed = true;
                    place.is_covered = is_covered;
                    if is_covered {
                        laid.left *= WAVE_LEAVES;
                    }
                }
                let stays = over_m > 0.0 && laid.left > LEAST_LEFT;
                is_changed |= !stays;
                stays
            });
            if is_changed {
                patch.faded = TO_DRAW;
            }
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
                            self.lay(([left, right, to[1], to[0]], [color; 4]), LASTS_S);
                        }
                    }
                }
                _ => *track = edge,
            }
        }
    }

    /// Leaves the prints of a fore and a hind hoof for every half stride of the horse the
    /// player rides, on either side in turn.
    fn step(&mut self, status: &PlayerStatus, snapshot: &Snapshot, ground_m: GroundM<'_>) {
        let ridden = snapshot.entities.iter().find_map(|entity| {
            let Appearance::Figure { kind, size, .. } = entity.appearance else {
                return None;
            };
            let is_it = Some(entity.id) == status.follow && kind == StandIn::Horse;
            is_it.then_some((entity.transform, size))
        });
        let Some((transform, size)) = ridden else {
            self.ridden = None;
            return;
        };
        let now = transform.translation;
        let (halves, was) = self.ridden.unwrap_or((0.0, now));
        let went_m = was.distance(now);
        let half_m = f64::from(horse_stride_m(status.speed_m_s.abs())) * 0.5;
        let gone = halves + went_m / half_m.max(0.1);
        self.ridden = Some((gone, now));
        if gone.floor() == halves.floor() || went_m > PUT_ELSEWHERE_M {
            return;
        }
        let color = match status.ground {
            Ground::Paved => return,
            Ground::Earth => ON_EARTH,
            Ground::Sand => ON_SAND,
        };
        let is_left = (gone.floor() * 0.5).fract() == 0.0;
        let side = if is_left { -1.0 } else { 1.0 };
        let aside = f64::from(size.x) * HOOF_ASIDE * side;
        for behind in HOOVES_BEHIND.map(|share| f64::from(size.z) * share) {
            for (front, back, wide_front, wide_back) in HOOF_M {
                let corners = [
                    (aside - wide_back * 0.5, behind + back),
                    (aside + wide_back * 0.5, behind + back),
                    (aside + wide_front * 0.5, behind + front),
                    (aside - wide_front * 0.5, behind + front),
                ]
                .map(|(x, z)| {
                    let own = DVec3::new(x, 0.0, z).as_vec3();
                    let at = now + transform.rotation.rotate(own).as_dvec3();
                    on_ground(at, f64::from(size.y) * 0.5 + TOUCHES_WITHIN_M, ground_m)
                });
                if let [Some(a), Some(b), Some(c), Some(d)] = corners {
                    self.lay(([a, b, c, d], [color; 4]), LASTS_S);
                }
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
        self.print(&entity.transform, status.footsteps, 1.0, ground_m);
    }

    /// Leaves one footprint of whoever is at `at`, on either side in turn, so large against
    /// that of a grown person.
    fn print(&mut self, at: &Transform, number: u32, large: f64, ground_m: GroundM<'_>) {
        let turned = |x: f64, z: f64| {
            let own = (DVec3::new(x, 0.0, z) * large).as_vec3();
            at.translation + at.rotation.rotate(own).as_dvec3()
        };
        let side = if number.is_multiple_of(2) { -1.0 } else { 1.0 };
        let middle = FOOT_ASIDE_M * side;
        let color = if self.is_wet(at.translation) {
            ON_WET_SAND
        } else {
            ON_SAND
        };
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
                self.lay(([a, b, c, d], [color; 4]), LASTS_S);
            }
        }
    }

    /// Leaves the prints of everyone else who walks on the beach near `eye`, and of dogs.
    fn others_walk(
        &mut self,
        own: Option<NetId>,
        snapshot: &Snapshot,
        eye: DVec3,
        (ground_m, is_paved): (GroundM<'_>, IsPaved<'_>),
    ) {
        let Some((_, _, level_m)) = self.shore else {
            self.others.clear();
            return;
        };
        let mut near: Vec<(f64, NetId, Transform, bool)> = snapshot
            .entities
            .iter()
            .filter(|entity| Some(entity.id) != own)
            .filter_map(|entity| {
                let is_dog = match entity.appearance {
                    Appearance::Figure { kind, .. } => match kind {
                        StandIn::Person => false,
                        StandIn::Dog => true,
                        _ => return None,
                    },
                    _ => return None,
                };
                let away_m = entity.transform.translation.distance(eye);
                (away_m < OTHERS_WITHIN_M).then_some((away_m, entity.id, entity.transform, is_dog))
            })
            .collect();
        near.sort_by(|one, other| one.0.total_cmp(&other.0));
        near.truncate(MOST_OTHERS);
        self.others
            .retain(|id, _| near.iter().any(|(_, one, ..)| one == id));
        for (_, id, at, is_dog) in near {
            let now = at.translation;
            let (was, number) = self.others.get(&id).copied().unwrap_or((now, 0));
            let step_m = if is_dog { DOG_STEP_M } else { STEP_M };
            let went_m = was.distance(now);
            if self.others.contains_key(&id) && went_m < step_m {
                continue;
            }
            self.others.insert(id, (now, number.wrapping_add(1)));
            let place = Geodetic::from_ecef(now);
            let is_on_beach = ground_m(place.latitude_rad, place.longitude_rad)
                .is_some_and(|sand_m| (0.0..BEACH_UP_TO_M).contains(&(sand_m - level_m)));
            if (step_m..PUT_ELSEWHERE_M).contains(&went_m) && is_on_beach && !is_paved(now) {
                let large = if is_dog { PAW_SHARE } else { 1.0 };
                self.print(&at, number, large, ground_m);
            }
        }
    }

    /// Something went off at `at`, in Earth-centred metres, with so many joules.
    pub(crate) fn goes_off(&mut self, at: DVec3, energy_j: f64, ground_m: GroundM<'_>) {
        self.scorch(at, energy_j.max(0.0).cbrt() * BLAST_SCORCHES_M, ground_m);
    }

    /// Scorches the ground under what burns near `eye`: where each is, in Earth-centred
    /// metres, and how far about it the ground is burnt, in metres.
    pub(crate) fn burn(
        &mut self,
        fires: impl Iterator<Item = (DVec3, f64)>,
        eye: DVec3,
        ground_m: GroundM<'_>,
    ) {
        let now_s = self.seconds;
        self.burnt
            .retain(|(_, seen_s, _)| now_s - seen_s < SCORCHED_S);
        for (at, reach_m) in fires.filter(|(at, _)| at.distance(eye) < SCORCHES_SEEN_M) {
            let known = self
                .burnt
                .iter_mut()
                .find(|(place, ..)| place.distance(at) < SCORCHED_ALREADY_M);
            match known {
                Some((_, seen_s, scorched)) => {
                    if *scorched || now_s - *seen_s < SCORCHES_AFTER_S {
                        continue;
                    }
                    *scorched = true;
                    self.scorch(at, reach_m, ground_m);
                }
                None => self.burnt.push((at, now_s, false)),
            }
        }
    }

    /// Blackens the ground about `at`, in Earth-centred metres, as far as `reach_m`
    /// metres and thinner outward.
    fn scorch(&mut self, at: DVec3, reach_m: f64, ground_m: GroundM<'_>) {
        let place = Geodetic::from_ecef(at);
        let frame = LocalFrame::at(place);
        let mut rng = SeededRng::new(place.latitude_rad.to_bits() ^ place.longitude_rad.to_bits());
        let ways: Vec<(DVec3, f64)> = (0..SOOT_WAYS)
            .map(|way| {
                let (sin, cos) = (way as f64 / SOOT_WAYS as f64 * TAU).sin_cos();
                let far_m = reach_m * rng.range(SOOT_REACHES.0, SOOT_REACHES.1);
                (DVec3::new(cos, 0.0, sin), far_m)
            })
            .collect();
        let laid = |way: usize, share: f64| {
            let (toward, far_m) = ways.get(way % SOOT_WAYS)?;
            let at = frame.to_world(*toward * (far_m * share));
            on_ground(at, SCORCHES_FROM_M, ground_m)
        };
        let Some(middle) = on_ground(at, SCORCHES_FROM_M, ground_m) else {
            return;
        };
        let [red, green, blue, _] = SCORCHED;
        let thin = [red, green, blue, 0.0];
        for way in 0..SOOT_WAYS {
            let near = [laid(way, BLACK_WITHIN), laid(way + 1, BLACK_WITHIN)];
            let far = [laid(way, 1.0), laid(way + 1, 1.0)];
            if let ([Some(a), Some(b)], [Some(c), Some(d)]) = (near, far) {
                self.lay(([a, b, d, c], [SCORCHED, SCORCHED, thin, thin]), SCORCHED_S);
            }
            // The black middle, two ways at a time.
            if way.is_multiple_of(2)
                && let ([Some(a), Some(b)], Some(c)) = (near, laid(way + 2, BLACK_WITHIN))
            {
                self.lay(([middle, a, b, c], [SCORCHED; 4]), SCORCHED_S);
            }
        }
    }

    /// Shows the marks, with those made since the last frame, `dt` seconds ago.
    /// `underfoot` is what the player walks on, and `shore` the sea while its waves run up any
    /// sand near `eye`. `is_paved` is asked for each wheel.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        (status, snapshot): (Option<&PlayerStatus>, &Snapshot),
        (underfoot, eye, shore): (Underfoot, DVec3, Option<Shore>),
        dt: f64,
        (ground_m, is_paved): (GroundM<'_>, IsPaved<'_>),
    ) {
        let dt = dt.clamp(0.0, 1.0);
        self.seconds += dt;
        self.shore = shore;
        let wheels = status.and_then(|status| Some((status, on_wheels(status, snapshot)?)));
        if let Some((status, on)) = wheels {
            self.roll(status, &on, dt, (ground_m, is_paved));
        } else {
            (self.tracks, self.was, self.before) = ([None; 2], None, None);
        }
        if let Some(status) = status {
            self.walk(status, snapshot, underfoot, ground_m);
            self.step(status, snapshot, ground_m);
        }
        let own = status.and_then(|status| status.follow);
        self.others_walk(own, snapshot, eye, (ground_m, is_paved));
        self.wash();
        self.draw(ports.render.as_mut());
    }

    fn draw(&mut self, render: &mut dyn RenderPort) {
        let over = self.patches.len().saturating_sub(MOST_PATCHES);
        let seconds = self.seconds;
        let mut index = 0;
        self.patches.retain_mut(|patch| {
            index += 1;
            let is_fresh = seconds - patch.newest_s < patch.lasts_s;
            let stays = index > over && is_fresh && !patch.marks.is_empty();
            if !stays {
                patch.erase(render);
            }
            stays
        });
        for patch in &mut self.patches {
            let left = ((patch.newest_s + patch.lasts_s - seconds) / FADES_S).clamp(0.0, 1.0);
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
        let Some(Laid {
            mark: ([first, ..], _),
            ..
        }) = self.marks.first()
        else {
            return;
        };
        let frame = LocalFrame::at(Geodetic::from_ecef(*first));
        let mut mesh = MeshData::default();
        for laid in &self.marks {
            // Nothing of it is seen through the water.
            if laid.at_sea.is_some_and(|place| place.is_covered) {
                continue;
            }
            let ((corners, colors), strong) = (&laid.mark, strong * laid.left);
            let base = mesh.positions.len() as u32;
            for (corner, [red, green, blue, hides]) in corners.iter().zip(colors) {
                let at = frame.to_local(*corner).as_vec3();
                mesh.positions.push(at.to_array());
                mesh.normals.push([0.0, 1.0, 0.0]);
                mesh.colors.push([*red, *green, *blue, hides * strong]);
            }
            mesh.indices
                .extend([0, 1, 2, 0, 2, 3].map(|corner| base + corner));
        }
        if mesh.positions.is_empty() {
            return;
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
        shore: Option<Shore>,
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
                shore: None,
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
                    guise: None,
                }],
            };
            self.layer.update(
                &mut self.ports,
                (Some(&self.status), &snapshot),
                (Underfoot::Sand, at, self.shore),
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
    fn what_burns_and_what_goes_off_scorches_the_ground_once() {
        let mut scene = Scene::new(Ground::Paved, PlayerActivity::OnFoot);
        let crown = scene.frame.to_world(DVec3::new(3.0, 6.0, 0.0));
        let ground = |_, _| Some(5.0);
        let burn = |scene: &mut Scene, seconds: f64| {
            scene.layer.seconds += seconds;
            let fires = [(crown, 2.0)].into_iter();
            scene.layer.burn(fires, crown, &ground);
            scene.marks()
        };
        assert_eq!(burn(&mut scene, 0.0), 0);
        let scorched = burn(&mut scene, SCORCHES_AFTER_S);
        assert!(scorched > SOOT_WAYS, "{scorched}");
        assert_eq!(burn(&mut scene, 10.0), scorched);
        scene.layer.goes_off(crown, 1.2e7, &ground);
        assert_eq!(scene.marks(), scorched * 2);
        let reaches_m = scene.layer.patches.iter().flat_map(|patch| &patch.marks);
        let reaches_m = reaches_m
            .flat_map(|laid| &laid.mark.0)
            .map(|at| scene.frame.to_local(*at) - DVec3::new(3.0, 0.0, 0.0))
            .fold(0.0, |far: f64, at| far.max(at.length()));
        assert!((3.0..5.0).contains(&reaches_m), "{reaches_m}");
        // It outlasts tracks, and wears away in the end.
        scene.layer.seconds += LASTS_S * 2.0;
        scene.layer.draw(scene.ports.render.as_mut());
        assert_eq!(scene.marks(), scorched * 2);
        scene.layer.seconds += SCORCHED_S;
        scene.layer.draw(scene.ports.render.as_mut());
        assert_eq!(scene.marks(), 0);
    }

    #[test]
    fn a_ridden_horse_leaves_the_prints_of_its_hooves_except_on_a_road() {
        for (ground, leaves) in [
            (Ground::Earth, true),
            (Ground::Sand, true),
            (Ground::Paved, false),
        ] {
            let mut scene = Scene::new(ground, PlayerActivity::Driving);
            for step in 0..=240 {
                scene.at(f64::from(step) * 0.1, 6.0, StandIn::Horse);
            }
            // Two hooves, each of two parts, for every half stride.
            let halves = (24.0 / (f64::from(horse_stride_m(6.0)) * 0.5)).floor() as usize;
            let expected = if leaves { halves * 4 } else { 0 };
            assert!(halves > 8);
            assert!(scene.marks().abs_diff(expected) <= 4 * usize::from(leaves));
        }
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

    #[test]
    fn waves_take_the_prints_they_run_over_and_leave_those_higher_up() {
        let waves = Swash {
            surf: ow_ocean::SurfRules::default(),
            from_s: 0.0,
            wave_m: 0.6,
        };
        let highest_m = waves.highest_m();
        // The sand is at 5 m: just over the still sea, then higher than any wave gets, and
        // then with the tide over it.
        for (over_m, stays) in [(0.05, false), (highest_m + 0.1, true), (-0.2, false)] {
            let mut scene = Scene::new(Ground::Sand, PlayerActivity::OnFoot);
            scene.shore = Some((waves, 0.0, 5.0 - over_m));
            for step in 0..60 {
                scene.status.footsteps = step / 20;
                scene.at(f64::from(step) * 0.05, 3.0, StandIn::Person);
            }
            for tick in 0..60 * 60 {
                scene.shore = Some((waves, f64::from(tick) * DT, 5.0 - over_m));
                scene.at(3.0, 0.0, StandIn::Person);
            }
            let expected = if stays { 4 } else { 0 };
            assert_eq!(scene.marks(), expected, "{over_m} m over the sea");
            assert_eq!(scene.layer.patches.is_empty(), !stays);
        }
    }

    #[test]
    fn a_print_is_hidden_under_the_first_wave_and_faint_after_it() {
        let waves = Swash {
            surf: ow_ocean::SurfRules::default(),
            from_s: 0.0,
            wave_m: 0.6,
        };
        let mut scene = Scene::new(Ground::Sand, PlayerActivity::OnFoot);
        scene.shore = Some((waves, 0.0, 4.9));
        for step in 0..40 {
            scene.status.footsteps = step / 20;
            scene.at(f64::from(step) * 0.05, 3.0, StandIn::Person);
        }
        let (mut hidden, mut faint) = (false, false);
        for tick in 0..60 * 40 {
            scene.shore = Some((waves, f64::from(tick) * DT, 4.9));
            scene.at(2.0, 0.0, StandIn::Person);
            for laid in scene.layer.patches.iter().flat_map(|patch| &patch.marks) {
                let is_covered = laid.at_sea.is_some_and(|place| place.is_covered);
                hidden |= is_covered;
                faint |= !is_covered && laid.left < 0.5;
            }
        }
        assert!(hidden && faint);
    }

    #[test]
    fn others_and_their_dogs_leave_prints_on_the_beach() {
        let waves = Swash {
            surf: ow_ocean::SurfRules::default(),
            from_s: 0.0,
            wave_m: 0.3,
        };
        for (kind, level_m, expected) in [
            (StandIn::Person, 2.0, 8..=14),
            (StandIn::Dog, 2.0, 18..=28),
            (StandIn::Person, -20.0, 0..=0),
        ] {
            let mut scene = Scene::new(Ground::Sand, PlayerActivity::OnFoot);
            scene.shore = Some((waves, 0.0, level_m));
            // The one seen is not the player.
            scene.status.follow = Some(NetId(9));
            for step in 0..100 {
                scene.at(f64::from(step) * 0.05, 1.4, kind);
            }
            let marks = scene.marks();
            assert!(expected.contains(&marks), "{kind:?}: {marks}");
        }
    }
}
