//! Being knocked down, getting up, and running from trouble.
//!
//! Nobody is killed by any of this: with the rules as shipped a person
//! struck by a car goes down, lies for a few seconds, gets up and walks
//! on, and the people who saw it run. How hard it is, and whether it
//! happens at all, is in the `conflict` rules.

use ow_math::hypot;
use ow_rules::rule_struct;

rule_struct! {
    /// How people come to harm and what follows.
    pub struct ConflictRules under "conflict" {
        /// 1 lets people be knocked down; 0 leaves everyone on their feet.
        enabled: 1.0,
        /// 1 has people on their feet stand in the way of a player on
        /// foot; 0 lets players walk through them.
        solid: 1.0,
        /// Something moving slower than this does not knock anyone
        /// down, in metres per second.
        knock_least_m_s: 2.0,
        /// How long someone knocked down lies before getting up, in seconds.
        down_seconds: 5.0,
        /// How long getting up takes, in seconds.
        rise_seconds: 1.5,
        /// How fast someone struck is thrown, as a multiple of the speed
        /// of what struck them, 0 to 2. A little over 1 throws them
        /// clear of a car that brakes.
        throw_share: 1.1,
        /// How fast someone struck is thrown upward, in metres per second.
        lift_m_s: 2.5,
        /// How quickly someone sliding on the ground loses speed, in
        /// metres per second squared.
        slide_m_s2: 9.0,
        /// People this near someone being knocked down run, in metres.
        flee_within_m: 25.0,
        /// How long they run for, in seconds.
        flee_seconds: 12.0,
        /// How many times their walking speed they run at.
        flee_speed_times: 2.4,
        /// What knocking someone down costs whoever did it, in dollars.
        fine_dollars: 75.0,
        /// A player who lands faster than this is knocked down, in
        /// metres per second.
        fall_knock_m_s: 9.0,
        /// How far in front of them a player on foot can push someone,
        /// in metres.
        push_reach_m: 1.6,
        /// How fast someone pushed is sent backwards, in metres per second.
        push_m_s: 3.0,
        /// How long someone pushed over sits before getting up, in seconds.
        push_down_seconds: 2.0,
        /// People this near a push hurry away, in metres.
        push_seen_within_m: 8.0,
        /// How long a player keeps hold of someone of middling boldness
        /// before they struggle free, in seconds. 0 lets nobody be held.
        hold_seconds: 8.0,
    }
}

/// The pull of gravity, in metres per second squared.
const G_M_S2: f64 = 9.806_65;

/// How fast someone pushed leaves the ground, as a share of the speed
/// they are pushed at.
const PUSH_HOP_SHARE: f64 = 0.3;

/// How someone is holding up.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Composure {
    /// Going about their day.
    #[default]
    Calm,
    /// Running from something, for this many more seconds.
    Fleeing {
        /// The seconds of running left.
        left_s: f64,
    },
    /// Knocked down, for this many more seconds.
    Down {
        /// The seconds of lying left.
        left_s: f64,
    },
    /// Getting up, for this many more seconds.
    Rising {
        /// The seconds of getting up left.
        left_s: f64,
    },
    /// Standing up to whoever struck them, for this many more seconds
    /// unless they are struck again.
    Fighting {
        /// The seconds of it left.
        left_s: f64,
    },
    /// On their feet and kept where they are, by somebody's hands or by a
    /// net, for this many more seconds.
    Held {
        /// The seconds until they work themselves free.
        left_s: f64,
    },
    /// On their feet and walking back to where they were going.
    Returning,
}

impl Composure {
    /// True while they are on the ground or getting up from it.
    pub fn is_down(self) -> bool {
        matches!(self, Self::Down { .. } | Self::Rising { .. })
    }

    /// True while they lie flat.
    pub fn is_flat(self) -> bool {
        matches!(self, Self::Down { .. })
    }

    /// True when `dt` more seconds of lying are the last.
    pub fn is_about_to_rise(self, dt: f64) -> bool {
        matches!(self, Self::Down { left_s } if left_s <= dt)
    }

    /// How much of getting up is done, 0 to 1, or `None` when they are not
    /// getting up.
    pub fn risen_share(self, rules: &ConflictRules) -> Option<f64> {
        match self {
            Self::Rising { left_s } => {
                Some((1.0 - left_s / rules.rise_seconds.max(1e-3)).clamp(0.0, 1.0))
            }
            _ => None,
        }
    }

    /// True while they are running from something.
    pub fn is_fleeing(self) -> bool {
        matches!(self, Self::Fleeing { .. })
    }

    /// True while they stand up to whoever struck them.
    pub fn is_fighting(self) -> bool {
        matches!(self, Self::Fighting { .. })
    }

    /// True while something or somebody keeps them where they are.
    pub fn is_held(self) -> bool {
        matches!(self, Self::Held { .. })
    }

    /// Has them kept where they are for `seconds`, if the rules allow
    /// anyone to be. Someone held already is held for the longer of the
    /// two. Returns true when they are held.
    pub fn hold(&mut self, seconds: f64, rules: &ConflictRules) -> bool {
        if rules.enabled < 0.5 || self.is_down() || !seconds.is_finite() || seconds <= 0.0 {
            return false;
        }
        let left_s = match self {
            Self::Held { left_s } => left_s.max(seconds),
            _ => seconds,
        };
        *self = Self::Held { left_s };
        true
    }

    /// True when they can be knocked down: anyone on their feet.
    pub fn can_be_knocked(self) -> bool {
        !self.is_down()
    }

    /// Knocks them down, if the rules allow it and whatever struck them
    /// was moving at `speed_m_s` or more. Returns true when they went down.
    pub fn knock(&mut self, speed_m_s: f64, rules: &ConflictRules) -> bool {
        if rules.enabled < 0.5
            || !self.can_be_knocked()
            || !speed_m_s.is_finite()
            || speed_m_s < rules.knock_least_m_s
        {
            return false;
        }
        *self = Self::Down {
            left_s: rules.down_seconds.max(0.0),
        };
        true
    }

    /// Has them lose their footing, whatever the rules say about
    /// conflict: the ground moved, nobody did it. Returns true when
    /// they went down.
    pub fn fall(&mut self, rules: &ConflictRules) -> bool {
        if !self.can_be_knocked() {
            return false;
        }
        *self = Self::Down {
            left_s: rules.down_seconds.max(0.0),
        };
        true
    }

    /// Sets them running whatever the rules say about conflict.
    /// Returns true when they started to run.
    pub fn startle(&mut self, seconds: f64) -> bool {
        match self {
            Self::Calm if seconds > 0.0 => {
                *self = Self::Fleeing { left_s: seconds };
                true
            }
            _ => false,
        }
    }

    /// Pushes them over, if the rules allow it: a shorter time down
    /// than a blow from a car. Returns true when they went down.
    pub fn push(&mut self, rules: &ConflictRules) -> bool {
        if rules.enabled < 0.5 || !self.can_be_knocked() || rules.push_m_s <= 0.0 {
            return false;
        }
        *self = Self::Down {
            left_s: rules.push_down_seconds.max(0.0),
        };
        true
    }

    /// Sets someone calm to running; those already running run on for
    /// the full time again. Returns true when they started to run.
    pub fn frighten(&mut self, rules: &ConflictRules) -> bool {
        let left_s = rules.flee_seconds.max(0.0);
        match self {
            Self::Calm if rules.enabled >= 0.5 && left_s > 0.0 => {
                *self = Self::Fleeing { left_s };
                true
            }
            Self::Fleeing { left_s: left } => {
                *left = left.max(left_s);
                false
            }
            _ => false,
        }
    }

    /// Lets `dt` seconds pass. Someone down gets up when their time is
    /// over, then walks back; someone running calms down.
    pub fn pass(&mut self, dt: f64, rules: &ConflictRules) {
        let dt = dt.max(0.0);
        *self = match *self {
            Self::Down { left_s } if left_s > dt => Self::Down {
                left_s: left_s - dt,
            },
            Self::Down { .. } => Self::Rising {
                left_s: rules.rise_seconds.max(0.0),
            },
            Self::Rising { left_s } if left_s > dt => Self::Rising {
                left_s: left_s - dt,
            },
            Self::Rising { .. } => Self::Returning,
            Self::Fleeing { left_s } if left_s > dt => Self::Fleeing {
                left_s: left_s - dt,
            },
            Self::Fleeing { .. } => Self::Calm,
            Self::Fighting { left_s } if left_s > dt => Self::Fighting {
                left_s: left_s - dt,
            },
            Self::Fighting { .. } => Self::Returning,
            Self::Held { left_s } if left_s > dt => Self::Held {
                left_s: left_s - dt,
            },
            Self::Held { .. } => Self::Returning,
            other => other,
        };
    }
}

/// Someone thrown by a blow: where they are and how they are moving,
/// in metres east, north and up of some fixed point, and metres per second.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Thrown {
    /// Where they were struck: east and north, in metres.
    pub from: (f64, f64),
    /// Where they are: east, north and up, in metres.
    pub at: (f64, f64, f64),
    /// How they are moving: east, north and up, in metres per second.
    pub velocity: (f64, f64, f64),
}

impl Thrown {
    /// Someone at `at` struck by something moving at `struck_by`, both
    /// east, north and up.
    pub fn new(at: (f64, f64, f64), struck_by: (f64, f64, f64), rules: &ConflictRules) -> Self {
        let share = rules.throw_share.clamp(0.0, 2.0);
        Self {
            from: (at.0, at.1),
            at,
            velocity: (
                struck_by.0 * share,
                struck_by.1 * share,
                rules.lift_m_s.max(0.0),
            ),
        }
    }

    /// Someone at `at` pushed by hand towards the compass direction
    /// `heading_rad`: sent backwards at the push's speed with a small hop.
    pub fn pushed(at: (f64, f64, f64), heading_rad: f64, rules: &ConflictRules) -> Self {
        let speed = rules.push_m_s.max(0.0);
        Self {
            from: (at.0, at.1),
            at,
            velocity: (
                heading_rad.sin() * speed,
                heading_rad.cos() * speed,
                (speed * PUSH_HOP_SHARE).min(rules.lift_m_s.max(0.0)),
            ),
        }
    }

    /// Moves them for `dt` seconds over ground at `ground_up_m`: through
    /// the air under gravity, then sliding to a stop. Returns true once
    /// they lie still.
    pub fn step(&mut self, dt: f64, ground_up_m: f64, rules: &ConflictRules) -> bool {
        let dt = dt.max(0.0);
        self.at.0 += self.velocity.0 * dt;
        self.at.1 += self.velocity.1 * dt;
        self.at.2 += self.velocity.2 * dt;
        if self.at.2 > ground_up_m {
            self.velocity.2 -= G_M_S2 * dt;
            return false;
        }
        self.at.2 = ground_up_m;
        self.velocity.2 = 0.0;
        let speed = hypot(self.velocity.0, self.velocity.1);
        let slower = speed - rules.slide_m_s2.max(0.0) * dt;
        if slower <= 0.0 || speed <= 0.0 {
            self.velocity = (0.0, 0.0, 0.0);
            return true;
        }
        let keep = slower / speed;
        self.velocity.0 *= keep;
        self.velocity.1 *= keep;
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn someone_who_strikes_back_cools_off_and_can_be_knocked_down() {
        let rules = ConflictRules::default();
        let mut person = Composure::Fighting { left_s: 1.0 };
        assert!(person.is_fighting() && person.can_be_knocked());
        assert!(!person.frighten(&rules), "someone bold does not run");
        person.pass(0.6, &rules);
        assert!(person.is_fighting());
        person.pass(0.6, &rules);
        assert_eq!(person, Composure::Returning);
        let mut struck = Composure::Fighting { left_s: 1.0 };
        assert!(struck.knock(8.0, &rules) && struck.is_flat());
    }

    #[test]
    fn someone_held_stays_until_they_are_free_and_can_still_be_knocked_down() {
        let rules = ConflictRules::default();
        let mut person = Composure::Calm;
        assert!(person.hold(2.0, &rules) && person.hold(1.0, &rules));
        assert_eq!(person, Composure::Held { left_s: 2.0 });
        assert!(!person.frighten(&rules), "they cannot run");
        person.pass(1.5, &rules);
        assert!(person.is_held());
        person.pass(1.0, &rules);
        assert_eq!(person, Composure::Returning);
        assert!(person.hold(2.0, &rules) && person.knock(8.0, &rules));
        assert!(!person.hold(2.0, &rules), "nobody on the ground is held");
        let off = ConflictRules {
            enabled: 0.0,
            ..rules
        };
        assert!(!Composure::Calm.hold(2.0, &off));
    }

    #[test]
    fn someone_struck_goes_down_gets_up_and_walks_back() {
        let rules = ConflictRules::default();
        let mut person = Composure::Calm;
        assert!(!person.knock(1.0, &rules), "a nudge knocks nobody down");
        assert!(person.knock(8.0, &rules));
        assert!(person.is_flat() && !person.can_be_knocked());
        assert!(!person.knock(8.0, &rules), "nobody is knocked down twice");
        assert!(!person.frighten(&rules), "someone down does not run");
        let mut seconds = 0.0;
        while person.is_flat() {
            person.pass(0.1, &rules);
            seconds += 0.1;
            assert!(seconds < 60.0);
        }
        assert!((seconds - rules.down_seconds).abs() < 0.2, "{seconds}");
        assert!(person.is_down(), "getting up takes a moment");
        for _ in 0..30 {
            person.pass(0.1, &rules);
        }
        assert_eq!(person, Composure::Returning);
    }

    #[test]
    fn someone_frightened_runs_for_a_while_and_calms_down() {
        let rules = ConflictRules::default();
        let mut person = Composure::Calm;
        assert!(person.frighten(&rules));
        assert!(person.is_fleeing());
        person.pass(5.0, &rules);
        assert!(!person.frighten(&rules), "they are running already");
        person.pass(rules.flee_seconds - 0.5, &rules);
        assert!(person.is_fleeing(), "a second fright starts the time again");
        person.pass(1.0, &rules);
        assert_eq!(person, Composure::Calm);
    }

    #[test]
    fn someone_pushed_sits_down_a_step_back_and_is_up_sooner() {
        let rules = ConflictRules::default();
        let mut person = Composure::Calm;
        assert!(person.push(&rules));
        assert!(!person.push(&rules), "nobody is pushed over twice");
        let mut thrown = Thrown::pushed((0.0, 0.0, 0.0), std::f64::consts::FRAC_PI_2, &rules);
        let mut seconds = 0.0;
        while !thrown.step(0.01, 0.0, &rules) {
            seconds += 0.01;
            assert!(seconds < 5.0);
        }
        assert!(thrown.at.0 > 0.4 && thrown.at.0 < 3.0, "{thrown:?}");
        assert!(thrown.at.1.abs() < 1e-6);
        person.pass(rules.push_down_seconds + 0.1, &rules);
        assert!(!person.is_flat());
        let off = ConflictRules {
            enabled: 0.0,
            ..rules
        };
        assert!(!Composure::Calm.clone().push(&off));
    }

    #[test]
    fn with_conflict_off_nobody_falls_or_runs() {
        let rules = ConflictRules {
            enabled: 0.0,
            ..ConflictRules::default()
        };
        let mut person = Composure::Calm;
        assert!(!person.knock(30.0, &rules));
        assert!(!person.frighten(&rules));
        assert_eq!(person, Composure::Calm);
    }

    #[test]
    fn someone_thrown_flies_lands_and_slides_to_a_stop() {
        let rules = ConflictRules::default();
        let mut thrown = Thrown::new((0.0, 0.0, 0.0), (0.0, 20.0, 0.0), &rules);
        assert!((thrown.velocity.1 - 22.0).abs() < 1e-9);
        let (mut highest, mut seconds) = (0.0_f64, 0.0);
        while !thrown.step(0.01, 0.0, &rules) {
            highest = highest.max(thrown.at.2);
            seconds += 0.01;
            assert!(seconds < 30.0);
        }
        assert!(highest > 0.2 && highest < 0.5, "{highest}");
        // About half a second in the air and a slide of v squared over 2a.
        assert!(thrown.at.1 > 30.0 && thrown.at.1 < 45.0, "{thrown:?}");
        assert_eq!(thrown.at.2, 0.0);
        assert_eq!(thrown.velocity, (0.0, 0.0, 0.0));
        assert!(thrown.at.0.abs() < 1e-9);
    }
}
