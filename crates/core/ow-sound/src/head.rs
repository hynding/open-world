//! What a head does to a sound that comes from some way, for headphones.
//!
//! Loudspeakers stand before the listener and the sound goes round their head by itself. In
//! headphones it does not, so it has to be worked out: the far ear hears it later and duller than
//! the near one, and the shell of the ear takes other pitches out of it from ahead, from behind
//! and from above. The head is a ball of the usual size, after Woodworth (the delay) and Brown
//! and Duda (the shadow); the shells are two simple filters fitted to what measured ears have in
//! common. No recording of anybody's ears is used.

use crate::SPEED_OF_SOUND_M_S;
use ow_math::Vec3;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Half the width of a head, in metres.
const HEAD_M: f32 = 0.0875;
/// The least that is left of high pitches at the ear away from a sound, against low ones, and
/// how far round the head that is, in radians.
const SHADOW_LEAST: f32 = 0.1;
const SHADOW_AT_RAD: f32 = 150.0 * PI / 180.0;
/// The shell of an ear lifts or takes what is higher than this, in hertz: from ahead by so much
/// that what comes from there sounds as it was made, and from behind it is in the way.
const SHELL_FROM_HZ: f32 = 3_200.0;
const SHELL_AHEAD: f32 = 1.32;
const SHELL_BEHIND: f32 = 0.42;
/// A narrow band is lost in the shell. It goes up as a sound does, from the first of these
/// pitches straight below to the second straight above, in hertz.
const LOST_HZ: (f32, f32) = (5_200.0, 11_500.0);
/// How much of that band is left of what is ahead, and of what is behind or overhead.
const LOST_AHEAD: f32 = 0.3;
const LOST_ELSEWHERE: f32 = 0.75;
/// How narrow the band is.
const LOST_Q: f32 = 2.2;
/// What is nearer than this is at the ear itself, and comes from nowhere, in metres.
const AT_EAR_M: f32 = 0.35;
/// How long it takes to follow a sound that moves, or a head that turns, in seconds.
const FOLLOWS_S: f32 = 0.025;
/// Room for the longest way round a head at the fastest pace there is, in samples. A power of 2.
const ROOM: usize = 256;

/// What one ear gets of a sound.
#[derive(Debug, Clone, Copy, PartialEq)]
struct AtEar {
    /// How much later than it might it arrives, in seconds.
    late_s: f32,
    /// How much of the high pitches arrives, where 1 is as much as of the low ones.
    high: f32,
}

/// What a head makes of one way that a sound comes from.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Way {
    /// The left ear and the right one.
    ears: [AtEar; 2],
    /// How much of the high pitches the shells let through.
    shell: f32,
    /// The pitch that is lost in them, in hertz, and how much of it is left.
    lost_hz: f32,
    lost: f32,
}

impl Way {
    /// A sound with no direction, as it was made.
    const NOWHERE: Self = Self {
        ears: [AtEar {
            late_s: 0.0,
            high: 1.0,
        }; 2],
        shell: 1.0,
        lost_hz: LOST_HZ.1,
        lost: 1.0,
    };

    /// From a place beside the head, in metres to the right of it, above it and behind it.
    fn from(place: Vec3) -> Self {
        let away_m = place.length();
        if !away_m.is_finite() || away_m < 1e-3 {
            return Self::NOWHERE;
        }
        let way = place / away_m;
        let ear = |side: f32| {
            let angle = (way.x * side).clamp(-1.0, 1.0).acos();
            // Straight to the ear, or to the head and then along it.
            let way_m = if angle < FRAC_PI_2 {
                HEAD_M * (1.0 - angle.cos())
            } else {
                HEAD_M * (1.0 + angle - FRAC_PI_2)
            };
            let shade = (angle / SHADOW_AT_RAD * PI).cos();
            AtEar {
                late_s: way_m / SPEED_OF_SOUND_M_S as f32,
                high: (1.0 + SHADOW_LEAST * 0.5) + (1.0 - SHADOW_LEAST * 0.5) * shade,
            }
        };
        let (ahead, up) = (-way.z, way.y);
        let shell = if ahead > 0.0 {
            1.0 + (SHELL_AHEAD - 1.0) * ahead
        } else {
            1.0 + (1.0 - SHELL_BEHIND) * ahead
        };
        // From the height it has over the line through both ears.
        let risen = up.clamp(-1.0, 1.0).asin() / FRAC_PI_2;
        let (low_hz, high_hz) = LOST_HZ;
        let faces = ahead.max(0.0);
        let there = Self {
            ears: [ear(-1.0), ear(1.0)],
            shell,
            lost_hz: low_hz * (high_hz / low_hz).powf(0.5 + 0.5 * risen),
            lost: LOST_ELSEWHERE + (LOST_AHEAD - LOST_ELSEWHERE) * faces,
        };
        // What is right at an ear fills both.
        Self::NOWHERE.towards(&there, (away_m / AT_EAR_M).min(1.0))
    }

    /// Some share of the way from this to another.
    fn towards(&self, to: &Self, share: f32) -> Self {
        let mix = |from: f32, to: f32| from + (to - from) * share;
        let ear = |side: usize| AtEar {
            late_s: mix(self.ears[side].late_s, to.ears[side].late_s),
            high: mix(self.ears[side].high, to.ears[side].high),
        };
        Self {
            ears: [ear(0), ear(1)],
            shell: mix(self.shell, to.shell),
            lost_hz: mix(self.lost_hz, to.lost_hz),
            lost: mix(self.lost, to.lost),
        }
    }

    fn is_near(&self, other: &Self) -> bool {
        let near = |a: f32, b: f32, by: f32| (a - b).abs() < by;
        let ears = self.ears.iter().zip(&other.ears);
        ears.into_iter()
            .all(|(a, b)| near(a.late_s, b.late_s, 1e-7) && near(a.high, b.high, 1e-3))
            && near(self.shell, other.shell, 1e-3)
            && near(self.lost_hz, other.lost_hz, 1.0)
            && near(self.lost, other.lost, 1e-3)
    }
}

/// Lifts or takes what is above a pitch and leaves what is below it.
#[derive(Debug, Clone, Copy, Default)]
struct Shelf {
    b0: f32,
    b1: f32,
    a1: f32,
    kept: f32,
}

impl Shelf {
    /// For a share of the high pitches over `hz`, at so many samples a second.
    fn set(&mut self, high: f32, hz: f32, rate_hz: f32) {
        let (turn, twice) = (TAU * hz, 2.0 * rate_hz);
        let whole = 1.0 / (twice + turn);
        self.b0 = (high * twice + turn) * whole;
        self.b1 = (turn - high * twice) * whole;
        self.a1 = (turn - twice) * whole;
    }

    fn pass(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.kept;
        self.kept = self.b1 * x - self.a1 * y;
        y
    }
}

/// Takes a narrow band out.
#[derive(Debug, Clone, Copy, Default)]
struct Dip {
    b: [f32; 3],
    a: [f32; 2],
    kept: [f32; 2],
}

impl Dip {
    fn set(&mut self, hz: f32, left: f32, rate_hz: f32) {
        let turn = TAU * (hz / rate_hz).min(0.45);
        let (sin, cos) = turn.sin_cos();
        let alpha = sin / (2.0 * LOST_Q);
        let share = left.max(0.01).sqrt();
        let whole = 1.0 / (1.0 + alpha / share);
        self.b = [
            (1.0 + alpha * share) * whole,
            -2.0 * cos * whole,
            (1.0 - alpha * share) * whole,
        ];
        self.a = [-2.0 * cos * whole, (1.0 - alpha / share) * whole];
    }

    fn pass(&mut self, x: f32) -> f32 {
        let y = self.b[0] * x + self.kept[0];
        self.kept[0] = self.b[1] * x - self.a[0] * y + self.kept[1];
        self.kept[1] = self.b[2] * x - self.a[1] * y;
        y
    }
}

/// A head that one sound is heard with through headphones.
///
/// It is told where the sound is and given its samples, and answers with those of both ears. It
/// follows what moves without a click. What it takes for a sample is a few dozen sums, whatever
/// the way.
#[derive(Debug, Clone)]
pub struct Head {
    rate_hz: f32,
    now: Way,
    wanted: Way,
    /// Whether nothing was heard yet: then it is there at once.
    is_new: bool,
    shell: Shelf,
    lost: Dip,
    shadows: [Shelf; 2],
    /// What was heard of late, for the ear that it reaches later.
    line: [f32; ROOM],
    at: usize,
}

impl Head {
    /// A head for a sound with so many samples a second, which comes from nowhere yet.
    pub fn new(rate_hz: u32) -> Self {
        let mut head = Self {
            rate_hz: rate_hz.max(8_000) as f32,
            now: Way::NOWHERE,
            wanted: Way::NOWHERE,
            is_new: true,
            shell: Shelf::default(),
            lost: Dip::default(),
            shadows: [Shelf::default(); 2],
            line: [0.0; ROOM],
            at: 0,
        };
        head.set_filters();
        head
    }

    /// The sound is at a place from now on: so many metres to the right of the head, above it and
    /// behind it. At nothing it has no direction and is heard as it was made.
    pub fn hear_from(&mut self, place: Vec3) {
        self.wanted = Way::from(place);
    }

    fn set_filters(&mut self) {
        let now = self.now;
        self.shell.set(now.shell, SHELL_FROM_HZ, self.rate_hz);
        self.lost.set(now.lost_hz, now.lost, self.rate_hz);
        // The pitch whose wave goes round the head once.
        let shadow_hz = 2.0 * SPEED_OF_SOUND_M_S as f32 / HEAD_M / TAU;
        for (shadow, ear) in self.shadows.iter_mut().zip(now.ears) {
            shadow.set(ear.high, shadow_hz, self.rate_hz);
        }
    }

    /// Hears the next samples, so many of them: each pair is a sample as both sides have it, and
    /// becomes that of the left ear and that of the right. Short runs of up to some hundred
    /// follow what moves best.
    pub fn hear<'a>(
        &mut self,
        many: usize,
        samples: impl Iterator<Item = (&'a mut f32, &'a mut f32)>,
    ) {
        if many == 0 {
            return;
        }
        if self.is_new {
            self.now = self.wanted;
            self.set_filters();
        }
        let before = self.now;
        if !self.is_new && !before.is_near(&self.wanted) {
            let run_s = many as f32 / self.rate_hz;
            let share = 1.0 - (-run_s / FOLLOWS_S).exp();
            self.now = before.towards(&self.wanted, share);
            self.set_filters();
        }
        self.is_new = false;
        let most = (ROOM - 2) as f32;
        let late = |way: &Way| {
            way.ears
                .map(|ear| (ear.late_s * self.rate_hz).clamp(0.0, most))
        };
        let (mut late_now, until) = (late(&before), late(&self.now));
        let step = [0, 1].map(|side| (until[side] - late_now[side]) / many as f32);
        for (left, right) in samples.take(many) {
            let heard = (*left + *right) * 0.5;
            self.at = (self.at + 1) % ROOM;
            self.line[self.at] = self.lost.pass(self.shell.pass(heard));
            for (side, out) in [left, right].into_iter().enumerate() {
                late_now[side] += step[side];
                let whole = late_now[side] as usize;
                let along = late_now[side] - whole as f32;
                let newer = self.line[(self.at + ROOM - whole) % ROOM];
                let older = self.line[(self.at + ROOM - whole - 1) % ROOM];
                *out = self.shadows[side].pass(newer + (older - newer) * along);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 48_000;

    fn hear(head: &mut Head, run: &mut [[f32; 2]]) {
        let many = run.len();
        head.hear(many, run.iter_mut().map(|[left, right]| (left, right)));
    }

    /// A tone of some pitch as both ears hear it from a place, once it has settled.
    fn tone(hz: f32, place: Vec3) -> Vec<[f32; 2]> {
        let mut head = Head::new(RATE);
        head.hear_from(place);
        let mut samples: Vec<[f32; 2]> = (0..9_600)
            .map(|at| [(TAU * hz * at as f32 / RATE as f32).sin(); 2])
            .collect();
        for run in samples.chunks_mut(128) {
            hear(&mut head, run);
        }
        samples.split_off(4_800)
    }

    /// How loud each ear hears a pitch from a place, in decibels against how it was made.
    fn level_db(hz: f32, place: Vec3) -> [f32; 2] {
        let heard = tone(hz, place);
        [0, 1].map(|side| {
            let power = heard.iter().map(|both| both[side].powi(2)).sum::<f32>();
            10.0 * (power / heard.len() as f32 * 2.0).log10()
        })
    }

    /// How much later the left ear hears a click from a place than the right, in milliseconds.
    fn later_ms(place: Vec3) -> f32 {
        let mut head = Head::new(RATE);
        head.hear_from(place);
        // A low thump, whose middle can be found between samples.
        let mut samples: Vec<[f32; 2]> = (0..960)
            .map(|at| [(-((at as f32 - 300.0) / 60.0).powi(2)).exp(); 2])
            .collect();
        hear(&mut head, &mut samples);
        let middle = |side: usize| {
            let whole: f32 = samples.iter().map(|both| both[side]).sum();
            let moment: f32 = (samples.iter().enumerate())
                .map(|(at, both)| at as f32 * both[side])
                .sum();
            moment / whole
        };
        (middle(0) - middle(1)) * 1_000.0 / RATE as f32
    }

    const AHEAD: Vec3 = Vec3::new(0.0, 0.0, -10.0);
    const BEHIND: Vec3 = Vec3::new(0.0, 0.0, 10.0);
    const RIGHT: Vec3 = Vec3::new(10.0, 0.0, 0.0);
    const LEFT: Vec3 = Vec3::new(-10.0, 0.0, 0.0);
    const ABOVE: Vec3 = Vec3::new(0.0, 7.0, -7.0);
    const BELOW: Vec3 = Vec3::new(0.0, -7.0, -7.0);

    #[test]
    fn the_far_ear_hears_later() {
        // Measured heads have 0.65 ms from straight aside, and up to 0.9 for low pitches.
        let right = later_ms(RIGHT);
        assert!((0.6..0.92).contains(&right), "{right} ms");
        assert!((later_ms(LEFT) + right).abs() < 0.01);
        for place in [AHEAD, BEHIND, ABOVE, BELOW] {
            assert!(later_ms(place).abs() < 1e-3);
        }
        let aslant = later_ms(Vec3::new(5.0, 0.0, -8.66));
        assert!((0.25..0.5).contains(&aslant), "{aslant} ms");
    }

    #[test]
    fn the_far_ear_hears_high_pitches_least() {
        let [left, right] = level_db(200.0, RIGHT);
        assert!((right - left) < 3.0, "{left} {right}");
        let [left, right] = level_db(6_000.0, RIGHT);
        assert!((12.0..25.0).contains(&(right - left)), "{left} {right}");
        let [left, right] = level_db(6_000.0, LEFT);
        assert!(left - right > 12.0);
    }

    #[test]
    fn what_is_ahead_sounds_as_it_was_made_and_what_is_behind_is_duller() {
        for hz in [100.0, 500.0, 2_000.0, 4_000.0] {
            let [left, right] = level_db(hz, AHEAD);
            assert!(
                left.abs() < 2.5 && (left - right).abs() < 0.1,
                "{hz} {left}"
            );
        }
        for hz in [5_000.0, 12_000.0] {
            let (ahead, behind) = (level_db(hz, AHEAD)[0], level_db(hz, BEHIND)[0]);
            assert!(
                (4.0..14.0).contains(&(ahead - behind)),
                "{hz} {ahead} {behind}"
            );
        }
        let low = level_db(150.0, AHEAD)[0] - level_db(150.0, BEHIND)[0];
        assert!(low.abs() < 0.6, "{low}");
    }

    #[test]
    fn height_moves_the_pitch_that_is_lost() {
        let lowest = |place: Vec3| {
            (0..40)
                .map(|step| 4_000.0 * 1.03_f32.powi(step))
                .min_by(|a, b| level_db(*a, place)[0].total_cmp(&level_db(*b, place)[0]))
                .unwrap()
        };
        let (below, level, above) = (lowest(BELOW), lowest(AHEAD), lowest(ABOVE));
        assert!(
            below * 1.1 < level && level * 1.1 < above,
            "{below} {level} {above}"
        );
    }

    #[test]
    fn what_has_no_direction_is_heard_as_it_was_made() {
        for hz in [100.0, 1_000.0, 9_000.0] {
            for level in level_db(hz, Vec3::ZERO) {
                assert!(level.abs() < 0.1, "{hz} {level}");
            }
        }
        let near = level_db(8_000.0, Vec3::new(0.05, 0.0, 0.0));
        let far = level_db(8_000.0, RIGHT);
        assert!(
            (near[0] - near[1]).abs() * 3.0 < (far[0] - far[1]).abs(),
            "{near:?}"
        );
    }

    #[test]
    fn a_sound_goes_round_the_head_without_a_click() {
        let mut head = Head::new(RATE);
        let mut samples: Vec<[f32; 2]> = (0..RATE)
            .map(|at| [(TAU * 300.0 * at as f32 / RATE as f32).sin() * 0.5; 2])
            .collect();
        for (at, run) in samples.chunks_mut(128).enumerate() {
            let turn = at as f32 * 0.05;
            // It leaps to the other side once.
            let side = if at > 200 { -1.0 } else { 1.0 };
            head.hear_from(Vec3::new(turn.sin() * side, 0.3, -turn.cos()) * 4.0);
            hear(&mut head, run);
        }
        // The tone itself goes up by 0.02 from one sample to the next at the most.
        for side in 0..2 {
            let steps = samples
                .windows(2)
                .map(|two| (two[1][side] - two[0][side]).abs());
            let most = steps.fold(0.0, f32::max);
            assert!(most < 0.06, "{most}");
        }
        assert!(samples.iter().flatten().all(|one| one.is_finite()));
        head.hear_from(Vec3::splat(f32::NAN));
        let mut more = [[0.1; 2]; 64];
        hear(&mut head, &mut more);
        assert!(more.iter().flatten().all(|one| one.is_finite()));
    }
}
