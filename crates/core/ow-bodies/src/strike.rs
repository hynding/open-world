//! Striking and blocking by hand.

use crate::Region;
use ow_rules::rule_struct;

rule_struct! {
    /// How people strike, block, are hurt and mend.
    pub struct StrikeRules under "strike" {
        /// 1 lets people strike each other; 0 has nobody strike.
        enabled: 1.0,
        /// 1 lets players hurt other players; 0 has their blows pass.
        players: 0.0,
        /// How far from their middle someone's blow reaches, in metres.
        reach_m: 1.4,
        /// How far to the side of where they face it reaches, in radians.
        arc_rad: 0.9,
        /// How long after it is begun a blow lands, in seconds.
        lands_after_s: 0.18,
        /// The least time from one blow to the next, in seconds.
        every_s: 0.55,
        /// How much of a region a blow hurts, 0 to 1.
        harm: 0.2,
        /// The health a blow costs a player, as a share of all of it.
        health_cost: 0.06,
        /// Blows never take a player's health below this share.
        health_least: 0.1,
        /// The share of a blow that a raised guard lets through, 0 to 1.
        guard_lets_through: 0.2,
        /// The share of their usual speed someone moves at behind a
        /// raised guard, 0 to 1.
        guard_pace: 0.45,
        /// A head or a chest hurt this much puts someone down, 0 to 1.
        floors_at: 0.6,
        /// How long someone put down by blows lies, in seconds.
        out_seconds: 9.0,
        /// The speed the last blow sends them back at, in metres per second.
        sends_m_s: 2.4,
        /// How long after the last harm mending begins, in seconds.
        mends_after_s: 12.0,
        /// How long the worst injury then takes to mend, in seconds.
        mends_in_s: 120.0,
        /// How much of their speed someone with the sorest legs loses, 0 to 1.
        limp: 0.5,
        /// How much of their strength someone with the sorest arms loses,
        /// 0 to 1.
        weaken: 0.6,
        /// People bolder than this strike back; the rest run. 0 to 1.
        stands_ground_above: 0.7,
        /// How long someone who strikes back keeps at it with nobody
        /// striking them, in seconds.
        cools_after_s: 6.0,
        /// The least time between the blows of someone who is not a
        /// player, in seconds.
        others_every_s: 1.3,
        /// How fast someone comes after whoever struck them, in metres per
        /// second.
        comes_at_m_s: 2.6,
    }
}

/// The timing of one person's blows and their guard.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Bout {
    /// Seconds since the blow in progress, or the last one, was begun.
    since_s: f64,
    /// Whether a blow is on its way and has yet to land.
    coming: bool,
    /// Whether any blow has been begun.
    begun: bool,
    /// Whether their guard is up.
    guard: bool,
}

impl Bout {
    /// Begins a blow, if the last was long enough ago. A blow opens the
    /// guard. Returns true when it was begun.
    pub fn begin(&mut self, every_s: f64, rules: &StrikeRules) -> bool {
        if rules.enabled < 0.5 || (self.begun && self.since_s < every_s) {
            return false;
        }
        *self = Self {
            since_s: 0.0,
            coming: true,
            begun: true,
            guard: false,
        };
        true
    }

    /// Raises or lowers the guard. It stays down while a blow is coming.
    pub fn set_guard(&mut self, up: bool, rules: &StrikeRules) {
        self.guard = up && !self.coming && rules.enabled >= 0.5;
    }

    /// Whether the guard is up.
    pub fn is_guarding(&self) -> bool {
        self.guard
    }

    /// Whether an arm is out: from the start of a blow until a moment
    /// after it lands.
    pub fn is_striking(&self, rules: &StrikeRules) -> bool {
        self.begun && self.since_s < rules.lands_after_s * 2.0
    }

    /// How much of a wait of `every_s` seconds since the last blow is over,
    /// 0 to 1; all of it before the first.
    pub fn waited(&self, every_s: f64) -> f64 {
        if self.begun {
            (self.since_s / every_s.max(1e-6)).clamp(0.0, 1.0)
        } else {
            1.0
        }
    }

    /// Calls off a blow that is on its way.
    pub fn call_off(&mut self) {
        self.coming = false;
        self.guard = false;
    }

    /// Lets `dt` seconds pass. Returns true at the moment a blow lands.
    pub fn pass(&mut self, dt: f64, rules: &StrikeRules) -> bool {
        self.since_s += dt.max(0.0);
        let lands = self.coming && self.since_s >= rules.lands_after_s;
        if lands {
            self.coming = false;
        }
        lands
    }
}

/// Where a blow lands and how much it hurts.
///
/// `roll` is a number from 0 to 1 drawn for the blow, `low` a blow aimed at
/// the legs, `strength` the striker's share of their usual strength, and
/// `guarded` whether the one struck faces it with their guard up. A guard
/// takes a blow on the arms.
pub fn landed(
    roll: f64,
    low: bool,
    strength: f64,
    guarded: bool,
    rules: &StrikeRules,
) -> (Region, f64) {
    let share = rules.harm.clamp(0.0, 1.0) * strength.clamp(0.0, 1.0);
    if guarded {
        return (
            Region::Arms,
            share * rules.guard_lets_through.clamp(0.0, 1.0),
        );
    }
    let region = if low {
        Region::Legs
    } else if roll < 0.35 {
        Region::Head
    } else if roll < 0.85 {
        Region::Torso
    } else {
        Region::Arms
    };
    (region, share)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_blow_takes_a_moment_to_land_and_another_must_wait() {
        let rules = StrikeRules::default();
        let mut bout = Bout::default();
        assert!(!bout.is_striking(&rules));
        assert!(bout.begin(rules.every_s, &rules));
        assert!(!bout.begin(rules.every_s, &rules), "one at a time");
        let (mut landed, mut seconds) = (0, 0.0);
        while !bout.begin(rules.every_s, &rules) {
            landed += u32::from(bout.pass(0.01, &rules));
            seconds += 0.01;
            assert!(seconds < 5.0);
        }
        assert_eq!(landed, 1);
        assert!((seconds - rules.every_s).abs() < 0.03, "{seconds}");
        bout.call_off();
        assert!(!bout.pass(1.0, &rules), "a blow called off never lands");
    }

    #[test]
    fn a_guard_is_down_while_striking_and_takes_most_of_a_blow() {
        let rules = StrikeRules::default();
        let mut bout = Bout::default();
        bout.set_guard(true, &rules);
        assert!(bout.is_guarding());
        bout.begin(rules.every_s, &rules);
        bout.set_guard(true, &rules);
        assert!(!bout.is_guarding());
        let (_, open) = landed(0.5, false, 1.0, false, &rules);
        let (region, held) = landed(0.5, false, 1.0, true, &rules);
        assert_eq!(region, Region::Arms);
        assert!(held < open * 0.5);
        assert_eq!(landed(0.1, true, 1.0, false, &rules).0, Region::Legs);
        assert_eq!(landed(0.1, false, 0.0, false, &rules).1, 0.0);
    }

    #[test]
    fn with_striking_off_nobody_strikes_or_guards() {
        let rules = StrikeRules {
            enabled: 0.0,
            ..StrikeRules::default()
        };
        let mut bout = Bout::default();
        assert!(!bout.begin(0.0, &rules));
        bout.set_guard(true, &rules);
        assert!(!bout.is_guarding());
    }
}
