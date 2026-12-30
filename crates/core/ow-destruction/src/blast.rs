//! Blasts: how hard the air is pushed about them, and what that does.

use ow_rules::rule_struct;

/// The energy of a kilogram of TNT, in joules, which blasts are measured against.
const TNT_J_KG: f64 = 4.184e6;
/// The pressure of a blast on the ground falls with the distance, scaled by the cube
/// root of the kilograms of TNT, as three terms of kilopascals: its first, second and
/// third power (M. A. Sadovsky, 1952).
const FALLS_KPA: [f64; 3] = [85.0, 300.0, 800.0];
/// Nearer than this it is no blast in the air any more, in metres for the cube root of
/// a kilogram of TNT. The formula holds from here on.
const NEAREST_SCALED_M: f64 = 1.0;
/// The pressure what is thrown is measured against, in kilopascals.
const THROWN_AT_KPA: f64 = 100.0;
/// The share of a full blast that gas makes as soon as there is enough of it.
const LEAST_SHARE: f64 = 0.35;

rule_struct! {
    /// What comes of gas that has gathered and is lit.
    pub struct BlastRules under "blast" {
        /// 1 has gathered gas go off when it is lit; 0 has it only burn.
        enabled: 1.0,
        /// How long gas has to leak before enough has gathered to go off, in seconds.
        gathers_after_s: 45.0,
        /// How long it has to leak for the largest blast, in seconds.
        full_after_s: 240.0,
        /// The energy of the largest blast, in joules: about 3 kg of TNT.
        full_j: 1.2e7,
        /// The pressure that breaks the windows of shops, in kilopascals.
        windows_kpa: 3.5,
        /// The pressure that knocks people off their feet, in kilopascals.
        knocks_kpa: 12.0,
        /// The share of the pressure that is left behind a wall, 0 to 1.
        behind_share: 0.3,
        /// The pressure that brings down lamp posts, fences and trees that stand in
        /// it, in kilopascals.
        fells_kpa: 40.0,
        /// How fast people are thrown where the pressure is 100 kilopascals, in metres
        /// per second.
        throws_m_s: 12.0,
        /// How fast a car is pushed there, in metres per second.
        pushes_m_s: 5.0,
        /// The share of its strength a car loses there.
        dents_share: 0.5,
        /// How far across the crater of the largest blast is, in metres.
        crater_m: 3.4,
        /// How long a crater stays once nobody is near it, in seconds.
        crater_lasts_s: 1200.0,
        /// How far off people run from the noise, in metres.
        frightens_m: 90.0,
        /// How fast the ground shakes 10 metres from the largest blast, in metres per
        /// second.
        shakes_m_s: 0.35,
    }
}

impl BlastRules {
    /// The energy in joules of gas that is lit after it has leaked for so many seconds,
    /// or `None` when it only burns.
    pub fn energy_j(&self, leaked_s: f64) -> Option<f64> {
        if self.enabled < 0.5 || leaked_s < self.gathers_after_s || self.full_j <= 0.0 {
            return None;
        }
        let whole_s = (self.full_after_s - self.gathers_after_s).max(1e-6);
        let gone = ((leaked_s - self.gathers_after_s) / whole_s).clamp(0.0, 1.0);
        Some(self.full_j * (LEAST_SHARE + (1.0 - LEAST_SHARE) * gone))
    }

    /// How fast the pressure throws somebody who stands in it, in metres per second;
    /// `kpa` in kilopascals.
    pub fn throws_at_m_s(&self, kpa: f64) -> f64 {
        // It is over the sooner the nearer it is, so it is not twice the push.
        self.throws_m_s.max(0.0) * (kpa.max(0.0) / THROWN_AT_KPA).sqrt().min(1.0)
    }

    /// How fast the pressure pushes a car, in metres per second, and the share of its
    /// strength that it loses; `kpa` in kilopascals.
    pub fn car_at(&self, kpa: f64) -> (f64, f64) {
        let share = (kpa.max(0.0) / THROWN_AT_KPA).min(1.0);
        (
            self.pushes_m_s.max(0.0) * share,
            (self.dents_share.max(0.0) * share).min(1.0),
        )
    }

    /// How far across the crater is that so many joules leave, in metres.
    pub fn crater_across_m(&self, energy_j: f64) -> f64 {
        self.crater_m.max(0.0) * self.size(energy_j)
    }

    /// How fast the ground shakes so many metres from a blast, in metres per second, a
    /// moment after it.
    pub fn shaking_m_s(&self, energy_j: f64, away_m: f64) -> f64 {
        self.shakes_m_s.max(0.0) * self.size(energy_j) * 10.0 / away_m.max(10.0)
    }

    /// How large a blast is against the largest, in length.
    fn size(&self, energy_j: f64) -> f64 {
        (energy_j.max(0.0) / self.full_j.max(1.0)).cbrt()
    }
}

/// The pressure over that of the air so many metres from a blast on the ground, in
/// kilopascals.
pub fn blast_kpa(energy_j: f64, away_m: f64) -> f64 {
    let scale = (energy_j.max(0.0) / TNT_J_KG).cbrt();
    if scale <= 0.0 {
        return 0.0;
    }
    let scaled = (away_m / scale).max(NEAREST_SCALED_M);
    let [first, second, third] = FALLS_KPA;
    (first + (second + third / scaled) / scaled) / scaled
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kilogram_of_tnt_pushes_as_hard_as_the_tables_say() {
        // Two, five and ten metres off: about 215, 36 and 12 kilopascals.
        for (away_m, kpa) in [(2.0, 217.5), (5.0, 35.4), (10.0, 12.3)] {
            assert!((blast_kpa(TNT_J_KG, away_m) - kpa).abs() < 0.5);
        }
        // Eight times the energy reaches twice as far.
        let eight = blast_kpa(8.0 * TNT_J_KG, 20.0);
        assert!((eight - blast_kpa(TNT_J_KG, 10.0)).abs() < 1e-9);
        assert_eq!(blast_kpa(0.0, 1.0), 0.0);
        assert!(blast_kpa(TNT_J_KG, 0.0).is_finite());
    }

    #[test]
    fn gas_has_to_gather_before_it_goes_off() {
        let rules = BlastRules::default();
        assert_eq!(rules.energy_j(10.0), None);
        let (early, late) = (rules.energy_j(60.0).unwrap(), rules.energy_j(1e4).unwrap());
        assert!(early < late && late == rules.full_j);
        let off = BlastRules {
            enabled: 0.0,
            ..rules
        };
        assert_eq!(off.energy_j(1e4), None);
        assert!((rules.crater_across_m(late) - rules.crater_m).abs() < 1e-9);
        assert!(rules.crater_across_m(early) > rules.crater_m * 0.6);
    }

    #[test]
    fn windows_break_farther_off_than_people_fall_and_posts_stand() {
        let rules = BlastRules::default();
        let at = |away_m| blast_kpa(rules.full_j, away_m);
        assert!(at(35.0) > rules.windows_kpa && at(60.0) < rules.windows_kpa);
        assert!(at(13.0) > rules.knocks_kpa && at(18.0) < rules.knocks_kpa);
        assert!(at(5.0) > rules.fells_kpa && at(9.0) < rules.fells_kpa);
        // Whoever falls is thrown a little, and nobody faster than a car would.
        let slow = rules.throws_at_m_s(rules.knocks_kpa);
        assert!((3.0..6.0).contains(&slow), "{slow} m/s");
        assert_eq!(rules.throws_at_m_s(1e6), rules.throws_m_s);
        assert_eq!(rules.car_at(1e6), (rules.pushes_m_s, rules.dents_share));
        assert!(rules.shaking_m_s(rules.full_j, 100.0) < rules.shakes_m_s * 0.2);
    }
}
