//! How low someone keeps on their feet: crouching, sliding and rolling.
//!
//! All of it is asked for with the control that swims down in water. Held on
//! foot it crouches, pressed at a sprint it slides, and held on the way down it
//! turns a hard landing into a roll. Whoever is low goes under what they would
//! otherwise walk into, and stays low until there is room to stand up.

use crate::CharacterRules;
use crate::motor::{Character, Ground, Intent, Mode, Surroundings, flat};
use ow_math::DVec3;

/// Slower than this a slide is over, in metres per second.
const SLIDE_ENDS_M_S: f64 = 1.6;
/// The least time a slide takes, for a control that is only tapped, in seconds.
const SLIDES_AT_LEAST_S: f64 = 0.35;
/// Water deeper than this is not slid through, in metres.
const SLIDE_WATER_M: f64 = 0.25;
/// How hard someone who slides can steer, in metres per second squared.
const SLIDE_STEERS_M_S2: f64 = 2.5;
/// How fast someone has to go over the ground to roll as they land, in metres
/// per second.
const ROLL_NEEDS_M_S: f64 = 0.8;

/// How someone on their feet holds their body.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) enum Stance {
    /// Upright.
    #[default]
    Upright,
    /// Bent low.
    Crouched,
    /// Sliding along the ground, for so many seconds now.
    Sliding { for_s: f64 },
    /// Rolling over the shoulder, for so many seconds more.
    Rolling { left_s: f64 },
}

impl Character {
    /// Whether they are bent low on their feet.
    pub fn is_crouched(&self) -> bool {
        self.mode == Mode::OnFoot && self.stance == Stance::Crouched
    }

    /// Whether they slide along the ground.
    pub fn is_sliding(&self) -> bool {
        self.mode == Mode::OnFoot && matches!(self.stance, Stance::Sliding { .. })
    }

    /// Whether they roll out of a landing.
    pub fn is_rolling(&self) -> bool {
        self.mode == Mode::OnFoot && matches!(self.stance, Stance::Rolling { .. })
    }

    /// Whether they are low on their feet in any of these ways.
    pub fn is_low(&self) -> bool {
        self.mode == Mode::OnFoot && self.stance != Stance::Upright
    }

    /// How far up from their feet their body reaches, in metres.
    pub fn body_height_m(&self, rules: &CharacterRules) -> f64 {
        if self.is_low() {
            rules.crouch_height_m.min(rules.height_m)
        } else {
            rules.height_m
        }
    }

    /// Takes up how they hold themselves for the step to come.
    pub(crate) fn take_stance(
        &mut self,
        dt: f64,
        (intent, wish): (&Intent, DVec3),
        rules: &CharacterRules,
        world: &dyn Surroundings,
        water: Option<f64>,
    ) {
        if self.mode != Mode::OnFoot {
            self.stance = Stance::Upright;
            return;
        }
        let asks = intent.dive && self.is_alive();
        let speed = flat(self.velocity).length();
        let is_dry = water.is_none_or(|surface| surface - self.position.y < SLIDE_WATER_M);
        let begins_slide = asks
            && !self.low_held
            && is_dry
            && speed >= rules.slide_from_m_s
            && wish.dot(self.velocity) > 0.0;
        let wanted = match self.stance {
            Stance::Rolling { left_s } if left_s > dt => Stance::Rolling {
                left_s: left_s - dt,
            },
            Stance::Sliding { for_s }
                if speed > SLIDE_ENDS_M_S
                    && is_dry
                    && (asks || for_s < SLIDES_AT_LEAST_S)
                    && self.is_alive() =>
            {
                Stance::Sliding { for_s: for_s + dt }
            }
            _ if begins_slide => Stance::Sliding { for_s: 0.0 },
            _ if asks => Stance::Crouched,
            _ => Stance::Upright,
        };
        let rises = wanted == Stance::Upright && self.stance != Stance::Upright;
        self.stance = if rises && !self.may_stand(rules, world) {
            Stance::Crouched
        } else {
            wanted
        };
    }

    /// Whether there is room over someone low to stand up.
    pub(crate) fn may_stand(&self, rules: &CharacterRules, world: &dyn Surroundings) -> bool {
        !self.is_low() || world.has_room(self.position, self.body_height_m(rules), rules.height_m)
    }

    /// Lands at `speed_m_s`, downward, with the control held to keep low when
    /// `is_ready`. Returns how much of that speed a roll takes the harm out of,
    /// in metres per second.
    pub(crate) fn rolls_out(
        &mut self,
        speed_m_s: f64,
        is_ready: bool,
        rules: &CharacterRules,
    ) -> f64 {
        let rolls = is_ready
            && self.is_alive()
            && speed_m_s >= rules.roll_from_m_s
            && flat(self.velocity).length() >= ROLL_NEEDS_M_S;
        if !rolls {
            return 0.0;
        }
        self.stance = Stance::Rolling {
            left_s: rules.roll_s.max(0.0),
        };
        rules.roll_saves_m_s.clamp(0.0, speed_m_s)
    }

    /// How fast someone who slides or rolls goes `dt` seconds on, in metres per
    /// second over the ground, or nothing for whoever goes by their feet.
    pub(crate) fn carried_on(
        &self,
        dt: f64,
        wish: DVec3,
        ground: Ground,
        rules: &CharacterRules,
    ) -> Option<DVec3> {
        let now = flat(self.velocity);
        let way = now.try_normalize()?;
        match self.stance {
            Stance::Upright | Stance::Crouched => None,
            // Over and on, at a run at least.
            Stance::Rolling { .. } => {
                let least = rules
                    .run_speed_m_s
                    .min(now.length() + dt * rules.gravity_m_s2);
                Some(way * now.length().max(least))
            }
            Stance::Sliding { .. } => {
                let normal = ground.normal.as_dvec3();
                let pull = flat(normal) * (rules.gravity_m_s2 * normal.y * dt);
                let aside = wish - way * wish.dot(way);
                let pushed = now + pull + aside * (SLIDE_STEERS_M_S2 * dt);
                let speed = pushed.length();
                let drag = rules.slide_friction.max(0.0) * rules.gravity_m_s2 * normal.y * dt;
                let most = rules.slide_most_m_s.max(rules.slide_from_m_s);
                let kept = (speed - drag).clamp(0.0, most);
                Some(pushed * (kept / speed.max(1e-9)))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::motor::{Blocked, Gait, StepReport};
    use ow_math::Vec3;

    const DT: f64 = 1.0 / 60.0;

    /// Ground that falls to the north by `falls` metres for each metre, with a
    /// beam across the way whose underside is at `beam_m`.
    struct Yard {
        falls: f64,
        beam_m: Option<f64>,
    }

    /// Where the beam begins and ends, in metres north.
    const BEAM_M: (f64, f64) = (8.0, 14.0);
    const OPEN: Yard = Yard {
        falls: 0.0,
        beam_m: None,
    };

    impl Surroundings for Yard {
        fn ground(&self, _: f64, south_m: f64, _: f64) -> Option<Ground> {
            Some(Ground {
                height_m: south_m * self.falls,
                normal: Vec3::new(0.0, 1.0, -self.falls as f32).normalize_or(Vec3::Y),
            })
        }

        fn water_m(&self, _: f64, _: f64) -> Option<f64> {
            None
        }

        fn sweep(&self, feet: DVec3, motion: DVec3) -> Option<Blocked> {
            self.sweep_low(feet, motion, 1.8)
        }

        fn sweep_low(&self, feet: DVec3, motion: DVec3, height_m: f64) -> Option<Blocked> {
            let beam_m = self.beam_m?;
            let face = -BEAM_M.0 + 0.3;
            let meets = height_m > beam_m && feet.z >= face - 1e-9 && feet.z + motion.z < face;
            meets.then_some(Blocked {
                distance_m: feet.z - face,
                normal: Vec3::Z,
            })
        }

        fn has_room(&self, feet: DVec3, _: f64, to_m: f64) -> bool {
            let is_under = (BEAM_M.0..BEAM_M.1).contains(&-feet.z);
            !(is_under && self.beam_m.is_some_and(|beam_m| beam_m < to_m))
        }
    }

    fn goes(
        who: &mut Character,
        seconds: f64,
        (sprint, dive): (bool, bool),
        world: &Yard,
    ) -> Vec<StepReport> {
        let intent = Intent {
            forward: 1.0,
            sprint,
            dive,
            ..Intent::default()
        };
        let rules = CharacterRules::realistic();
        (0..(seconds / DT).round() as usize)
            .map(|_| who.step(DT, &intent, &rules, world))
            .collect()
    }

    fn someone() -> Character {
        Character::new(DVec3::ZERO, 0.0, &CharacterRules::realistic())
    }

    #[test]
    fn someone_crouched_goes_slowly_and_stands_up_again() {
        let rules = CharacterRules::realistic();
        let mut who = someone();
        let reports = goes(&mut who, 2.0, (true, true), &OPEN);
        assert_eq!(reports.last().unwrap().gait, Gait::Crouch);
        assert!((flat(who.velocity).length() - rules.crouch_speed_m_s).abs() < 1e-6);
        assert_eq!(who.body_height_m(&rules), rules.crouch_height_m);
        // Nobody sprints like that, so it costs no breath.
        assert_eq!(who.stamina_s, rules.stamina_s);
        goes(&mut who, 0.5, (false, false), &OPEN);
        assert!(!who.is_low());
        assert_eq!(who.body_height_m(&rules), rules.height_m);
    }

    #[test]
    fn a_low_beam_stops_a_walker_and_lets_someone_low_under_it() {
        let world = Yard {
            falls: 0.0,
            beam_m: Some(1.4),
        };
        let mut who = someone();
        goes(&mut who, 5.0, (false, false), &world);
        assert!(-who.position.z < BEAM_M.0, "{who:?}");
        // Under it, and with no room to stand up there.
        goes(&mut who, 2.0, (false, true), &world);
        let reports = goes(&mut who, 0.5, (false, false), &world);
        assert!((BEAM_M.0..BEAM_M.1).contains(&-who.position.z), "{who:?}");
        assert_eq!(reports.last().unwrap().gait, Gait::Crouch);
        // Nor does anybody jump there.
        let jump = Intent {
            jump: true,
            ..Intent::default()
        };
        who.step(DT, &jump, &CharacterRules::realistic(), &world);
        assert_eq!(who.mode, Mode::OnFoot);
        // Out on the other side they stand up by themselves.
        goes(&mut who, 6.0, (false, false), &world);
        assert!(-who.position.z > BEAM_M.1 && !who.is_low(), "{who:?}");
    }

    #[test]
    fn a_sprint_becomes_a_slide_that_ends_crouched() {
        let mut who = someone();
        goes(&mut who, 1.5, (true, false), &OPEN);
        let from = who.position;
        let reports = goes(&mut who, 2.0, (true, true), &OPEN);
        let slid_s = DT * reports.iter().filter(|r| r.gait == Gait::Slide).count() as f64;
        assert!((0.6..1.6).contains(&slid_s), "slid for {slid_s} s");
        assert!(reports.iter().all(|r| r.gait != Gait::Sprint));
        assert_eq!(reports.last().unwrap().gait, Gait::Crouch);
        let went_m = (who.position - from).length();
        assert!((4.0..8.0).contains(&went_m), "{went_m}");
        // A tap is enough for a short one, and a run is too slow for any.
        let mut taps = someone();
        goes(&mut taps, 1.5, (true, false), &OPEN);
        goes(&mut taps, DT, (true, true), &OPEN);
        assert!(taps.is_sliding());
        goes(&mut taps, 0.6, (true, false), &OPEN);
        assert!(!taps.is_low());
        let mut runs = someone();
        goes(&mut runs, 1.5, (false, false), &OPEN);
        goes(&mut runs, DT, (false, true), &OPEN);
        assert!(runs.is_crouched());
    }

    #[test]
    fn a_slide_goes_farther_down_a_slope_and_never_too_fast() {
        let slid_m = |falls: f64| {
            let world = Yard {
                falls,
                beam_m: None,
            };
            let mut who = someone();
            goes(&mut who, 1.5, (true, false), &world);
            let from = who.position;
            let reports = goes(&mut who, 6.0, (true, true), &world);
            let steps = reports.iter().take_while(|r| r.gait == Gait::Slide).count();
            let most = CharacterRules::realistic().slide_most_m_s;
            assert!(flat(who.velocity).length() <= most + 1e-6);
            assert!(steps > 0, "no slide where it falls {falls}");
            if steps == reports.len() {
                f64::MAX
            } else {
                (who.position - from).length()
            }
        };
        assert!(slid_m(0.25) > slid_m(0.0));
        assert_eq!(slid_m(0.8), f64::MAX);
    }

    #[test]
    fn a_roll_takes_the_harm_out_of_a_landing() {
        let rules = CharacterRules::realistic();
        let falls = |dive: bool, ahead_m_s: f64| {
            let mut who = someone();
            who.position.y = 3.2;
            who.mode = Mode::Falling;
            who.velocity.z = -ahead_m_s;
            let reports = goes(&mut who, 1.8, (false, dive), &OPEN);
            let landed = reports.iter().find(|r| r.landed_m_s.is_some());
            let rolled = reports.iter().any(|r| r.gait == Gait::Roll);
            (who, landed.unwrap().softened_m_s, rolled)
        };
        let (plain, softened, rolled) = falls(false, 3.0);
        assert!(plain.health < rules.health && !rolled && softened == 0.0);
        let (who, softened, rolled) = falls(true, 3.0);
        assert!(rolled && softened > 0.0);
        assert_eq!(who.health, rules.health);
        // It is over soon, and goes on forward.
        assert!(!who.is_rolling() && who.position.z < -2.5, "{who:?}");
    }
}
