//! People stuck on cliffs or carried out to sea, where no ambulance can drive, and the
//! helicopters, boats and lifeguards who fetch them.

use ow_rules::rule_struct;

rule_struct! {
    /// Who needs to be fetched from a cliff or from far out, and how crews go about it.
    pub struct FarRescueRules under "far_rescue" {
        /// 1 has crews come for whoever no road leads to; 0 has none come and nobody
        /// get stuck.
        enabled: 1.0,
        /// How often somebody near a player who is by a cliff gets stuck on it, in times
        /// an hour.
        cliff_calls_an_hour: 1.5,
        /// How often somebody near a player who is by the sea is carried out, in times an
        /// hour.
        adrift_calls_an_hour: 1.0,
        /// How often somebody near a player who is in town is shut out on a roof, in times an
        /// hour.
        roof_calls_an_hour: 0.9,
        /// How often somebody there cannot get out of a room high up, in times an hour.
        window_calls_an_hour: 0.7,
        /// How far from a player either of them is at most, in metres.
        high_within_m: 150.0,
        /// How far from the fire engine its ladder goes, in metres.
        ladder_m: 32.0,
        /// How long it takes to raise it, in seconds.
        ladder_raised_s: 14.0,
        /// How fast somebody climbs it up and down, in metres per second.
        climbs_ladder_m_s: 1.2,
        /// How far from a player somebody on a cliff or at sea is at most, in metres.
        within_m: 260.0,
        /// How far from dry sand somebody who is carried out is at least, in metres.
        out_from_m: 110.0,
        /// How long after that a crew sets out, in seconds, so that a player who is near
        /// can be there first.
        sets_out_after_s: 45.0,
        /// The same for a player who called for help or is badly hurt, in seconds.
        player_sets_out_after_s: 4.0,
        /// How steep ground is that somebody is stuck on, in radians.
        steep_rad: 0.6,
        /// How far from dry sand a lifeguard swims out for a player by day, in metres.
        /// Beyond that a boat comes.
        guard_swims_m: 110.0,
        /// How far off a helicopter comes into view, in metres.
        flies_from_m: 800.0,
        /// How fast it flies, in metres per second.
        flies_m_s: 38.0,
        /// How high over somebody it stands in the air, in metres.
        hovers_m: 17.0,
        /// How fast its winch lets a line out and takes it in, in metres per second.
        winch_m_s: 2.4,
        /// How often somebody on a cliff is fetched by a crew with ropes from its top, where
        /// one can stand there, and not by a helicopter, as a share.
        ropes_share: 0.5,
        /// How fast one of them climbs down and up on the rope, in metres per second.
        climbs_m_s: 1.1,
        /// How far off a rescue boat comes into view, in metres.
        boat_from_m: 450.0,
        /// How fast it goes, in metres per second.
        boat_m_s: 12.0,
        /// How near a player on foot or in the water takes hold of somebody who is stuck,
        /// in metres.
        reach_m: 2.6,
        /// How near a player at the controls of a boat or a helicopter does, over the
        /// ground, in metres.
        craft_reach_m: 9.0,
        /// How long somebody holds out whom nobody comes for before they get away by
        /// themselves, in seconds.
        holds_out_s: 420.0,
    }
}

impl FarRescueRules {
    /// The chance that something that happens `an_hour` times an hour does in `dt` seconds.
    pub fn chance(&self, an_hour: f64, dt: f64) -> f64 {
        if self.enabled < 0.5 || !dt.is_finite() {
            return 0.0;
        }
        (an_hour.max(0.0) * dt.max(0.0) / 3_600.0).min(1.0)
    }

    /// How fast to go with `left_m` metres to go so as to stop there, in metres per second:
    /// `most_m_s` at most, and slowing down by `slows_m_s2` metres per second squared.
    pub fn eases_to(left_m: f64, most_m_s: f64, slows_m_s2: f64) -> f64 {
        (2.0 * slows_m_s2.max(0.0) * left_m.max(0.0))
            .sqrt()
            .min(most_m_s.max(0.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn people_get_stuck_as_often_as_the_rules_say_and_not_at_all_when_off() {
        let rules = FarRescueRules::default();
        assert!((rules.chance(6.0, 60.0) - 0.1).abs() < 1e-12);
        assert_eq!(rules.chance(6.0, f64::NAN), 0.0);
        let off = FarRescueRules {
            enabled: 0.0,
            ..rules
        };
        assert_eq!(off.chance(6.0, 60.0), 0.0);
    }

    #[test]
    fn a_crew_slows_down_before_it_is_there() {
        assert_eq!(FarRescueRules::eases_to(1_000.0, 38.0, 3.0), 38.0);
        let near_m_s = FarRescueRules::eases_to(6.0, 38.0, 3.0);
        assert!((near_m_s - 6.0).abs() < 1e-9);
        assert_eq!(FarRescueRules::eases_to(-1.0, 38.0, 3.0), 0.0);
    }
}
