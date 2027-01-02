//! A row of rings on chains, to be swung along by hand from one to the next.
//!
//! Somebody who hangs from a ring is a pendulum: they push with their legs in time with the
//! swing until they reach the next ring, take it at arm's length and swing through under it.

use ow_rules::rule_struct;

rule_struct! {
    /// The rows of rings on the beach, and those who swing along them.
    pub struct RingsRules under "rings" {
        /// 1 has rows of rings; 0 has none.
        enabled: 1.0,
        /// The hour people come to swing, 0 to 24.
        from_hour: 9.0,
        /// The hour they go home, 0 to 24.
        until_hour: 19.0,
        /// The share of the days, 0 to 1, on which somebody of the town swings there.
        used_share: 0.85,
        /// How hard somebody pushes with their legs, in radians per second for each second.
        push_rad_s2: 0.4,
        /// The share of the swing that is lost in each second, 0 to 1.
        drag_per_s: 0.12,
        /// The furthest to a side somebody swings by pushing, in radians.
        most_swing_rad: 0.7,
        /// The shortest time somebody of the town rests on the ground between two turns, in
        /// seconds.
        rests_least_s: 6.0,
        /// The longest they do, in seconds.
        rests_most_s: 16.0,
    }
}

/// How many rings are in a row.
pub const RINGS: usize = 10;
/// How far apart two rings hang, in metres.
pub const RINGS_APART_M: f64 = 2.3;
/// How far under the beam the hand on a ring is, in metres.
pub const RING_HANGS_M: f64 = 2.1;
/// How far under the hand the middle of whoever hangs there is, in metres.
const MIDDLE_UNDER_M: f64 = 1.0;
/// How far off a ring may be, along the row, from the middle of whoever takes it, in metres.
const ARM_REACHES_M: f64 = 1.3;
/// The pull of the Earth, in metres per second squared.
const GRAVITY_M_S2: f64 = 9.81;
/// Slower than this they are as good as at rest, in radians per second.
const RESTS_RAD_S: f64 = 0.05;
/// Slower than this they are near enough the end of a swing to take the next ring, in radians
/// per second.
const TAKES_UNDER_RAD_S: f64 = 0.3;

/// A ring on its chain, or whoever hangs from it: how far off straight down it is, and how
/// fast it turns, both positive along the row.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RingSwing {
    /// How far it is off straight down, in radians.
    pub angle_rad: f64,
    /// How fast that grows, in radians per second.
    pub turn_rad_s: f64,
}

impl RingSwing {
    /// One tick of `dt` seconds of a pendulum of a length in metres.
    fn swing(&mut self, long_m: f64, push_rad_s2: f64, drag_per_s: f64, dt: f64) {
        let pull = -GRAVITY_M_S2 / long_m * self.angle_rad.sin();
        self.turn_rad_s += (pull + push_rad_s2 - drag_per_s * self.turn_rad_s) * dt;
        self.angle_rad += self.turn_rad_s * dt;
    }

    /// One tick of `dt` seconds of a ring nobody holds. It comes to rest in a few seconds.
    pub fn step_loose(&mut self, dt: f64) {
        /// The share of its swing an empty ring loses in a second.
        const LOSES_PER_S: f64 = 1.2;
        self.swing(RING_HANGS_M, 0.0, LOSES_PER_S, dt);
        if self.angle_rad.abs() < 0.01 && self.turn_rad_s.abs() < RESTS_RAD_S {
            *self = Self::default();
        }
    }
}

/// Somebody on a row of rings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RingSwinger {
    /// The ring they hold, counted along the row from 0.
    pub ring: usize,
    /// How they swing.
    pub swing: RingSwing,
    /// How many rings they have taken since they left the ground, without the first.
    pub taken: u32,
}

impl RingSwinger {
    /// Somebody who has just taken hold of a ring from the ground.
    pub fn on(ring: usize) -> Self {
        Self {
            ring: ring.min(RINGS - 1),
            swing: RingSwing::default(),
            taken: 0,
        }
    }

    /// One tick of `dt` seconds of swinging. `push` is how hard they push, from 0 to 1 to go
    /// up the row and to -1 to go down it; at 0 they let the swing die. `is_free` says which
    /// rings nobody else holds. Returns the ring they let go of when they take another.
    pub fn step(
        &mut self,
        push: f64,
        is_free: impl Fn(usize) -> bool,
        rules: &RingsRules,
        dt: f64,
    ) -> Option<(usize, RingSwing)> {
        let long_m = RING_HANGS_M + MIDDLE_UNDER_M;
        let push = push.clamp(-1.0, 1.0);
        let way = if push > 0.0 { 1.0 } else { -1.0 };
        // They kick with the swing whichever way it goes, and out of rest the way they want.
        let with = if self.swing.turn_rad_s.abs() < RESTS_RAD_S {
            way
        } else {
            self.swing.turn_rad_s.signum()
        };
        let kick = if self.highest_rad() < rules.most_swing_rad {
            rules.push_rad_s2.max(0.0) * push.abs() * with
        } else {
            0.0
        };
        self.swing.swing(long_m, kick, rules.drag_per_s, dt);
        if push == 0.0 || !(0.0..TAKES_UNDER_RAD_S).contains(&(self.swing.turn_rad_s * way)) {
            return None;
        }
        let next = self
            .ring
            .checked_add_signed(if way > 0.0 { 1 } else { -1 })
            .filter(|next| *next < RINGS && is_free(*next))?;
        let short_m = RINGS_APART_M * way - long_m * self.swing.angle_rad.sin();
        if short_m.abs() > ARM_REACHES_M {
            return None;
        }
        let left = (self.ring, self.swing);
        // What they had of height and speed they keep, and from behind the new ring they
        // swing through under it.
        let had = self.energy(long_m);
        let angle_rad = (-short_m / long_m).clamp(-1.0, 1.0).asin();
        let height = GRAVITY_M_S2 * long_m * (1.0 - angle_rad.cos());
        let speed_m_s = (2.0 * (had - height)).max(0.0).sqrt();
        self.ring = next;
        self.taken += 1;
        self.swing = RingSwing {
            angle_rad,
            turn_rad_s: way * speed_m_s / long_m,
        };
        Some(left)
    }

    /// What they have of height and speed, in joules for each kilogram.
    fn energy(&self, long_m: f64) -> f64 {
        let speed_m_s = self.swing.turn_rad_s * long_m;
        GRAVITY_M_S2 * long_m * (1.0 - self.swing.angle_rad.cos()) + 0.5 * speed_m_s * speed_m_s
    }

    /// How far to a side the swing takes them, in radians.
    fn highest_rad(&self) -> f64 {
        let long_m = RING_HANGS_M + MIDDLE_UNDER_M;
        let cos = 1.0 - self.energy(long_m) / (GRAVITY_M_S2 * long_m);
        cos.clamp(-1.0, 1.0).acos()
    }

    /// How fast they go when they let go now: along the row and up, in metres per second.
    pub fn speed_m_s(&self) -> (f64, f64) {
        let speed_m_s = self.swing.turn_rad_s * (RING_HANGS_M + MIDDLE_UNDER_M);
        let (sin, cos) = self.swing.angle_rad.sin_cos();
        (speed_m_s * cos, speed_m_s * sin)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 60.0;

    /// Swings for some seconds and returns the time each ring was taken, in seconds.
    fn swings(on: &mut RingSwinger, push: f64, seconds: f64, taken: Option<usize>) -> Vec<f64> {
        let rules = RingsRules::default();
        let mut times = Vec::new();
        for tick in 0..(seconds / DT) as u32 {
            if on
                .step(push, |ring| Some(ring) != taken, &rules, DT)
                .is_some()
            {
                times.push(f64::from(tick) * DT);
            }
            assert!(on.swing.angle_rad.abs() < 1.1, "{on:?}");
        }
        times
    }

    #[test]
    fn whoever_pushes_gets_from_one_end_to_the_other_and_back() {
        let mut on = RingSwinger::on(0);
        let there = swings(&mut on, 1.0, 45.0, None);
        assert_eq!((on.ring, on.taken), (RINGS - 1, RINGS as u32 - 1));
        // A few swings to begin with, and then a ring for every swing or two.
        assert!(there[0] > 2.0 && there[0] < 12.0, "{there:?}");
        assert!(there[8] < 40.0, "{there:?}");
        assert!(there.windows(2).all(|pair| pair[1] - pair[0] > 0.5));
        swings(&mut on, -1.0, 45.0, None);
        assert_eq!(on.ring, 0);
    }

    #[test]
    fn whoever_does_nothing_hangs_still_and_a_held_ring_is_not_taken() {
        let mut on = RingSwinger::on(3);
        assert!(swings(&mut on, 0.0, 5.0, None).is_empty());
        assert_eq!(on, RingSwinger::on(3));
        assert!(swings(&mut on, 1.0, 20.0, Some(4)).is_empty());
        assert!(on.highest_rad() > 0.4, "{on:?}");
        // Without a push the swing dies.
        swings(&mut on, 0.0, 60.0, None);
        assert!(on.highest_rad() < 0.1, "{on:?}");
        assert_eq!(on.ring, 3);
    }

    #[test]
    fn a_ring_let_go_comes_to_rest() {
        let mut ring = RingSwing {
            angle_rad: 0.5,
            turn_rad_s: 0.0,
        };
        for _ in 0..(15.0 / DT) as u32 {
            ring.step_loose(DT);
        }
        assert_eq!(ring, RingSwing::default());
    }
}
