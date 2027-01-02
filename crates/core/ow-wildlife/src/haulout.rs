//! Sea lions and harbour seals that come out of the water to sleep on the sand.

use crate::Species;
use ow_math::wrap_angle;
use ow_rules::rule_struct;

rule_struct! {
    /// When and where sea lions lie on a beach.
    pub struct HauloutRules under "haulout" {
        /// 1 lets sea lions come ashore; 0 keeps them in the water.
        enabled: 1.0,
        /// The share of the stretches of beach, each about 280 metres long, that
        /// have some on them at the quietest hour.
        beach_share: 0.12,
        /// The most that lie together.
        most_together: 5.0,
        /// How near someone comes before they raise themselves and make for the
        /// water, in metres.
        shy_m: 14.0,
        /// How fast they go over the sand, in metres per second.
        shuffles_m_s: 2.2,
        /// How fast they swim off, in metres per second.
        swims_m_s: 4.0,
        /// The share of the groups that are harbour seals, not sea lions.
        seal_share: 0.4,
        /// How near someone comes before harbour seals make for the water, in metres.
        seal_shy_m: 24.0,
        /// How fast harbour seals hump along over the sand, in metres per second.
        seal_shuffles_m_s: 1.1,
    }
}

/// The hours between which the beach is theirs, and the share of them that stay
/// through the day among people.
const QUIET_FROM_H: f64 = 20.0;
const QUIET_UNTIL_H: f64 = 9.0;
const BY_DAY: f64 = 0.35;
/// How many heaves of the body they go forward with in a second, how steeply each
/// lifts the chest, in radians, and how quickly they turn, in radians per second.
const HEAVES_PER_S: f64 = 1.7;
const HEAVE_RAD: f64 = 0.16;
const TURNS_RAD_S: f64 = 1.8;

impl HauloutRules {
    /// Whether the beach whose lot, from 0 to 1, is `lot` has sea lions on it at an
    /// hour of the day.
    pub fn is_out(&self, lot: f64, hour: f64) -> bool {
        let hour = hour.rem_euclid(24.0);
        let quiet = if (QUIET_UNTIL_H..QUIET_FROM_H).contains(&hour) {
            BY_DAY
        } else {
            1.0
        };
        self.enabled >= 0.5 && lot < self.beach_share * quiet
    }

    /// Which animals a group is made of, from a lot between 0 and 1.
    pub fn species(&self, lot: f64) -> Species {
        if lot < self.seal_share {
            Species::HarbourSeal
        } else {
            Species::SeaLion
        }
    }

    /// How near someone comes before a group of a species makes for the water, in
    /// metres, and how fast it goes over the sand, in metres per second.
    pub fn manners(&self, species: Species) -> (f64, f64) {
        if species == Species::HarbourSeal {
            (self.seal_shy_m, self.seal_shuffles_m_s)
        } else {
            (self.shy_m, self.shuffles_m_s)
        }
    }

    /// How many lie together, from a lot between 0 and 1.
    pub fn how_many(&self, lot: f64) -> u32 {
        let most = self.most_together.clamp(1.0, 12.0);
        1 + (lot.clamp(0.0, 1.0) * (most - 1.0)).round() as u32
    }
}

/// How steeply the chest of one that goes over the sand is up, in radians, after
/// `going_s` seconds of it.
pub fn heave_rad(going_s: f64) -> f64 {
    (going_s * HEAVES_PER_S * std::f64::consts::PI).sin().abs() * HEAVE_RAD
}

/// The compass direction it faces after `dt` seconds of turning from `from_rad`
/// toward `to_rad`, in radians.
pub fn turned_rad(from_rad: f64, to_rad: f64, dt: f64) -> f64 {
    let most = TURNS_RAD_S * dt.max(0.0);
    from_rad + wrap_angle(to_rad - from_rad).clamp(-most, most)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn some_groups_are_harbour_seals_that_go_sooner_and_more_slowly() {
        let rules = HauloutRules::default();
        assert_eq!(rules.species(0.1), Species::HarbourSeal);
        assert_eq!(rules.species(0.9), Species::SeaLion);
        let (seals, lions) = (
            rules.manners(Species::HarbourSeal),
            rules.manners(Species::SeaLion),
        );
        assert!(seals.0 > lions.0 && seals.1 < lions.1);
    }

    #[test]
    fn more_beaches_have_sea_lions_at_night_than_by_day() {
        let rules = HauloutRules::default();
        let beaches = |hour: f64| {
            (0..1_000)
                .filter(|lot| rules.is_out(f64::from(*lot) / 1_000.0, hour))
                .count()
        };
        assert_eq!(beaches(2.0), 120);
        assert_eq!(beaches(26.0), 120);
        assert_eq!(beaches(13.0), 42);
        let off = HauloutRules {
            enabled: 0.0,
            ..rules
        };
        assert!(!off.is_out(0.0, 2.0));
    }

    #[test]
    fn they_lie_in_groups_of_one_to_the_most() {
        let rules = HauloutRules::default();
        assert_eq!((rules.how_many(0.0), rules.how_many(1.0)), (1, 5));
    }

    #[test]
    fn they_turn_the_short_way_and_heave_as_they_go() {
        assert!((turned_rad(0.1, -0.1, 10.0) + 0.1).abs() < 1e-9);
        assert!((turned_rad(0.0, 3.0, 0.5) - 0.9).abs() < 1e-9);
        assert_eq!(heave_rad(0.0), 0.0);
        assert!((0..100).all(|step| (0.0..=HEAVE_RAD).contains(&heave_rad(f64::from(step) * 0.1))));
    }
}
