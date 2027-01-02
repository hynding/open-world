//! How an animal moves its body from one moment to the next.

use super::birds::Sort;
use super::builds;
use super::paces::{Goes, Paces};
use super::swimmers::{Body, Swimmer};
use super::{Stride, Way};
use crate::horse_mesh::horse_feet;
use ow_math::{DVec3, Quat, SeededRng, Transform, Vec3};
use ow_session::{NetId, StandIn};
use std::f32::consts::TAU;

/// How long the gait takes to follow the speed, how long a head takes to turn or to go down
/// and a bird to lean over or to begin to beat its wings, in seconds.
const GAIT_S: f32 = 0.2;
const HEAD_S: f32 = 0.35;
const LEANS_S: f32 = 0.45;
const BEATS_S: f32 = 0.3;
/// The fastest one is taken to go, in metres per second: what is further on has been put
/// there.
const FASTEST_M_S: f32 = 30.0;
/// Slower than this an animal stands, in metres per second.
const STANDS_M_S: f32 = 0.12;
/// How long an animal that feeds takes from one mouthful it looks up from to the next, in
/// seconds.
const FEEDS_EVERY_S: f32 = 11.0;
/// The same for sitting down, and how near somebody comes before it gets up, as a share of how
/// near they are when it looks at them.
const SITS_EVERY_S: f32 = 31.0;
const SITS_FROM_SHARE: f32 = 0.45;
/// An animal that stands with its nose up by more than this has been told to sit, in radians:
/// no slope they are put on leans them.
const TOLD_TO_SIT_RAD: f32 = 0.3;
/// The fastest a bird walks that is on its feet, in metres per second; how long it is from one
/// bout of picking at the ground to the next, in seconds, the share of that time it does, how
/// often it goes down in one, how quickly, in seconds, and how far, in radians.
const WALKS_UP_TO_M_S: f32 = 1.0;
const PICKS_EVERY_S: f32 = 7.0;
const PICKS_SHARE: f32 = 0.3;
const PICKS_HZ: f32 = 0.9;
const PICKS_S: f32 = 0.07;
const DIPS_RAD: f32 = 0.75;
/// How far to either side it looks about, and how far round it can turn its head, in radians.
const LOOKS_RAD: f32 = 0.45;
const TURNS_RAD: f32 = 1.2;
/// A bird that climbs faster than this beats its wings, in metres per second.
const CLIMBS_M_S: f32 = 0.7;
/// The furthest a bird leans over, in radians, and how fast it goes down when it folds its
/// wings, from and to, in metres per second.
const LEANS_MOST_RAD: f32 = 0.95;
const PLUNGES_M_S: (f32, f32) = (5.0, 9.0);
/// How far one that swims bends at each joint of its tail for each radian a second it turns,
/// and at the most, in radians.
const BENDS_S: f32 = 0.35;
const BENDS_MOST_RAD: f32 = 0.2;
const GRAVITY_M_S2: f32 = 9.81;

/// How an animal holds itself.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Motion {
    /// How many strides it has gone, 0 to 1, and how fast it goes, in metres per second.
    pub(crate) strides: f32,
    pub(crate) speed_m_s: f32,
    /// Where its feet are, if it goes on four.
    pub(crate) paces: Paces,
    /// Its own time, in seconds, which is not that of the one beside it.
    pub(super) clock_s: f32,
    /// How far its head is down to feed, 0 to 1, and how far it is turned to the left, in
    /// radians.
    pub(super) lowered: f32,
    pub(super) turned_rad: f32,
    /// How far it has sat down, 0 to 1.
    pub(super) sat: f32,
    /// How far its nose is up in the place it was given, because it is to sit, in radians.
    pub(super) told_rad: f32,
    /// How far a bird leans to the left, in radians.
    pub(super) leans_rad: f32,
    /// Where its wings are in a beat, 0 to 1, how much it beats them, 0 to 1, and how far
    /// they are folded back in a plunge, 0 to 1.
    pub(super) beat: f32,
    pub(super) beats: f32,
    pub(super) folded: f32,
    /// How far they lie along its back because it sits, 0 to 1.
    pub(super) perched: f32,
}

/// `was`, as much of the way on to `to` as it goes in `dt` seconds if it takes about `takes_s`.
fn eased(was: f32, to: f32, dt: f32, takes_s: f32) -> f32 {
    was + (to - was) * (1.0 - (-dt / takes_s).exp())
}

impl Motion {
    /// How the animal with an id holds itself when it is first seen.
    pub(crate) fn new(id: NetId) -> Self {
        let mut own = SeededRng::new(id.0).fork(0x6265_6173);
        Self {
            strides: own.next_f64() as f32,
            speed_m_s: 0.0,
            paces: Paces::default(),
            clock_s: own.range(0.0, 100.0) as f32,
            lowered: 0.0,
            turned_rad: 0.0,
            sat: 0.0,
            told_rad: 0.0,
            leans_rad: 0.0,
            beat: own.next_f64() as f32,
            beats: 1.0,
            folded: 0.0,
            perched: 0.0,
        }
    }

    /// Goes on for `since_s` seconds, in which the animal has come from one place to another,
    /// while somebody looks on from `eye`.
    pub(crate) fn go(
        &mut self,
        (kind, size, color): (StandIn, Vec3, [f32; 4]),
        (from, to): (&Transform, &Transform),
        since_s: f64,
        eye: Option<DVec3>,
    ) {
        if since_s <= 0.0 {
            return;
        }
        let dt = since_s as f32;
        self.clock_s += dt;
        let went = (to.translation - from.translation).as_vec3();
        let speed_m_s = (went.length() / dt).min(FASTEST_M_S);
        self.speed_m_s = eased(self.speed_m_s, speed_m_s, dt, GAIT_S);
        let up = to.translation.normalize_or(DVec3::Y).as_vec3();
        let nose_up = to.rotation.rotate(-Vec3::Z).dot(up).clamp(-1.0, 1.0).asin();
        let told_rad = if nose_up > TOLD_TO_SIT_RAD {
            nose_up
        } else {
            0.0
        };
        if kind == StandIn::Bird {
            let stands = told_rad > 0.0 && speed_m_s < WALKS_UP_TO_M_S;
            self.perched = eased(self.perched, f32::from(u8::from(stands)), dt, BEATS_S);
            if stands {
                self.told_rad = told_rad;
                // It picks at the ground in bouts, and more as it walks about.
                let bout = (self.clock_s / PICKS_EVERY_S).fract() < PICKS_SHARE;
                let picks = bout && self.perched > 0.9;
                let down = if picks {
                    (self.clock_s * PICKS_HZ * TAU).sin().max(0.0)
                } else {
                    0.0
                };
                self.lowered = eased(self.lowered, down, dt, PICKS_S);
            } else {
                self.lowered = eased(self.lowered, 0.0, dt, PICKS_S);
            }
            let turned = {
                let ahead = |at: &Transform| at.rotation.rotate(-Vec3::Z);
                ahead(from).cross(ahead(to)).dot(up) / dt
            };
            let sort = Sort::of(size, color);
            if sort.build().is_on_foot() || sort.build().is_standing(self) {
                let long_m = sort.build().stride_m(size);
                self.strides = (self.strides + went.length() / long_m).rem_euclid(1.0);
                // Its wings lie on its back.
                self.folded = eased(self.folded, 1.0, dt, BEATS_S);
                self.beats = eased(self.beats, 0.0, dt, BEATS_S);
                self.leans_rad = eased(self.leans_rad, 0.0, dt, LEANS_S);
            } else {
                self.fly(sort, went.dot(up) / dt, turned, dt);
            }
        } else if let Some(swimmer) = Swimmer::of(kind) {
            let ahead = |at: &Transform| at.rotation.rotate(-Vec3::Z);
            let turned = ahead(from).cross(ahead(to)).dot(up) / dt;
            self.swim(swimmer.body(), size, turned, dt);
        } else if kind == StandIn::Horse {
            let (leg_m, homes) = horse_feet(size);
            self.paces_on((Way::Gallops, leg_m, homes), (from, to), went.length(), dt);
        } else if let Some(build) = builds::of(kind, size) {
            let feet = (build.way, build.leg_m(size), build.homes(size));
            self.paces_on(feet, (from, to), went.length(), dt);
            let seen = eye.map(|eye| {
                let to_eye = (eye - to.translation).as_vec3();
                to.rotation.inverse().rotate(to_eye)
            });
            self.told_rad = told_rad;
            self.look(build, seen, dt);
        }
    }

    /// Steps on with four feet, so many metres on from where it was.
    fn paces_on(
        &mut self,
        (way, leg_m, homes): (Way, f32, [Vec3; 4]),
        (from, to): (&Transform, &Transform),
        went_m: f32,
        dt: f32,
    ) {
        // One that turns on the spot walks round.
        let round_m = Paces::turned_m(&homes, from, to);
        let mut stride = Stride::of(way, leg_m, self.speed_m_s);
        stride.long_m *= self.paces.shortens(&homes);
        let strides = (went_m + round_m) / stride.long_m.max(1e-3);
        self.strides = (self.strides + strides).rem_euclid(1.0);
        self.paces.go(&Goes {
            way,
            leg_m,
            homes,
            from,
            to,
            dt,
            stride: &stride,
            strides: self.strides,
        });
    }

    /// Turns and lowers its head, for somebody at `seen` from it, ahead being -Z.
    fn look(&mut self, build: &super::four_legged::Build, seen: Option<Vec3>, dt: f32) {
        let stands = self.speed_m_s < STANDS_M_S;
        let near = seen.filter(|at| at.length() < build.wary_m);
        let feeds = (self.clock_s / FEEDS_EVERY_S).fract() < build.feeds_share;
        let (lowered, turned_rad) = match near {
            _ if !stands => (build.carries_low, 0.0),
            // It looks up at whoever is there.
            Some(at) => (0.0, (-at.x).atan2(-at.z).clamp(-TURNS_RAD, TURNS_RAD)),
            None if feeds && self.sat < 0.5 => (1.0, 0.12 * (self.clock_s * 0.9).sin()),
            None => (0.0, LOOKS_RAD * (self.clock_s * 0.37).sin().powi(3) * 1.4),
        };
        // Its bouts of sitting are longer than those of feeding, and somebody near ends one.
        let sits = (self.clock_s / SITS_EVERY_S).fract() < build.sits_share;
        let is_calm = seen.is_none_or(|at| at.length() > build.wary_m * SITS_FROM_SHARE);
        let is_told = self.told_rad > 0.0;
        let sat = f32::from(u8::from(stands && (is_told || (sits && is_calm))));
        self.sat = eased(self.sat, sat, dt, HEAD_S);
        if self.sat < 1e-3 {
            self.sat = 0.0;
        }
        self.lowered = eased(self.lowered, lowered, dt, HEAD_S);
        self.turned_rad = eased(self.turned_rad, turned_rad, dt, HEAD_S);
    }

    /// Beats its tail as fast as it goes, and bends into its turn.
    fn swim(&mut self, body: &Body, size: Vec3, turns_rad_s: f32, dt: f32) {
        let (hz, beats) = body.beat(size, self.speed_m_s);
        self.beats = eased(self.beats, beats, dt, LEANS_S);
        self.beat = (self.beat + hz * dt).rem_euclid(1.0);
        let bent = (turns_rad_s * BENDS_S).clamp(-BENDS_MOST_RAD, BENDS_MOST_RAD);
        self.turned_rad = eased(self.turned_rad, bent, dt, LEANS_S);
    }

    /// Beats its wings or glides, and leans into its turn: `climbs_m_s` is how fast it goes
    /// up, and `turns_rad_s` how fast it turns to the left.
    fn fly(&mut self, sort: Sort, climbs_m_s: f32, turns_rad_s: f32, dt: f32) {
        let build = sort.build();
        let glides = (self.clock_s / build.bout_s).fract() < build.glides_share;
        let (from, to) = PLUNGES_M_S;
        let plunges = ((-climbs_m_s - from) / (to - from)).clamp(0.0, 1.0);
        // One that sits on the water has them on its back.
        let folded = if self.speed_m_s < STANDS_M_S {
            1.0
        } else {
            plunges
        };
        let beats = f32::from(u8::from(
            folded <= 0.0 && (!glides || climbs_m_s > CLIMBS_M_S),
        ));
        self.folded = eased(self.folded, folded, dt, BEATS_S);
        self.beats = eased(self.beats, beats, dt, BEATS_S);
        self.beat = (self.beat + build.beats_hz * dt).rem_euclid(1.0);
        let leans = (self.speed_m_s * turns_rad_s / GRAVITY_M_S2)
            .atan()
            .clamp(-LEANS_MOST_RAD, LEANS_MOST_RAD);
        self.leans_rad = eased(self.leans_rad, leans, dt, LEANS_S);
    }

    /// How far a bird that stands has bent down to the ground, in radians.
    pub(super) fn dips_rad(&self) -> f32 {
        self.lowered * self.perched * DIPS_RAD
    }

    /// How a bird leans over: what goes to the left has its right wing up.
    pub(super) fn leaning(&self) -> Transform {
        Transform::IDENTITY.with_rotation(Quat::from_rotation_z(self.leans_rad))
    }

    /// A wave of its own time, -1 to 1, so many times a second.
    pub(crate) fn wave(&self, hz: f32) -> f32 {
        (self.clock_s * hz * TAU).sin()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEER: (StandIn, Vec3, [f32; 4]) = (
        StandIn::Deer,
        Vec3::new(0.42, 1.45, 1.5),
        [0.36, 0.25, 0.16, 1.0],
    );
    const GULL: (StandIn, Vec3, [f32; 4]) = (
        StandIn::Bird,
        Vec3::new(1.4, 0.2, 0.62),
        [0.86, 0.86, 0.84, 1.0],
    );

    /// On top of the world, where up is Y.
    fn at(x: f64, z: f64) -> Transform {
        Transform::from_translation(DVec3::new(x, 6.4e6, z))
    }

    #[test]
    fn a_deer_that_stands_feeds_until_somebody_comes_near() {
        let mut deer = Motion::new(NetId(4));
        let here = at(0.0, 0.0);
        let mut lowest = 0.0_f32;
        for _ in 0..1_200 {
            deer.go(DEER, (&here, &here), 1.0 / 60.0, None);
            lowest = lowest.max(deer.lowered);
        }
        assert!(lowest > 0.9);
        // On its left, a little ahead.
        let eye = here.translation + DVec3::new(-20.0, 0.0, -10.0);
        for _ in 0..240 {
            deer.go(DEER, (&here, &here), 1.0 / 60.0, Some(eye));
        }
        assert!(deer.lowered < 0.05 && deer.turned_rad > 1.0, "{deer:?}");
    }

    #[test]
    fn a_dog_told_to_sits_down_whoever_is_near_and_gets_up_again() {
        let dog = (
            StandIn::Dog,
            Vec3::new(0.3, 0.66, 0.95),
            [0.5, 0.33, 0.16, 1.0],
        );
        let mut motion = Motion::new(NetId(4));
        let stands = at(0.0, 0.0);
        let sits = stands.with_rotation(Quat::from_rotation_x(0.45));
        let eye = stands.translation + DVec3::new(0.0, 1.6, -1.5);
        for (place, least, most) in [(stands, 0.0, 0.01), (sits, 0.95, 1.0), (stands, 0.0, 0.05)] {
            for _ in 0..240 {
                motion.go(dog, (&place, &place), 1.0 / 60.0, Some(eye));
            }
            assert!((least..=most).contains(&motion.sat), "{motion:?}");
        }
    }

    #[test]
    fn a_gull_that_comes_down_stands_on_its_legs_and_picks_at_the_ground() {
        let size = GULL.1;
        let build = Sort::of(size, GULL.2).build();
        let mut gull = Motion::new(NetId(4));
        let mut from = at(0.0, 0.0);
        for _ in 0..60 {
            let mut to = from;
            to.translation.z -= 0.15;
            gull.go(GULL, (&from, &to), 1.0 / 60.0, None);
            from = to;
        }
        assert!(!build.is_standing(&gull) && gull.dips_rad() == 0.0);
        let stands = from.with_rotation(Quat::from_rotation_x(0.4));
        let mut lowest = 0.0_f32;
        for _ in 0..600 {
            gull.go(GULL, (&stands, &stands), 1.0 / 60.0, None);
            lowest = lowest.max(gull.dips_rad());
        }
        assert!(build.is_standing(&gull) && lowest > 0.4, "{gull:?}");
        // It stands level on the ground, as high as its legs are long.
        gull.lowered = 0.0;
        let posed = build.posed(size, &gull);
        let nose = (stands.rotation * posed.rotation).rotate(-Vec3::Z);
        assert!(nose.y.abs() < 0.02, "{nose:?}");
        let up = stands.rotation.rotate(posed.translation.as_vec3());
        assert!(up.y > 0.08 && up.x.hypot(up.z) < 0.01, "{up:?}");
    }

    #[test]
    fn a_bird_leans_into_its_turn_and_folds_its_wings_to_plunge() {
        let mut gull = Motion::new(NetId(4));
        let turned = |rad: f32| at(0.0, 0.0).with_rotation(Quat::from_rotation_y(rad));
        let mut from = turned(0.0);
        for step in 1..120 {
            // Round to the left.
            let mut to = turned(step as f32 * 0.01);
            to.translation = from.translation + from.rotation.rotate(Vec3::Z * -0.17).as_dvec3();
            gull.go(GULL, (&from, &to), 1.0 / 60.0, None);
            from = to;
        }
        assert!(gull.leans_rad > 0.3, "{gull:?}");
        for _ in 0..90 {
            let mut to = from;
            to.translation.y -= 0.2;
            gull.go(GULL, (&from, &to), 1.0 / 60.0, None);
            from = to;
        }
        assert!(gull.folded > 0.9 && gull.beats < 0.1, "{gull:?}");
    }
}
