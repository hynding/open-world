//! The legs of somebody on their feet: each foot stays where it is put, rolls from the heel to
//! the toes as they go over it, and the knees and hips follow from where the feet are.
//!
//! Lengths are those of a body as tall as bodies are made, unless they are in the world.

use super::mesh::{ANKLE_M, SHIN_M, THIGH_M};
use super::pose::{Frames, HIP_OUT_M, Joint, Pose, mix};
use crate::gait::{Does, Feet, Footing, Gait, Going, Home, through, two_bones};
use ow_math::{DVec3, Quat, Vec3};
use ow_session::StandIn;
use std::f32::consts::{PI, TAU};

/// The speeds between which a walk becomes a run, and a run a sprint, in metres per second.
const RUNS_FROM_M_S: (f32, f32) = (1.9, 3.2);
/// How much of a stride each foot stands on the ground, and the longest way that a body goes over
/// a foot, in metres, walking and running.
const STANDS_FOR: (f32, f32) = (0.61, 0.32);
const GOES_OVER_M: (f32, f32) = (0.95, 0.8);
/// How much of that way is before the body when the foot is set down, walking and running.
const AHEAD: (f32, f32) = (0.42, 0.34);
/// How far from the middle the feet are set down, walking and running, in metres.
const TRACK_M: (f32, f32) = (0.085, 0.045);
/// How long a step on the spot takes, in seconds, and how far off a foot is before it is taken:
/// in metres and in radians.
const STEPS_S: f32 = 0.34;
const STRAYS: (f32, f32) = (0.085, 0.42);
/// How far through the way of a foot somebody is who sets out, as a share of a stride: the other
/// foot is under them, as it is in the middle of a step.
const SETS_OUT: f32 = 0.15;
/// How far from its place a foot stays at most, in metres.
const REACH_M: f32 = 0.78;
/// How long strides aside and back are, as shares of one ahead, and how much of the way is before
/// whoever goes back when a foot is set down.
const SHORTER: (f32, f32) = (0.8, 0.66);
/// How much shorter strides are for each part that the way goes up or down.
const SHORTER_UPHILL: f32 = 0.9;
const AHEAD_GOING_BACK: f32 = 0.56;
/// How far ahead of the ankle the toes end, in metres.
pub(super) const TOES_M: f32 = 0.19;
/// How far the legs turn toward where somebody goes who goes aside, in radians.
const ASIDE_TURNS_RAD: f32 = 0.9;

/// How far up the toes are as the heel comes down, and how far down as they push off, walking
/// and running, and how far down on the way, in radians.
const HEEL_FIRST_RAD: (f32, f32) = (0.33, 0.12);
const PUSHES_RAD: (f32, f32) = (0.8, 0.95);
const HANGS_RAD: (f32, f32) = (0.3, 0.75);
/// The share of its time on the ground after which a foot is flat, and after which its heel
/// comes up, walking and running.
const FLAT_FROM: f32 = 0.16;
const HEEL_UP_FROM: (f32, f32) = (0.5, 0.35);
/// How high the foot is carried over the ground, walking, running and stepping on the spot, in
/// metres.
const LIFTS_M: (f32, f32) = (0.045, 0.3);
const STEPS_UP_M: f32 = 0.07;
/// How far behind the ankle the heel is that a foot rolls over, and how far ahead the ball.
const HEEL_M: f32 = 0.05;
const BALL_M: f32 = 0.13;

/// How much lower the hips are of somebody who walks and who runs than of somebody who stands,
/// and how far they go up and down with each step, in metres.
const LOWER_M: (f32, f32) = (0.022, 0.055);
const BOBS_M: (f32, f32) = (0.008, 0.032);
/// The most that a foot out of reach pulls the hips down, in metres, and how much room the knee
/// of a leg on its way has.
const PULLS_MOST_M: f32 = 0.2;
const KNEE_ROOM_M: f32 = 0.12;
/// How much of a leg is used at most, so that no knee is quite straight.
const STRETCHED: f32 = 0.997;
/// How quickly the hips follow when somebody goes up or down at once, keeps low or comes up,
/// and shift over a foot, per second.
const RIDES_PER_S: f32 = 11.0;
const LOWERS_PER_S: f32 = 8.0;
const SHIFTS_PER_S: f32 = 7.0;
/// How far the hips lag at most when the body is suddenly higher or lower, in metres.
const LAGS_MOST_M: f32 = 0.4;
/// How much of the way to the foot that stands the hips shift, and the most, in metres.
const SHIFTS: f32 = 0.35;
const SHIFTS_MOST_M: f32 = 0.06;

/// Slower than this, in metres per second, for so many seconds, somebody stands.
const STANDS_M_S: f32 = 0.1;
const STANDS_AFTER_S: f32 = 0.04;
/// How quickly what the feet know of the speed and of turning follows, per second.
const FOLLOWS_PER_S: f32 = 14.0;
/// How much farther ahead somebody leans for each part that the way goes up.
const UPHILL_RAD: f32 = 0.3;

/// Whoever goes up or down so much faster than they just did, in metres per second, and the other
/// number times as fast as they go on, for so many seconds, is in the air: no stair or slope
/// does that. How quickly what they just did follows, per second.
const FLIES_M_S: (f32, f32) = (1.3, 0.2);
const CLIMBS_FOLLOW_PER_S: f32 = 7.0;
const FLIES_AFTER_S: f32 = 0.045;
/// Slower down than this they have landed, if they came down faster than the other number.
const LANDED_M_S: (f32, f32) = (0.4, 1.0);
/// How quickly whoever is in the air goes down faster, in metres per second squared, and how far
/// over where that would have them, in metres, they are who are not in it.
const FALLS_M_S2: f32 = 9.8;
const HELD_M: f32 = 0.14;
/// How quickly the legs are drawn up and put down again, per second.
const DRAWS_UP_PER_S: (f32, f32) = (9.0, 14.0);
/// How far the knees give way for each metre per second somebody comes down with, and the most,
/// in metres.
const GIVES_M: (f32, f32) = (0.05, 0.3);

/// Whether somebody of a kind is on their feet and goes as others do.
pub(super) fn is_afoot(kind: StandIn) -> bool {
    matches!(
        kind,
        StandIn::Person
            | StandIn::Guarding
            | StandIn::Strumming
            | StandIn::Drumming
            | StandIn::BearingFlag
            | StandIn::Placard
            | StandIn::Gowned
            | StandIn::Ghost
            | StandIn::Witch
            | StandIn::Beekeeper
            | StandIn::Crouching
    )
}

/// How somebody went since the last time.
#[derive(Debug, Clone, Copy)]
pub(super) struct Went {
    /// Where the middle between their feet is, in the world, and which way they face.
    pub(super) at: DVec3,
    pub(super) rotation: Quat,
    /// How far they went by themselves and how far what they stand on took them, in metres.
    pub(super) walked_m: DVec3,
    pub(super) carried_m: DVec3,
    /// How long that took, in seconds.
    pub(super) dt: f32,
    /// How large they are and how far apart their hips, as shares of a body as it is made.
    pub(super) size: f32,
    pub(super) wide: f32,
    /// How long their stride is, in metres in the world.
    pub(super) stride_m: f32,
}

/// The feet of somebody, and what follows them.
#[derive(Debug, Clone, Copy)]
pub(super) struct Steps {
    pub(super) feet: Feet<2>,
    velocity_m_s: Vec3,
    turns_rad_s: f32,
    /// Which way they faced, and where they were.
    faced: Option<(Quat, DVec3)>,
    /// For how long they have stood, in seconds.
    stood_s: f32,
    /// How high the hips are but for what the feet do, and how far over that they are because
    /// the body went down at once.
    hips_m: f32,
    lags_m: f32,
    /// How far the hips are to the right and behind.
    off_m: (f32, f32),
    /// Whether they are in the air, how fast they came down there, in metres per second, and for
    /// how long they have gone up, or down if it is less than 0, like somebody who is.
    pub(super) flies: bool,
    down_m_s: f32,
    flew_s: f32,
    /// How fast they went up before, and how much their legs are drawn up.
    climbs_m_s: f32,
    drawn_up: f32,
    /// How fast they would go up by now if nothing held them, how far over that they are, and how
    /// long and how far up they have gone since they seemed to leave the ground.
    falls_m_s: f32,
    held_m: f32,
    air_s: f32,
    rose_m: f32,
}

impl Default for Steps {
    fn default() -> Self {
        Self {
            feet: Feet::default(),
            velocity_m_s: Vec3::ZERO,
            turns_rad_s: 0.0,
            faced: None,
            stood_s: STANDS_AFTER_S,
            hips_m: 0.0,
            lags_m: 0.0,
            off_m: (0.0, 0.0),
            flies: false,
            down_m_s: 0.0,
            flew_s: 0.0,
            falls_m_s: 0.0,
            held_m: 0.0,
            air_s: 0.0,
            rose_m: 0.0,
            climbs_m_s: 0.0,
            drawn_up: 0.0,
        }
    }
}

fn side_of(index: usize) -> f32 {
    if index == 0 { -1.0 } else { 1.0 }
}

fn ramp(from: f32, to: f32, at: f32) -> f32 {
    let share = ((at - from) / (to - from)).clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

/// How a foot rolls and is carried.
struct Rolls {
    /// How much they run, from 0 to 1.
    runs: f32,
    /// How much the foot points where they go: 1 ahead, -1 behind.
    along: f32,
    /// How much of a whole step this is: slow ones are small.
    moves: f32,
}

impl Rolls {
    /// How far the toes are up as the foot comes down, and how far as it leaves the ground.
    fn ends_rad(&self) -> (f32, f32) {
        let ahead = self.along.max(0.0);
        let lands = mix(HEEL_FIRST_RAD.0, HEEL_FIRST_RAD.1, self.runs) * self.along;
        let leaves = -mix(PUSHES_RAD.0, PUSHES_RAD.1, self.runs) * mix(0.3, 1.0, ahead);
        (lands * self.moves, leaves * self.moves)
    }

    /// How far the toes are up, in radians, and how high the foot is over the ground.
    fn at(&self, does: Does) -> (f32, f32) {
        let (lands, leaves) = self.ends_rad();
        match does {
            Does::Rests => (0.0, 0.0),
            Does::Stands(share) => {
                let from = mix(HEEL_UP_FROM.0, HEEL_UP_FROM.1, self.runs);
                let up = ((share - from) / (1.0 - from)).clamp(0.0, 1.0);
                let down = 1.0 - ramp(0.0, FLAT_FROM, share);
                (lands * down + leaves * up * up, 0.0)
            }
            Does::Swings(share) => {
                let hangs = -mix(HANGS_RAD.0, HANGS_RAD.1, self.runs) * self.moves;
                let pitch = if share < 0.45 {
                    mix(leaves, hangs, ramp(0.0, 0.45, share))
                } else {
                    mix(hangs, lands, ramp(0.45, 0.92, share))
                };
                // The heel of a runner comes up behind.
                let lifts_m = mix(LIFTS_M.0, LIFTS_M.1, self.runs) * mix(0.5, 1.0, self.moves);
                let early = share.powf(mix(1.0, 0.8, self.runs));
                (pitch, lifts_m * (early * PI).sin().max(0.0))
            }
            Does::Steps(share) => {
                let arch = (share * PI).sin();
                (-0.35 * arch * (1.0 - share), STEPS_UP_M * arch)
            }
        }
    }
}

/// How far ahead of where the ankle of a flat foot is, and how high, the ankle of one is whose
/// toes are so far up: it rolls over its heel or its ball.
fn rolled(pitch_rad: f32) -> (f32, f32) {
    let ahead_m = if pitch_rad > 0.0 { HEEL_M } else { -BALL_M };
    let (sin, cos) = pitch_rad.sin_cos();
    (
        ahead_m * cos - ANKLE_M * sin - ahead_m,
        ANKLE_M * cos + ahead_m * sin,
    )
}

impl Steps {
    /// Forgets where the feet were.
    pub(super) fn lift(&mut self) {
        *self = Self::default();
    }

    /// How much shorter strides are for the way they go: nobody goes back or aside with as long
    /// ones as ahead, nor up a hill or some stairs.
    pub(super) fn shortens(&self) -> f32 {
        let Some((faced, _)) = self.faced else {
            return 1.0;
        };
        let climbs = 1.0 / (1.0 + self.feet.slope().abs() * SHORTER_UPHILL);
        let way = self.velocity_m_s.normalize_or(Vec3::ZERO);
        let along = way.dot(faced.rotate(-Vec3::Z));
        if way == Vec3::ZERO {
            1.0
        } else {
            let ahead = if along > 0.0 { 1.0 } else { SHORTER.1 };
            mix(SHORTER.0, ahead, along * along) * climbs
        }
    }

    /// Whether they stand, by how they went this last moment, and not by how fast they still look.
    fn stands(&self) -> bool {
        self.stood_s >= STANDS_AFTER_S
    }

    /// Goes on. `turns_rad` is how far through a stride they are; when they set out it is put
    /// where the foot that is behind is the first to leave the ground.
    pub(super) fn go(
        &mut self,
        pose: Pose,
        still: &Pose,
        went: &Went,
        turns_rad: &mut f32,
    ) -> Pose {
        let Went { dt, size, .. } = *went;
        let up = went.rotation.rotate(Vec3::Y);
        let walked = went.walked_m.as_vec3();
        let level = walked - up * walked.dot(up);
        let is_new = self.faced.is_none();
        if dt > 0.0 {
            let share = (FOLLOWS_PER_S * dt).min(1.0);
            let (faced, was_at) = self.faced.unwrap_or((went.rotation, went.at));
            let (ahead, was) = (-Vec3::Z, faced.rotate(-Vec3::Z));
            let turned = was.cross(went.rotation.rotate(ahead)).dot(up);
            let turned = turned.atan2(was.dot(went.rotation.rotate(ahead)));
            self.turns_rad_s += (turned / dt - self.turns_rad_s) * share;
            self.faced = Some((went.rotation, went.at));
            let stood = self.stands();
            let up_m = (went.at - was_at).as_vec3().dot(up) - went.carried_m.as_vec3().dot(up);
            self.takes_off(up_m / dt, level.length() / dt, dt);
            if level.length() / dt < STANDS_M_S || self.flies {
                self.stood_s += dt;
            } else {
                self.stood_s = 0.0;
            }
            if stood && !self.stands() {
                // They know at once how fast they go.
                self.velocity_m_s = level * (1.0 / dt);
            } else {
                self.velocity_m_s += (level * (1.0 / dt) - self.velocity_m_s) * share;
            }
            // Up or down at once, the hips come after.
            let up_m = if self.flies { 0.0 } else { up_m };
            self.lags_m = (self.lags_m - up_m / size) * (1.0 - RIDES_PER_S * dt).max(0.0);
            self.lags_m = self.lags_m.clamp(-LAGS_MOST_M, LAGS_MOST_M);
            if stood && !self.stands() {
                let setting_out = self.going(went);
                let homes = self.homes(still, went, 0.0);
                let first = self.feet.hindmost(&setting_out, &homes);
                let (gait, _) = self.gait(went);
                *turns_rad = (gait.stands_for + SETS_OUT) * TAU - first as f32 * PI;
                *turns_rad = turns_rad.rem_euclid(TAU);
            }
        }
        let stands = self.stands();
        let (gait, runs) = self.gait(went);
        let speed = if stands {
            0.0
        } else {
            self.velocity_m_s.length() / size
        };
        let moves = (speed / 0.9).min(1.0);
        let homes = self.homes(still, went, moves);
        let phase = (!stands).then(|| [through(*turns_rad, 0.0), through(*turns_rad, 0.5)]);
        let going = self.going(went);
        let feet = self.feet.go(&going, &gait, &homes, phase);

        // How high the hips would like to be.
        let wanted_m = still.hips_m() - mix(LOWER_M.0, LOWER_M.1, runs) * moves;
        let share = if is_new {
            1.0
        } else {
            (LOWERS_PER_S * dt).min(1.0)
        };
        self.hips_m += (wanted_m - self.hips_m) * share;
        let bobs_m = phase.map_or(0.0, |[left, _]| {
            let at = (2.0 * TAU * (left - gait.stands_for * 0.5)).cos();
            at * mix(BOBS_M.0, -BOBS_M.1, runs) * moves
        });
        self.shifts(&feet, &homes, size, (dt, stands));
        let way = went.rotation.inverse().rotate(self.velocity_m_s);
        let way = way.normalize_or(Vec3::ZERO);
        let legs = Legs {
            hips: Vec3::new(
                self.off_m.0,
                self.hips_m + self.lags_m + bobs_m,
                self.off_m.1,
            ),
            size,
            wide: went.wide,
            way,
            runs,
            moves,
        };
        let in_air = pose.in_air();
        let mut pose = legs.hang(pose, &feet);
        pose.hips_off_m = self.off_m;
        pose.leans_rad +=
            (self.feet.slope() * way.dot(-Vec3::Z) * UPHILL_RAD * moves).clamp(-0.1, 0.2);
        if self.drawn_up > 0.0 {
            pose = pose.toward(&in_air, ramp(0.0, 1.0, self.drawn_up));
        }
        pose
    }

    /// Sees whether they are in the air, by how fast they go up and on, in metres per second.
    fn takes_off(&mut self, up_m_s: f32, on_m_s: f32, dt: f32) {
        let (least_m_s, steep) = FLIES_M_S;
        let off_m_s = up_m_s - self.climbs_m_s;
        if off_m_s.abs() > least_m_s + steep * on_m_s {
            // Up one stair and level in the next moment is not two moments in the air.
            let goes_on = self.flew_s * off_m_s > 0.0;
            self.flew_s = if goes_on { self.flew_s } else { 0.0 } + dt.copysign(off_m_s);
        } else {
            self.flew_s = 0.0;
            let share = (CLIMBS_FOLLOW_PER_S * dt).min(1.0);
            self.climbs_m_s += off_m_s * share;
        }
        if self.flew_s.abs() > FLIES_AFTER_S.max(dt * 1.5) && !self.flies {
            (self.flies, self.down_m_s) = (true, 0.0);
            (self.falls_m_s, self.air_s, self.held_m) = (up_m_s, 0.0, 0.0);
            self.rose_m = 0.0;
        }
        if self.flies {
            // Nobody in the air goes on up as fast as before: what holds them is some stairs.
            self.air_s += dt;
            self.rose_m += up_m_s * dt;
            self.held_m += (up_m_s - self.falls_m_s) * dt;
            self.falls_m_s -= FALLS_M_S2 * dt;
            if self.held_m > HELD_M {
                let climbs_m_s = self.rose_m / self.air_s;
                (self.flies, self.climbs_m_s, self.flew_s) = (false, climbs_m_s, 0.0);
            }
        }
        let (slow_m_s, fast_m_s) = LANDED_M_S;
        if self.flies && self.down_m_s > fast_m_s && up_m_s > -slow_m_s {
            (self.flies, self.climbs_m_s) = (false, 0.0);
            self.lags_m = -(self.down_m_s * GIVES_M.0).min(GIVES_M.1);
        }
        if self.flies {
            self.down_m_s = -up_m_s;
            // They come down with both feet under them.
            self.feet.lift();
            self.stood_s = STANDS_AFTER_S;
        }
        let (up, down) = DRAWS_UP_PER_S;
        let goes = if self.flies { up } else { -down };
        self.drawn_up = (self.drawn_up + goes * dt).clamp(0.0, 1.0);
    }

    /// The hips go over whichever foot bears the weight.
    fn shifts(
        &mut self,
        feet: &[Footing; 2],
        homes: &[Home; 2],
        size: f32,
        (dt, stands): (f32, bool),
    ) {
        let bears = |foot: &Footing| matches!(foot.does, Does::Rests | Does::Stands(_));
        let (mut aside, mut behind, mut many) = (0.0, 0.0, 0.0_f32);
        for (foot, home) in feet.iter().zip(homes).filter(|(foot, _)| bears(foot)) {
            aside += foot.at.x / size;
            behind += (foot.at.z - home.at.z) / size;
            many += 1.0;
        }
        let share = SHIFTS / many.max(1.0);
        let limited = |m: f32| (m * share).clamp(-SHIFTS_MOST_M, SHIFTS_MOST_M);
        let wanted = (limited(aside), if stands { limited(behind) } else { 0.0 });
        let follows = (SHIFTS_PER_S * dt).min(1.0);
        self.off_m.0 += (wanted.0 - self.off_m.0) * follows;
        self.off_m.1 += (wanted.1 - self.off_m.1) * follows;
    }

    fn going(&self, went: &Went) -> Going {
        let stands = self.stands();
        Going {
            at: went.at,
            rotation: went.rotation,
            velocity_m_s: if stands {
                Vec3::ZERO
            } else {
                self.velocity_m_s
            },
            turns_rad_s: self.turns_rad_s,
            pace_m_s: self.velocity_m_s.length(),
            carried_m: went.carried_m,
            dt: went.dt,
        }
    }

    /// How the feet step at the speed they go, and how much of a run it is, from 0 to 1.
    fn gait(&self, went: &Went) -> (Gait, f32) {
        let size = went.size;
        let runs = ramp(
            RUNS_FROM_M_S.0,
            RUNS_FROM_M_S.1,
            self.velocity_m_s.length() / size,
        );
        let long_m = went.stride_m.max(0.1);
        let over_m = mix(GOES_OVER_M.0, GOES_OVER_M.1, runs) * size;
        let stands_for = mix(STANDS_FOR.0, STANDS_FOR.1, runs).min(over_m / long_m);
        let goes_back = self.velocity_m_s.dot(went.rotation.rotate(-Vec3::Z)) < -0.3;
        let gait = Gait {
            stands_for,
            long_m,
            ahead: if goes_back {
                AHEAD_GOING_BACK
            } else {
                mix(AHEAD.0, AHEAD.1, runs)
            },
            steps_s: STEPS_S,
            strays: (STRAYS.0 * size, STRAYS.1),
            reach_m: REACH_M * size,
        };
        (gait, runs)
    }

    /// Where the feet would be if they stood, in metres in the world: as they stand about, and
    /// closer together the more they go somewhere.
    fn homes(&self, still: &Pose, went: &Went, moves: f32) -> [Home; 2] {
        let runs = self.gait(went).1;
        let frames = Frames::built(still, (1.0, went.wide));
        let way = went.rotation.inverse().rotate(self.velocity_m_s);
        // Whoever goes aside turns their legs that way, and whoever goes back does not.
        let aside = if moves > 0.0 {
            let ahead = way.z.abs().max(1e-3);
            (-way.x * if way.z > 1e-3 { -1.0 } else { 1.0 }).atan2(ahead)
        } else {
            0.0
        };
        let aside = aside / (PI * 0.5) * ASIDE_TURNS_RAD * moves;
        [0, 1].map(|index| {
            let (ankle, _) = frames.at(Joint::Ankle(index));
            let side = still.sides[index];
            let out = side_of(index);
            let track = Vec3::new(out * mix(TRACK_M.0, TRACK_M.1, runs) * went.wide, 0.0, 0.0);
            let track = Quat::from_rotation_y(aside).rotate(track);
            let stands = Vec3::new(ankle.x, 0.0, ankle.z);
            let toes_rad = side.spread_rad + side.toes_rad;
            Home {
                at: (stands + (track - stands) * moves) * went.size,
                turned_rad: -out * toes_rad * mix(1.0, 0.35, moves) + aside,
            }
        })
    }
}

/// What the legs are worked out from.
struct Legs {
    /// Where the hips would like to be.
    hips: Vec3,
    size: f32,
    wide: f32,
    /// Which way they go, seen from them.
    way: Vec3,
    runs: f32,
    moves: f32,
}

/// Where an ankle is, which way the toes point to the left, how far they are up, and how far the
/// sole leans to the left.
struct Ankle {
    at: Vec3,
    turned_rad: f32,
    pitch_rad: f32,
    edge_rad: f32,
}

impl Legs {
    fn ankle(&self, foot: &Footing) -> (Ankle, f32) {
        let yaw = Quat::from_rotation_y(foot.turned_rad);
        let rolls = Rolls {
            runs: self.runs,
            along: yaw.rotate(-Vec3::Z).dot(self.way),
            moves: self.moves,
        };
        let (pitch_rad, lifts_m) = rolls.at(foot.does);
        // On a slope the sole lies along it.
        let normal = yaw.inverse().rotate(foot.normal);
        let uphill_rad = normal.z.clamp(-0.8, 0.8).asin();
        let edge_rad = (-normal.x).atan2(normal.y.max(0.1)).clamp(-0.5, 0.5);
        let (ahead_m, up_m) = rolled(pitch_rad);
        let tilt = yaw * Quat::from_rotation_z(edge_rad) * Quat::from_rotation_x(uphill_rad);
        let at = foot.at * (1.0 / self.size) + tilt.rotate(Vec3::new(0.0, up_m, -ahead_m));
        let ankle = Ankle {
            at: at + Vec3::Y * lifts_m,
            turned_rad: foot.turned_rad,
            pitch_rad: uphill_rad + pitch_rad,
            edge_rad,
        };
        // How much higher the hips may be than a stretched leg has them.
        let slack_m = match foot.does {
            Does::Rests | Does::Stands(_) => 0.0,
            Does::Swings(share) | Does::Steps(share) => KNEE_ROOM_M * (share * PI).sin(),
        };
        (ankle, slack_m)
    }

    /// Hangs both legs between the hips and the feet.
    fn hang(&self, mut pose: Pose, feet: &[Footing; 2]) -> Pose {
        let ankles = [self.ankle(&feet[0]), self.ankle(&feet[1])];
        let out_m = HIP_OUT_M * self.wide;
        let leg_m = (THIGH_M + SHIN_M) * STRETCHED;
        let mut hips = self.hips;
        for (index, (ankle, slack_m)) in ankles.iter().enumerate() {
            let hip = Vec3::new(hips.x + side_of(index) * out_m, 0.0, hips.z);
            let level = Vec3::new(ankle.at.x - hip.x, 0.0, ankle.at.z - hip.z);
            let down_m = (leg_m * leg_m - level.dot(level)).max(0.0).sqrt();
            hips.y = hips.y.min(ankle.at.y + down_m + slack_m);
        }
        hips.y = hips.y.max(self.hips.y - PULLS_MOST_M);
        for (index, (ankle, _)) in ankles.iter().enumerate() {
            let out = side_of(index);
            let hip = hips + Vec3::new(out * out_m, 0.0, 0.0);
            // The knee points where the toes do, or nearly.
            let knees_rad = (ankle.turned_rad * 0.85).clamp(-1.0, 1.0);
            let to = Quat::from_rotation_y(-knees_rad).rotate(ankle.at - hip);
            let down_m = -to.y;
            let (hip_rad, knee_rad) =
                two_bones((-to.z, to.x.hypot(down_m)), (THIGH_M, SHIN_M), 1.0);
            let side = &mut pose.sides[index];
            side.hip_rad = hip_rad;
            side.knee_rad = knee_rad;
            side.spread_rad = -out * knees_rad;
            side.aside_rad = out * to.x.atan2(down_m.max(0.05));
            side.toes_rad = -out * (ankle.turned_rad - knees_rad);
            side.foot_rad = ankle.pitch_rad;
            side.edge_rad = out * ankle.edge_rad;
        }
        pose.hips_up_m = Some(hips.y);
        pose
    }
}
