//! A diving board: whoever stands on it bends it, and it throws them up again, a little higher
//! each time they push off with it. Who leaves it at its tip turns over in the air and goes into
//! the water cleanly or flat.

use ow_rules::rule_struct;
use std::f64::consts::{FRAC_PI_2, PI};

rule_struct! {
    /// The diving boards at swimming pools.
    pub struct DivingRules under "diving" {
        /// 1 has diving boards at pools; 0 has none.
        enabled: 1.0,
        /// The share of the pools with room enough for a board that have one, 0 to 1.
        share: 0.35,
        /// How fast somebody walks along a board, in metres per second.
        walks_m_s: 1.1,
        /// How hard somebody pushes off as the board throws them up, in metres per second
        /// squared.
        push_m_s2: 15.0,
        /// The highest over the board they get themselves that way, in metres.
        highest_m: 1.5,
        /// How fast they go forward when they leave it, in metres per second.
        leaves_m_s: 1.7,
        /// How fast a stretched body turns over, in radians per second.
        turns_rad_s: 3.0,
        /// How fast one that is tucked up does, in radians per second.
        tucked_rad_s: 8.5,
        /// What coming down flat on the water takes of somebody's health, 0 to 1.
        flat_hurts: 0.05,
    }
}

/// The pull of the Earth, in metres per second squared.
const GRAVITY_M_S2: f64 = 9.81;
/// How long a board is, in metres.
pub const BOARD_LONG_M: f64 = 3.2;
/// Where along it from its back end it lies on its roller, in metres: behind that it does not
/// bend.
pub const BOARD_ROLLER_M: f64 = 1.5;
/// How stiff the tip is with somebody on it, as the rate it swings at in radians per second.
const TIP_RAD_S: f64 = 9.5;
/// What of a swing is lost in a second by somebody who pushes off, and by somebody who wants to
/// stand still.
const LOSES_PER_S: f64 = 0.35;
const STILLS_PER_S: f64 = 7.0;
/// How stiff an empty board is, in the same way, and what its swing loses.
const EMPTY_RAD_S: f64 = 30.0;
const EMPTY_LOSES_PER_S: f64 = 3.5;
/// The longest step the swing of a board is worked out in, in seconds.
const STEP_S: f64 = 0.005;
/// How close to the tip somebody can leave it, in metres.
const TIP_WITHIN_M: f64 = 0.12;
/// A stick pushed less than this is no push.
const PUSHES_FROM: f64 = 0.3;
/// How fast somebody in the air changes how they turn, in radians per second squared.
const CHANGES_RAD_S2: f64 = 24.0;
/// How strongly somebody who stretches out makes for the next way straight up and down.
const STRAIGHTENS_PER_S: f64 = 7.0;
/// The most points there are for a dive, for how clean it is and for each half turn.
const CLEAN_POINTS: f64 = 5.0;
const HALF_TURN_POINTS: f64 = 1.25;
const MOST_POINTS: f64 = 10.0;

/// Somebody on a diving board.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct BoardRider {
    /// How far they are from its back end, in metres.
    pub along_m: f64,
    /// How high their feet are over the board at rest, in metres: less than 0 while they bend
    /// it.
    pub up_m: f64,
    /// How fast they rise, in metres per second.
    pub up_m_s: f64,
}

impl BoardRider {
    /// How much the board gives where they are, from 0 on its stand to 1 at its tip.
    fn gives(&self) -> f64 {
        ((self.along_m - BOARD_ROLLER_M) / (BOARD_LONG_M - BOARD_ROLLER_M)).clamp(0.0, 1.0)
    }

    /// Whether they are far enough out to leave it.
    pub fn is_at_tip(&self) -> bool {
        self.along_m > BOARD_LONG_M - TIP_WITHIN_M
    }

    /// How far down they bend the front of it, in radians.
    pub fn bends_rad(&self) -> f64 {
        let out_m = self.along_m - BOARD_ROLLER_M;
        if out_m > 0.05 {
            (-self.up_m / out_m).max(0.0).atan()
        } else {
            0.0
        }
    }

    /// One tick of `dt` seconds of somebody who walks forward or back as `ahead` says from 1 to
    /// -1, and pushes off or stands still. Returns true once they leave it at its tip.
    pub fn step(&mut self, ahead: f64, pushes: bool, rules: &DivingRules, dt: f64) -> bool {
        let ahead = if ahead.abs() < PUSHES_FROM {
            0.0
        } else {
            ahead.clamp(-1.0, 1.0)
        };
        self.along_m =
            (self.along_m + ahead * rules.walks_m_s.max(0.0) * dt).clamp(0.0, BOARD_LONG_M);
        let gives = self.gives();
        if gives < 0.1 {
            (self.up_m, self.up_m_s) = (0.0, 0.0);
            return false;
        }
        // Nearer the stand it is stiffer.
        let stiff = (TIP_RAD_S / gives).powi(2);
        let steps = (dt / STEP_S).ceil().max(1.0);
        let step_s = dt / steps;
        for _ in 0..steps as u32 {
            let is_on = self.up_m <= 0.0;
            let mut pull = -GRAVITY_M_S2;
            if is_on {
                pull -= stiff * self.up_m;
                let loses = if pushes { LOSES_PER_S } else { STILLS_PER_S };
                pull -= loses * self.up_m_s;
                // What they have from their speed and from the bent board together.
                let swing = self.up_m_s * self.up_m_s + stiff * self.up_m * self.up_m;
                let highest_m = self.up_m + swing * 0.5 / GRAVITY_M_S2;
                if pushes && self.up_m_s >= 0.0 && highest_m < rules.highest_m * gives {
                    pull += rules.push_m_s2.max(0.0) * gives;
                }
            }
            self.up_m_s += pull * step_s;
            self.up_m += self.up_m_s * step_s;
            if is_on && self.up_m > 0.0 && self.is_at_tip() && ahead > 0.0 && pushes {
                return true;
            }
        }
        false
    }

    /// Whether their feet are on it.
    pub fn is_on(&self) -> bool {
        self.up_m <= 0.0
    }
}

/// A board nobody stands on, which swings on for a while.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct EmptyBoard {
    /// How far down its front is bent, in radians.
    pub bend_rad: f64,
    /// How fast that grows, in radians per second.
    pub turn_rad_s: f64,
}

impl EmptyBoard {
    /// One tick of `dt` seconds.
    pub fn step(&mut self, dt: f64) {
        if self.bend_rad.abs() < 0.002 && self.turn_rad_s.abs() < 0.05 {
            *self = Self::default();
            return;
        }
        let steps = (dt / STEP_S).ceil().max(1.0);
        for _ in 0..steps as u32 {
            let pull =
                -EMPTY_RAD_S * EMPTY_RAD_S * self.bend_rad - EMPTY_LOSES_PER_S * self.turn_rad_s;
            self.turn_rad_s += pull * dt / steps;
            self.bend_rad += self.turn_rad_s * dt / steps;
        }
    }
}

/// Somebody in the air between a board and the water.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Dive {
    /// How far they have turned over, forward more than 0, in radians: half a turn has them
    /// upside down.
    pub turned_rad: f64,
    /// How fast that grows, in radians per second.
    pub turn_rad_s: f64,
}

/// How somebody came into the water.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Entry {
    /// How many half turns they made: 1 is head first, 2 a somersault.
    pub half_turns: u32,
    /// How straight they were, from 0 for flat to 1.
    pub clean: f64,
}

impl Dive {
    /// One tick of `dt` seconds of somebody who leans forward or back as `lean` says from 1 to
    /// -1, tucked up or stretched out. Whoever does neither straightens up for the water.
    pub fn step(&mut self, lean: f64, is_tucked: bool, rules: &DivingRules, dt: f64) {
        let lean = lean.clamp(-1.0, 1.0);
        let fast = if is_tucked {
            rules.tucked_rad_s
        } else {
            rules.turns_rad_s
        };
        let wanted = if lean.abs() > PUSHES_FROM {
            lean * fast
        } else if is_tucked && self.turn_rad_s.abs() > 0.5 {
            fast * self.turn_rad_s.signum()
        } else {
            let straight = (self.turned_rad / PI).round() * PI;
            let most = rules.turns_rad_s;
            ((straight - self.turned_rad) * STRAIGHTENS_PER_S).clamp(-most, most)
        };
        let most = CHANGES_RAD_S2 * dt;
        self.turn_rad_s += (wanted - self.turn_rad_s).clamp(-most, most);
        self.turned_rad += self.turn_rad_s * dt;
    }

    /// How they would come into the water now.
    pub fn entry(&self) -> Entry {
        let half_turns = (self.turned_rad.abs() / PI).round();
        let off_rad = (self.turned_rad.abs() - half_turns * PI).abs();
        Entry {
            half_turns: half_turns as u32,
            clean: (1.0 - off_rad / FRAC_PI_2).clamp(0.0, 1.0),
        }
    }
}

impl Entry {
    /// Whether they came down flat.
    pub fn is_flat(&self) -> bool {
        self.clean < 0.35
    }

    /// What judges would give for it, 0 to 10.
    pub fn points(&self) -> f64 {
        if self.is_flat() {
            return 0.0;
        }
        let turns = f64::from(self.half_turns) * HALF_TURN_POINTS * self.clean;
        (self.clean * CLEAN_POINTS + turns).min(MOST_POINTS)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 60.0;

    fn at_tip() -> BoardRider {
        BoardRider {
            along_m: BOARD_LONG_M,
            ..BoardRider::default()
        }
    }

    fn highest(rider: &mut BoardRider, ticks: u32, rules: &DivingRules) -> f64 {
        let mut up_m = f64::MIN;
        for _ in 0..ticks {
            assert!(!rider.step(0.0, true, rules, DT));
            up_m = up_m.max(rider.up_m);
        }
        up_m
    }

    #[test]
    fn it_throws_whoever_pushes_off_higher_each_time_up_to_a_height() {
        let rules = DivingRules::default();
        let mut rider = at_tip();
        let first = highest(&mut rider, 60, &rules);
        let later = highest(&mut rider, 240, &rules);
        assert!(first > 0.0 && first < 0.6, "{first}");
        assert!(later > first + 0.4, "{first} {later}");
        let last = highest(&mut rider, 1_200, &rules);
        assert!(last < rules.highest_m + 0.25, "{last}");
        for _ in 0..360 {
            rider.step(0.0, false, &rules, DT);
        }
        assert!(
            rider.is_on() && rider.up_m < -0.05 && rider.up_m_s.abs() < 0.1,
            "{rider:?}"
        );
    }

    #[test]
    fn it_is_stiff_over_its_stand_and_one_leaves_it_only_at_its_tip() {
        let rules = DivingRules::default();
        let mut rider = BoardRider::default();
        assert!(!rider.step(0.0, true, &rules, DT));
        assert_eq!(rider.up_m, 0.0);
        let mut ticks = 0;
        while !rider.step(1.0, true, &rules, DT) {
            ticks += 1;
            assert!(ticks < 1_200, "{rider:?}");
        }
        assert!(rider.is_at_tip() && rider.up_m_s > 0.5, "{rider:?}");
    }

    #[test]
    fn a_dive_turns_over_and_straightens_for_the_water() {
        let rules = DivingRules::default();
        let mut dive = Dive::default();
        for tick in 0..66 {
            dive.step(if tick < 36 { 1.0 } else { 0.0 }, false, &rules, DT);
        }
        let entry = dive.entry();
        assert!(entry.half_turns == 1 && entry.clean > 0.8, "{dive:?}");
        let mut flip = Dive::default();
        for tick in 0..66 {
            let turns = tick < 42;
            flip.step(f64::from(u8::from(turns)), turns, &rules, DT);
        }
        let over = flip.entry();
        assert!(over.half_turns == 2 && over.clean > 0.7, "{flip:?}");
        assert!(over.points() > entry.points());
        let flat = Dive {
            turned_rad: FRAC_PI_2,
            turn_rad_s: 0.0,
        };
        assert!(flat.entry().is_flat() && flat.entry().points() == 0.0);
    }

    #[test]
    fn an_empty_board_comes_to_rest() {
        let mut board = EmptyBoard {
            bend_rad: 0.15,
            turn_rad_s: 0.0,
        };
        let mut least = 0.0_f64;
        for _ in 0..300 {
            board.step(DT);
            least = least.min(board.bend_rad);
        }
        assert!(least < -0.05);
        assert_eq!(board, EmptyBoard::default());
    }
}
