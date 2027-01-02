//! Feet that stay where they are put.
//!
//! A body is told where it is from one frame to the next, and nothing of its feet. Here each
//! foot is set down at a place in the world and stays there while the body goes on over it.
//! Then it is carried to where it will be needed next: ahead, aside or behind, whichever way
//! the body goes, round with it as it turns, and up or down to the ground there. Whoever stands
//! has feet under them, and takes a step when one is not.

use ow_math::{DVec3, Quat, Vec3};
use ow_session::NetId;
use std::f32::consts::TAU;

/// Over how many metres on the way the slope of the ground is taken, and the steepest there is.
const SLOPE_OVER_M: f32 = 0.55;
const STEEPEST: f32 = 1.1;
/// The furthest up or down from the body that a foot is put, in metres.
const UP_OR_DOWN_M: f32 = 0.8;
/// How quickly a foot on the ground goes to where the ground is found to be, per second, and how
/// quickly it comes to lie on a slope.
const SETTLES_PER_S: f32 = 12.0;
/// How far up or down from where it should be a foot is before it is put down anew, in metres.
const STRAYS_UP_M: f32 = 0.05;
/// How far from where it was last asked the ground is asked for again, in metres.
const ASKS_AFTER_M: f32 = 0.02;
/// How high a step is before which a foot is put back, and how far that is, in metres, on ground
/// as level as this, as the cosine of its slope.
const RISER_M: f32 = 0.07;
const SHIES_M: f32 = 0.11;
const LEVEL_COS: f32 = 0.995;
/// How much quicker steps on the spot are for each radian a second the body turns.
const QUICKER_PER_RAD_S: f32 = 0.3;
/// Feet go through their strides no slower than this, in metres per second.
const SLOWEST_M_S: f32 = 0.1;
/// How far a turn is foreseen, in radians.
const FORESEES_RAD: f32 = 0.7;

/// Where a body is, and how it moves.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Going {
    /// The place on the ground under its middle, in the world, and which way it faces: along -Z.
    pub(crate) at: DVec3,
    pub(crate) rotation: Quat,
    /// How fast it goes over the ground, in metres per second in the world, and how fast it
    /// turns to the left, in radians per second.
    pub(crate) velocity_m_s: Vec3,
    pub(crate) turns_rad_s: f32,
    /// How fast the feet go through their strides, in metres per second: as fast as the body
    /// goes, and faster for what has to step round as it turns.
    pub(crate) pace_m_s: f32,
    /// How far what it stands on took it since the last time, in metres.
    pub(crate) carried_m: DVec3,
    /// How long that is ago, in seconds.
    pub(crate) dt: f32,
}

/// How the feet of a body step.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Gait {
    /// The share of a stride for which a foot stands.
    pub(crate) stands_for: f32,
    /// How far a stride takes the body, in metres.
    pub(crate) long_m: f32,
    /// How much of the way the body goes over a foot on the ground lies before it, as a share.
    pub(crate) ahead: f32,
    /// How long a step on the spot takes, in seconds.
    pub(crate) steps_s: f32,
    /// How far from its place, in metres, and how far turned, in radians, a foot is when whoever
    /// stands puts it down anew.
    pub(crate) strays: (f32, f32),
    /// How far from its place a foot on the ground is at most before it is lifted whatever the
    /// stride, in metres.
    pub(crate) reach_m: f32,
}

/// The place of a foot under a body that stands, from the middle on the ground, in metres, and
/// how far its toes point to the left, in radians.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Home {
    pub(crate) at: Vec3,
    pub(crate) turned_rad: f32,
}

/// What a foot is doing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Does {
    /// It is under somebody who stands.
    Rests,
    /// It is on the ground while the body goes over it, this share of that time.
    Stands(f32),
    /// It is on its way to where it is set down, this share of the way in time.
    Swings(f32),
    /// The same of a step on the spot.
    Steps(f32),
}

/// Where a foot is by now, seen from the body.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Footing {
    /// The place on the ground that it is at or over, from the middle of the body, in metres.
    pub(crate) at: Vec3,
    /// How far its toes point to the left, in radians.
    pub(crate) turned_rad: f32,
    /// Which way the ground there faces.
    pub(crate) normal: Vec3,
    pub(crate) does: Does,
}

/// What the ground is like at a place that was asked for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Ground {
    /// How far over the place it is, in metres.
    pub(crate) over_m: f32,
    /// Which way it faces, in the world.
    pub(crate) normal: Vec3,
}

/// A place where a foot is, or will be, and the ground has to be known.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct GroundAsked {
    /// Whose foot it is, and which.
    pub(crate) id: NetId,
    foot: usize,
    /// Where the body is that it is a foot of: on the ground it stands on.
    pub(crate) under: DVec3,
    /// The place, as high as the body, and where the toes come to there, if they matter.
    pub(crate) at: DVec3,
    pub(crate) toes: Option<DVec3>,
}

/// What the ground is like at a place that was asked for, and where the toes come to, as far as
/// it is known.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct GroundFound {
    pub(crate) asked: GroundAsked,
    pub(crate) at: Option<Ground>,
    pub(crate) toes: Option<Ground>,
}

/// A foot on its way.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Swing {
    from: DVec3,
    from_toes: Vec3,
    /// How much of the way is done, in time.
    share: f32,
    /// How far through the stride the foot was when it was lifted, if it goes by that.
    since: Option<f32>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Foot {
    /// Where it stands, or where it will, and which way its toes point, level, in the world.
    at: DVec3,
    toes: Vec3,
    swing: Option<Swing>,
    /// Which way the ground under it faces, and how high the ground is where it was asked for.
    normal: Vec3,
    ground: Option<DVec3>,
    asked: Option<DVec3>,
    /// Whether there is a step right before its toes, and how far it is put back for that.
    is_shy: bool,
    shy_m: Vec3,
}

/// The feet of one body.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Feet<const N: usize> {
    feet: Option<[Foot; N]>,
    /// Where the body was, and how much the ground goes up for each metre on its way.
    was: DVec3,
    slope: f32,
}

impl<const N: usize> Default for Feet<N> {
    fn default() -> Self {
        Self {
            feet: None,
            was: DVec3::ZERO,
            slope: 0.0,
        }
    }
}

fn eased(share: f32) -> f32 {
    share * share * (3.0 - 2.0 * share)
}

/// How far to the left one level direction is of another, in radians.
fn turned_rad(from: Vec3, to: Vec3, up: Vec3) -> f32 {
    from.cross(to).dot(up).atan2(from.dot(to))
}

/// Where a foot is going.
struct Way<'a> {
    going: &'a Going,
    gait: &'a Gait,
    up: Vec3,
    /// For how long the body still goes on over a foot that is set down ahead of it, in seconds.
    before_s: f32,
    slope: f32,
}

impl Way<'_> {
    /// How far ahead of its home a foot is set down whose body is turned so, in metres in the
    /// world: as far as its home goes until it is over the foot.
    fn before(&self, home: &Home, turned: Quat) -> Vec3 {
        let round = self.up.cross(turned.rotate(home.at)) * self.going.turns_rad_s;
        (self.going.velocity_m_s + round) * self.before_s
    }

    /// Where the foot with a home is to stand in so many seconds, level with the body now.
    fn lands(&self, home: &Home, in_s: f32) -> (DVec3, Vec3) {
        let turns = (self.going.turns_rad_s * in_s).clamp(-FORESEES_RAD, FORESEES_RAD);
        let turned = Quat::from_axis_angle(self.up, turns) * self.going.rotation;
        let on = self.going.velocity_m_s * in_s + self.before(home, turned);
        let at = self.going.at + (on + turned.rotate(home.at)).as_dvec3();
        let toes = turned.rotate(Quat::from_rotation_y(home.turned_rad).rotate(-Vec3::Z));
        (at, toes)
    }

    /// The same place on the ground there: as it was found to be, or else as the way went up
    /// or down so far.
    fn on_ground(&self, at: DVec3, ground: Option<DVec3>) -> DVec3 {
        let way = (at - self.going.at).as_vec3();
        let up_m = match ground {
            Some(ground) => (ground - at).as_vec3().dot(self.up),
            None => way.dot(self.going.velocity_m_s.normalize_or(Vec3::ZERO)) * self.slope,
        };
        at + (self.up * up_m.clamp(-UP_OR_DOWN_M, UP_OR_DOWN_M)).as_dvec3()
    }
}

impl<const N: usize> Feet<N> {
    /// Forgets where the feet were: the body was put somewhere else, or off them.
    pub(crate) fn lift(&mut self) {
        self.feet = None;
        self.slope = 0.0;
    }

    /// How much the ground goes up for each metre on the way the body goes.
    pub(crate) fn slope(&self) -> f32 {
        self.slope.clamp(-STEEPEST, STEEPEST)
    }

    /// The places where the ground has to be known of a body with a number whose feet reach
    /// `toes_m` ahead of where they stand, if a foot goes somewhere else than when it was last
    /// asked for.
    pub(crate) fn asks(&self, id: NetId, toes_m: f32, all: &mut Vec<GroundAsked>) {
        let up = self.was.normalize_or(DVec3::Y).as_vec3();
        for (index, foot) in self.feet.iter().flatten().enumerate() {
            let at = foot.at - foot.shy_m.as_dvec3();
            let level_m = |from: DVec3| {
                let to = (at - from).as_vec3();
                (to - up * to.dot(up)).length()
            };
            if foot.asked.is_none_or(|asked| level_m(asked) > ASKS_AFTER_M) {
                // As high as the body, and not as the foot was where it stood last.
                let over_m = (at - self.was).as_vec3().dot(up);
                let at = at - (up * over_m).as_dvec3();
                let toes = (toes_m > 0.0 && foot.swing.is_some())
                    .then(|| at + (foot.toes * toes_m).as_dvec3());
                all.push(GroundAsked {
                    id,
                    foot: index,
                    under: self.was,
                    at,
                    toes,
                });
            }
        }
    }

    /// Takes in what the ground is like where it was asked for.
    pub(crate) fn found(&mut self, found: &GroundFound) {
        let up = self.was.normalize_or(DVec3::Y).as_vec3();
        let foot = (self.feet.as_mut()).and_then(|feet| feet.get_mut(found.asked.foot));
        let Some(foot) = foot else {
            return;
        };
        let near = |it: &Ground| it.over_m.abs() < UP_OR_DOWN_M;
        let (at, ground) = (found.asked.at, found.at.filter(near));
        foot.asked = Some(at);
        foot.ground = ground.map(|it| at + (up * it.over_m).as_dvec3());
        foot.normal = ground.map_or(up, |it| it.normal);
        if foot.swing.is_some() {
            // Toes do not go into the next step of a stair.
            let level = ground.filter(|it| it.normal.dot(up) > LEVEL_COS);
            let step_m = level
                .zip(found.toes.filter(near))
                .map(|(here, there)| there.over_m - here.over_m);
            foot.is_shy = step_m.is_some_and(|step_m| step_m > RISER_M);
        }
    }

    /// How far each foot is ahead of its home the way the body goes, in metres: whichever is
    /// furthest behind is the first to be lifted.
    pub(crate) fn hindmost(&self, going: &Going, homes: &[Home; N]) -> usize {
        let on = going.velocity_m_s.normalize_or(Vec3::ZERO);
        let ahead = |(foot, home): (&Foot, &Home)| {
            let home = going.rotation.rotate(home.at);
            ((foot.at - going.at).as_vec3() - home).dot(on)
        };
        let all = self.feet.iter().flatten().zip(homes).map(ahead).enumerate();
        // A foot only a little further back does not change which one is first.
        let (mut hindmost, mut least) = (0, f32::MAX);
        for (foot, ahead) in all {
            if ahead < least - 0.03 {
                (hindmost, least) = (foot, ahead);
            }
        }
        hindmost
    }

    /// Goes on to where the body is now. `through` is how far through its stride each foot is,
    /// from 0 as it is set down to 1, or `None` if the body goes nowhere.
    pub(crate) fn go(
        &mut self,
        going: &Going,
        gait: &Gait,
        homes: &[Home; N],
        through: Option<[f32; N]>,
    ) -> [Footing; N] {
        let up = going.rotation.rotate(Vec3::Y);
        let went = (going.at - self.was).as_vec3();
        let up_m = went.dot(up);
        let level_m = (went - up * up_m).length();
        if self.feet.is_some() && level_m > 0.0 {
            let share = (level_m / SLOPE_OVER_M).min(1.0);
            let slope = (up_m / level_m).clamp(-STEEPEST * 4.0, STEEPEST * 4.0);
            self.slope += (slope - self.slope) * share;
        }
        self.was = going.at;
        let before_s = if through.is_some() {
            gait.ahead * gait.stands_for * gait.long_m / going.pace_m_s.max(SLOWEST_M_S)
        } else {
            0.0
        };
        let way = Way {
            going,
            gait,
            up,
            before_s,
            slope: self.slope(),
        };
        let mut feet = self.feet.unwrap_or_else(|| {
            homes.map(|home| {
                let (at, toes) = way.lands(&home, 0.0);
                Foot {
                    at: at - way.before(&home, going.rotation).as_dvec3(),
                    toes,
                    swing: None,
                    normal: up,
                    ground: None,
                    asked: None,
                    is_shy: false,
                    shy_m: Vec3::ZERO,
                }
            })
        });
        for foot in &mut feet {
            foot.at += going.carried_m;
            foot.ground = foot.ground.map(|at| at + going.carried_m);
            foot.asked = foot.asked.map(|at| at + going.carried_m);
            if let Some(swing) = &mut foot.swing {
                swing.from += going.carried_m;
            }
        }
        match through {
            Some(through) => {
                for ((foot, home), through) in feet.iter_mut().zip(homes).zip(through) {
                    way.strides(foot, home, through);
                }
            }
            None => way.stands(&mut feet, homes),
        }
        let back = going.rotation.inverse();
        let ahead = -Vec3::Z;
        let settles = (SETTLES_PER_S * going.dt).min(1.0);
        let mut all = [Footing {
            at: Vec3::ZERO,
            turned_rad: 0.0,
            normal: Vec3::Y,
            does: Does::Rests,
        }; N];
        for ((footing, foot), index) in all.iter_mut().zip(&mut feet).zip(0..N) {
            let (at, toes, does) = match foot.swing {
                None => {
                    if let Some(ground) = foot.ground {
                        let short = (ground - foot.at).as_vec3().dot(up);
                        foot.at += (up * (short * settles)).as_dvec3();
                    }
                    let stands = through.and_then(|all| all.get(index).copied());
                    let does = stands.map_or(Does::Rests, |through| {
                        Does::Stands((through / gait.stands_for).clamp(0.0, 1.0))
                    });
                    (foot.at, foot.toes, does)
                }
                Some(swing) => {
                    let goes = (foot.at - swing.from).as_vec3();
                    let up_m = goes.dot(up);
                    let level = goes - up * up_m;
                    // Up a step first and then on, and on first and then down one.
                    let climbs = if up_m > 0.0 {
                        (swing.share * 1.7).min(1.0)
                    } else {
                        (swing.share * 1.7 - 0.7).max(0.0)
                    };
                    let path = level * eased(swing.share) + up * (up_m * eased(climbs));
                    let turns = turned_rad(swing.from_toes, foot.toes, up) * eased(swing.share);
                    let toes = Quat::from_axis_angle(up, turns).rotate(swing.from_toes);
                    let does = match swing.since {
                        Some(_) => Does::Swings(swing.share),
                        None => Does::Steps(swing.share),
                    };
                    (swing.from + path.as_dvec3(), toes, does)
                }
            };
            *footing = Footing {
                at: back.rotate((at - going.at).as_vec3()),
                turned_rad: turned_rad(ahead, back.rotate(toes), Vec3::Y),
                normal: back.rotate(foot.normal),
                does,
            };
        }
        self.feet = Some(feet);
        all
    }
}

impl Way<'_> {
    /// How long a step on the spot takes now, in seconds.
    fn steps_s(&self) -> f32 {
        self.gait.steps_s / (1.0 + self.going.turns_rad_s.abs() * QUICKER_PER_RAD_S)
    }

    /// Lifts a foot from where it stands.
    fn lifts(&self, foot: &mut Foot, since: Option<f32>) {
        foot.swing = Some(Swing {
            from: foot.at,
            from_toes: foot.toes,
            share: 0.0,
            since,
        });
    }

    /// Has a foot go on toward the place where it is set down in so many seconds.
    fn aims(&self, foot: &mut Foot, home: &Home, in_s: f32) {
        let (at, toes) = self.lands(home, in_s);
        foot.shy_m = if foot.is_shy {
            toes * -SHIES_M
        } else {
            Vec3::ZERO
        };
        foot.at = self.on_ground(at, foot.ground) + foot.shy_m.as_dvec3();
        foot.toes = toes;
    }

    /// A foot of a body that goes somewhere, so far through its stride.
    fn strides(&self, foot: &mut Foot, home: &Home, through: f32) {
        let gait = self.gait;
        let (at, _) = self.lands(home, 0.0);
        let off = (foot.at - at).as_vec3() + self.before(home, self.going.rotation);
        let off_m = (off - self.up * off.dot(self.up)).length();
        if foot.swing.is_none() {
            if through >= gait.stands_for {
                self.lifts(foot, Some(through.min(0.95)));
            } else if off_m > gait.reach_m {
                self.lifts(foot, None);
            }
        }
        let Some(mut swing) = foot.swing else {
            return;
        };
        let left_s = match swing.since {
            Some(since) => {
                let share = (through - since) / (1.0 - since).max(1e-3);
                swing.share = if through < gait.stands_for {
                    1.0
                } else {
                    share.clamp(swing.share, 1.0)
                };
                (1.0 - through).max(0.0) * gait.long_m / self.going.pace_m_s.max(SLOWEST_M_S)
            }
            None => {
                let steps_s = self.steps_s();
                swing.share = (swing.share + self.going.dt / steps_s).min(1.0);
                (1.0 - swing.share) * steps_s
            }
        };
        let is_down = swing.share >= 1.0;
        self.aims(foot, home, if is_down { 0.0 } else { left_s.min(1.0) });
        foot.swing = (!is_down).then_some(swing);
    }

    /// The feet of a body that stays where it is: whichever is furthest from its place is put
    /// there, one after the other, and not more than half of them at once.
    fn stands<const N: usize>(&self, feet: &mut [Foot; N], homes: &[Home; N]) {
        let (strays_m, strays_rad) = self.gait.strays;
        let strays = |foot: &Foot, home: &Home| {
            let (at, toes) = self.lands(home, 0.0);
            let off = (foot.at - self.on_ground(at, foot.ground)).as_vec3();
            let up_m = off.dot(self.up);
            let off_m = (off - self.up * up_m).length();
            let turned = turned_rad(foot.toes, toes, self.up).abs();
            (off_m / strays_m)
                .max(turned / strays_rad)
                .max(up_m.abs() / STRAYS_UP_M)
        };
        // Half of them bear the body meanwhile.
        if feet.iter().filter(|foot| foot.swing.is_some()).count() * 2 < N {
            let far = feet.iter().zip(homes).map(|(foot, home)| {
                let is_down = foot.swing.is_none();
                if is_down { strays(foot, home) } else { 0.0 }
            });
            let most = far.enumerate().max_by(|(_, a), (_, b)| a.total_cmp(b));
            if let Some((index, far)) = most
                && far > 1.0
                && let Some(foot) = feet.get_mut(index)
            {
                self.lifts(foot, None);
            }
        }
        for (foot, home) in feet.iter_mut().zip(homes) {
            let Some(mut swing) = foot.swing else {
                continue;
            };
            let steps_s = self.steps_s();
            swing.since = None;
            swing.share = (swing.share + self.going.dt / steps_s).min(1.0);
            self.aims(foot, home, (1.0 - swing.share) * steps_s);
            foot.swing = (swing.share < 1.0).then_some(swing);
        }
    }
}

/// How far through its stride a foot is, from 0 to 1, when the body is so many radians through
/// it and the foot is set down at a share of it.
pub(crate) fn through(turns_rad: f32, set_down: f32) -> f32 {
    (turns_rad / TAU - set_down).rem_euclid(1.0)
}

/// How far the first of two lengths is swung from hanging down, and how far the joint between
/// them bends, for the end of the second to be so far ahead and down, in metres. `folds` is 1
/// where the joint points ahead, as a knee does, and -1 where it points back, as an elbow does.
pub(crate) fn two_bones(
    (ahead_m, down_m): (f32, f32),
    (upper_m, lower_m): (f32, f32),
    folds: f32,
) -> (f32, f32) {
    let far = ahead_m.hypot(down_m);
    let far = far.clamp((upper_m - lower_m).abs() + 1e-3, upper_m + lower_m - 1e-3);
    let corner = |a: f32, b: f32, across: f32| {
        ((a * a + b * b - across * across) / (2.0 * a * b))
            .clamp(-1.0, 1.0)
            .acos()
    };
    let toward = ahead_m.atan2(down_m);
    let swung = toward + folds * corner(upper_m, far, lower_m);
    (swung, std::f32::consts::PI - corner(upper_m, lower_m, far))
}
