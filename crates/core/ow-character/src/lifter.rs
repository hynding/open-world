//! Lift balloons and gas thrusters: what hangs on a thing to carry it up or to push it along.
//!
//! How hard each pulls or pushes is worked out here from how strong it is set, how full it is
//! and how the thing already moves, so that a crate does not leave like a bullet and several
//! balloons on one car share the work.

use ow_rules::rule_struct;

rule_struct! {
    /// The balloons and thrusters a line launcher hangs on things.
    pub struct LifterRules under "lifters" {
        /// 1 lets people hang them on things; 0 does not.
        enabled: 1.0,
        /// The most balloons one person has out at once, and the most thrusters. The oldest
        /// goes first.
        most: 10.0,
        /// What a full balloon at its strongest lifts with in the air at sea level, in newtons.
        balloon_n: 9000.0,
        /// The fastest balloons carry something up, in metres per second.
        rises_m_s: 6.0,
        /// How high over where it was let up a balloon still lifts, in metres.
        ceiling_m: 250.0,
        /// How long it takes to fill a balloon or to let the gas out, in seconds.
        fills_s: 1.5,
        /// What a thruster at its strongest pushes with, in newtons.
        thruster_n: 20000.0,
        /// The fastest thrusters push something along, in metres per second.
        thrust_m_s: 55.0,
        /// The hardest thrusters push something, in metres per second for each second.
        most_m_s2: 60.0,
        /// How long the gas of a thruster lasts at its strongest, in seconds.
        burns_s: 20.0,
        /// How long an empty one takes to fill again while it is still, in seconds.
        refills_s: 12.0,
        /// How long thrusters that are set to wait do so, in seconds.
        waits_s: 3.0,
        /// How much the speed of a thing changes at once for a thruster on it to take that as
        /// a knock, in metres per second.
        knock_m_s: 2.5,
    }
}

/// How many steps there are from the weakest to the strongest.
pub const LIFTER_STEPS: u8 = 5;
/// How soon a balloon gets what hangs on it to the speed it rises with, in seconds.
const RISES_IN_S: f64 = 0.6;
/// How soon a thruster gives up pushing as the thing nears its fastest, as a share of that.
const FADES_FROM: f64 = 0.8;
/// Over the last share of its height a balloon lifts less and less.
const THINS_FROM: f64 = 0.7;
/// How much of its speed something loses there in a second, as a share.
const WALLOWS_PER_S: f64 = 0.8;
/// A thing that turns faster than this is not turned further, in radians per second.
const SPINS_RAD_S: f64 = 5.0;
/// Gas left in a thruster below which it does not light again, 0 to 1.
const LIGHTS_FROM: f64 = 0.1;

/// How something a lifter hangs on moves and what it weighs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hauled {
    /// Its weight for this one lifter, in kilograms: that of the whole thing shared out among
    /// all that lift it or push it.
    pub share_kg: f64,
    /// How fast it goes the way the lifter takes it, in metres per second.
    pub goes_m_s: f64,
}

/// The share of its greatest strength that a step gives, 0 to 1.
pub fn strength_of(step: u8) -> f64 {
    f64::from(step.clamp(1, LIFTER_STEPS)) / f64::from(LIFTER_STEPS)
}

/// The step after this one, which begins at the weakest again after the strongest.
pub fn next_step(step: u8) -> u8 {
    step.clamp(0, LIFTER_STEPS) % LIFTER_STEPS + 1
}

/// The share of a push beside the middle of a thing that still turns it, when it turns with so
/// many radians per second already.
pub fn turns_share(spins_rad_s: f64) -> f64 {
    (1.0 - spins_rad_s.abs() / SPINS_RAD_S).clamp(0.0, 1.0)
}

/// A balloon that hangs on something.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Balloon {
    /// How strong it is set, 1 to [`LIFTER_STEPS`].
    pub step: u8,
    /// Whether it is being filled, or the gas is let out.
    pub is_up: bool,
    /// How full it is, 0 to 1.
    pub full: f64,
}

impl Balloon {
    /// Lets `dt` seconds pass and returns how hard it lifts, in newtons. It is `over_m` metres
    /// above where it was let up, and the air there weighs `air` times what it does at sea
    /// level with the gravity of Earth: nothing floats where there is none. Something free
    /// needs `gravity_m_s2` to hang still.
    pub fn step(
        &mut self,
        dt: f64,
        hauled: Hauled,
        (over_m, air, gravity_m_s2): (f64, f64, f64),
        rules: &LifterRules,
    ) -> f64 {
        let change = dt.max(0.0) / rules.fills_s.max(0.05);
        let aim = if self.is_up { 1.0 } else { 0.0 };
        self.full += (aim - self.full).clamp(-change, change);
        let high = over_m / rules.ceiling_m.max(1.0);
        let thins = ((1.0 - high) / (1.0 - THINS_FROM)).clamp(0.0, 1.0);
        let most_n =
            rules.balloon_n.max(0.0) * strength_of(self.step) * self.full * thins * air.max(0.0);
        // Near the ceiling it wallows in the thin air, and comes to rest.
        let wallows = hauled.share_kg.max(0.0) * self.full * (1.0 - thins) * WALLOWS_PER_S;
        let most_n = (most_n - wallows * hauled.goes_m_s).max(0.0);
        // It slows as it nears its speed, and holds back what goes up faster.
        let wanted_m_s2 = (rules.rises_m_s.max(0.0) - hauled.goes_m_s) / RISES_IN_S + gravity_m_s2;
        let lift_n = most_n.min(hauled.share_kg.max(0.0) * wanted_m_s2.max(0.0));
        if lift_n.is_finite() { lift_n } else { 0.0 }
    }
}

/// When a thruster goes off.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Fires {
    /// As soon as its owner says so.
    #[default]
    AtOnce,
    /// Some seconds after that.
    Later,
    /// After that, as soon as what it hangs on is knocked.
    Knocked,
}

impl Fires {
    /// The one after this.
    pub fn next(self) -> Self {
        match self {
            Self::AtOnce => Self::Later,
            Self::Later => Self::Knocked,
            Self::Knocked => Self::AtOnce,
        }
    }
}

/// What a thruster does now.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Burn {
    /// Nothing.
    #[default]
    Off,
    /// It goes off in so many seconds.
    In(f64),
    /// It goes off when what it hangs on is knocked.
    AtKnock,
    /// It pushes.
    On,
}

/// A thruster that hangs on something.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Thruster {
    /// How strong it is set, 1 to [`LIFTER_STEPS`].
    pub step: u8,
    /// What it does now.
    pub burn: Burn,
    /// How much of its gas is left, 0 to 1.
    pub gas: f64,
}

impl Thruster {
    /// Has it go off as `fires` says.
    pub fn light(&mut self, fires: Fires, rules: &LifterRules) {
        self.burn = match fires {
            Fires::AtOnce => Burn::On,
            Fires::Later => Burn::In(rules.waits_s.max(0.0)),
            Fires::Knocked => Burn::AtKnock,
        };
    }

    /// Lets `dt` seconds pass and returns how hard it pushes, in newtons. What it hangs on has
    /// changed its speed by `knocked_m_s` metres per second since the last time.
    pub fn step(&mut self, dt: f64, knocked_m_s: f64, hauled: Hauled, rules: &LifterRules) -> f64 {
        let dt = dt.max(0.0);
        self.burn = match self.burn {
            Burn::In(left_s) if left_s <= dt => Burn::On,
            Burn::In(left_s) => Burn::In(left_s - dt),
            Burn::AtKnock if knocked_m_s >= rules.knock_m_s => Burn::On,
            burn => burn,
        };
        if self.burn != Burn::On {
            self.gas = (self.gas + dt / rules.refills_s.max(0.1)).min(1.0);
            return 0.0;
        }
        let strength = strength_of(self.step);
        self.gas -= dt * strength / rules.burns_s.max(0.1);
        if self.gas <= 0.0 {
            self.gas = 0.0;
            self.burn = Burn::Off;
            return 0.0;
        }
        let fastest_m_s = rules.thrust_m_s.max(0.1);
        let near = (1.0 - hauled.goes_m_s / fastest_m_s) / (1.0 - FADES_FROM);
        let most_n = hauled.share_kg.max(0.0) * rules.most_m_s2.max(0.0);
        let push_n = (rules.thruster_n.max(0.0) * strength).min(most_n) * near.clamp(0.0, 1.0);
        if push_n.is_finite() { push_n } else { 0.0 }
    }

    /// Whether there is gas enough in it to go off.
    pub fn can_light(&self) -> bool {
        self.gas >= LIGHTS_FROM
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 60.0;
    const G: f64 = 9.81;

    /// Hangs so many balloons on something of `mass_kg` for some seconds. Returns how high it
    /// is then and how fast it rises.
    fn lifted(mass_kg: f64, count: u32, step: u8, seconds: f64, air: f64) -> (f64, f64) {
        let rules = LifterRules::default();
        let mut balloon = Balloon {
            step,
            is_up: true,
            full: 0.0,
        };
        let (mut high_m, mut up_m_s) = (0.0_f64, 0.0_f64);
        for _ in 0..(seconds / DT) as u32 {
            let hauled = Hauled {
                share_kg: mass_kg / f64::from(count),
                goes_m_s: up_m_s,
            };
            let lift_n = balloon.step(DT, hauled, (high_m, air, G), &rules) * f64::from(count);
            up_m_s += (lift_n / mass_kg - G) * DT;
            high_m += up_m_s * DT;
            if high_m <= 0.0 {
                (high_m, up_m_s) = (0.0, up_m_s.max(0.0));
            }
        }
        (high_m, up_m_s)
    }

    #[test]
    fn balloons_carry_a_crate_and_enough_of_them_a_car() {
        let (high_m, up_m_s) = lifted(20.0, 1, 1, 10.0, 1.0);
        assert!(high_m > 40.0 && (4.0..6.5).contains(&up_m_s), "{high_m}");
        // One does not lift a car; three do, and never faster than the rules say.
        assert_eq!(lifted(1_500.0, 1, LIFTER_STEPS, 5.0, 1.0).0, 0.0);
        let (high_m, up_m_s) = lifted(1_500.0, 3, LIFTER_STEPS, 10.0, 1.0);
        assert!(high_m > 30.0 && up_m_s < 6.5, "{high_m} {up_m_s}");
        // Nothing floats where there is no air.
        assert_eq!(lifted(20.0, 4, LIFTER_STEPS, 5.0, 0.0).0, 0.0);
    }

    #[test]
    fn a_balloon_stops_below_its_ceiling_and_comes_down_when_emptied() {
        let (high_m, up_m_s) = lifted(1_000.0, 2, LIFTER_STEPS, 120.0, 1.0);
        let ceiling_m = LifterRules::default().ceiling_m;
        assert!((ceiling_m * THINS_FROM..ceiling_m).contains(&high_m));
        assert!(up_m_s.abs() < 1.0, "{up_m_s}");
        let mut balloon = Balloon {
            step: 3,
            is_up: false,
            full: 1.0,
        };
        let hauled = Hauled {
            share_kg: 1_000.0,
            goes_m_s: 0.0,
        };
        let rules = LifterRules::default();
        for _ in 0..120 {
            balloon.step(DT, hauled, (0.0, 1.0, G), &rules);
        }
        assert_eq!(balloon.full, 0.0);
    }

    /// Pushes something for some seconds and returns how fast it goes then.
    fn pushed(thruster: &mut Thruster, mass_kg: f64, seconds: f64, knock_m_s: f64) -> f64 {
        let rules = LifterRules::default();
        let mut goes_m_s = 0.0;
        for _ in 0..(seconds / DT) as u32 {
            let hauled = Hauled {
                share_kg: mass_kg,
                goes_m_s,
            };
            goes_m_s += thruster.step(DT, knock_m_s, hauled, &rules) / mass_kg * DT;
        }
        goes_m_s
    }

    fn full(step: u8, burn: Burn) -> Thruster {
        Thruster {
            step,
            burn,
            gas: 1.0,
        }
    }

    #[test]
    fn a_thruster_launches_a_crate_and_runs_dry() {
        let rules = LifterRules::default();
        let mut thruster = full(LIFTER_STEPS, Burn::On);
        let goes_m_s = pushed(&mut thruster, 20.0, 1.0, 0.0);
        assert!((30.0..rules.thrust_m_s).contains(&goes_m_s), "{goes_m_s}");
        let weak = pushed(&mut full(1, Burn::On), 1_500.0, 1.0, 0.0);
        let strong = pushed(&mut full(LIFTER_STEPS, Burn::On), 1_500.0, 1.0, 0.0);
        assert!(strong > weak * 4.0 && weak > 1.0, "{weak} {strong}");
        pushed(&mut thruster, 20.0, rules.burns_s, 0.0);
        // It went off by itself and fills again.
        assert_eq!(thruster.burn, Burn::Off);
        pushed(&mut thruster, 20.0, rules.refills_s, 0.0);
        assert!(thruster.can_light());
    }

    #[test]
    fn thrusters_wait_for_their_time_or_for_a_knock() {
        let rules = LifterRules::default();
        let mut later = full(3, Burn::Off);
        later.light(Fires::Later, &rules);
        assert_eq!(pushed(&mut later, 100.0, rules.waits_s - 0.2, 0.0), 0.0);
        assert!(pushed(&mut later, 100.0, 0.5, 0.0) > 1.0);
        let mut knocked = full(3, Burn::Off);
        knocked.light(Fires::Knocked, &rules);
        assert_eq!(pushed(&mut knocked, 100.0, 5.0, 0.2), 0.0);
        assert!(pushed(&mut knocked, 100.0, 0.5, rules.knock_m_s) > 1.0);
        let round = Fires::AtOnce.next().next().next();
        assert_eq!(round, Fires::AtOnce);
    }

    #[test]
    fn strength_goes_round_and_what_spins_is_not_spun_further() {
        assert_eq!(next_step(1), 2);
        assert_eq!(next_step(LIFTER_STEPS), 1);
        assert!(strength_of(1) > 0.0 && strength_of(LIFTER_STEPS) == 1.0);
        assert_eq!(turns_share(0.0), 1.0);
        assert_eq!(turns_share(-9.0), 0.0);
    }
}
