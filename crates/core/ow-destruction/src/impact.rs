//! Blows: how much of a thing's strength a hit takes.

use crate::material::Material;
use ow_rules::rule_struct;

rule_struct! {
    /// How things take damage and what becomes of the pieces.
    pub struct DestructionRules under "destruction" {
        /// 1 lets things be damaged; 0 makes everything unbreakable.
        enabled: 1.0,
        /// Every material's strength is multiplied by this.
        strength_scale: 1.0,
        /// The share of a blow's energy that goes into the thing struck,
        /// 0 to 1; the rest goes into what struck it.
        energy_share: 0.5,
        /// A blow slower than this does no damage, in metres per second.
        least_speed_m_s: 3.0,
        /// How long a piece lies where it settled before it is cleared
        /// away, in seconds; negative leaves debris for ever.
        debris_seconds: 180.0,
        /// The most loose pieces there may be at once; the oldest are
        /// cleared to make room.
        most_pieces: 96.0,
        /// How long it takes to mend a thing that is wholly broken, in
        /// seconds of work.
        repair_seconds: 20.0,
        /// What mending a wholly broken thing costs, in dollars for each
        /// tonne of it.
        repair_dollars_per_tonne: 40.0,
        /// A vehicle slowed or turned harder than this is in a crash, in
        /// multiples of the pull of gravity.
        crash_g: 6.0,
        /// How long nobody must have been near a broken landmark for it to be
        /// mended, in seconds; negative leaves it broken for ever.
        landmark_mends_s: 600.0,
        /// The energy of a crash that wrecks a vehicle outright, in
        /// joules for each kilogram of it.
        vehicle_strength_j_kg: 90.0,
        /// The speed a crash may take off a vehicle without hurting
        /// anyone in it, in metres per second.
        crash_safe_m_s: 3.0,
        /// The health everyone in a vehicle loses for each metre per
        /// second a crash takes off it beyond that.
        crash_harm_per_m_s: 4.0,
        /// A vehicle with less of its strength left than this loses
        /// power, 0 to 1; with none left its engine is dead.
        limp_below: 0.5,
    }
}

/// The energy of a mass moving at a speed, in joules.
pub fn impact_energy_j(mass_kg: f64, speed_m_s: f64) -> f64 {
    0.5 * mass_kg.max(0.0) * speed_m_s * speed_m_s
}

/// The share of its strength, 0 to 1, that a vehicle loses to a crash
/// that changes its speed by `lost_m_s` metres per second within
/// `dt` seconds, and the health each person in it loses. Nothing is lost
/// to a change gentler than the rules' `crash_g`.
pub fn crash(lost_m_s: f64, dt: f64, rules: &DestructionRules) -> (f64, f64) {
    /// The pull of gravity, in metres per second squared.
    const G_M_S2: f64 = 9.806_65;
    let lost_m_s = lost_m_s.abs();
    if rules.enabled < 0.5 || dt <= 0.0 || lost_m_s / dt < rules.crash_g * G_M_S2 {
        return (0.0, 0.0);
    }
    let per_kg = 0.5 * lost_m_s * lost_m_s * rules.energy_share.clamp(0.0, 1.0);
    let share = per_kg / (rules.vehicle_strength_j_kg * rules.strength_scale).max(1e-6);
    let harm = (lost_m_s - rules.crash_safe_m_s).max(0.0) * rules.crash_harm_per_m_s.max(0.0);
    (share.clamp(0.0, 1.0), harm)
}

/// How much of its power a vehicle with `health` of its strength left
/// still has, 0 to 1.
pub fn power_left(health: f64, rules: &DestructionRules) -> f64 {
    if rules.limp_below <= 0.0 {
        return if health > 0.0 { 1.0 } else { 0.0 };
    }
    (health / rules.limp_below).clamp(0.0, 1.0)
}

/// The share of its strength, 0 to 1, that a thing of `material` and
/// `mass_kg` loses to a blow of `energy_j` struck at `speed_m_s`.
pub fn damage_from(
    energy_j: f64,
    speed_m_s: f64,
    material: Material,
    mass_kg: f64,
    rules: &DestructionRules,
) -> f64 {
    if rules.enabled < 0.5 || speed_m_s.abs() < rules.least_speed_m_s || mass_kg <= 0.0 {
        return 0.0;
    }
    let to_break = material.break_energy_j_kg() * mass_kg * rules.strength_scale.max(1e-6);
    (energy_j.max(0.0) * rules.energy_share.clamp(0.0, 1.0) / to_break).clamp(0.0, 1.0)
}

/// The energy a blow must have to break a whole thing of `material` and
/// `mass_kg`, in joules, with the share that goes into what struck it.
pub fn energy_to_break_j(material: Material, mass_kg: f64, rules: &DestructionRules) -> f64 {
    let to_break = material.break_energy_j_kg() * mass_kg.max(0.0);
    to_break * rules.strength_scale.max(1e-6) / rules.energy_share.clamp(1e-6, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The mass of a trunk `height_m` tall and `across_m` thick.
    fn trunk_kg(height_m: f64, across_m: f64) -> f64 {
        std::f64::consts::PI * (across_m / 2.0).powi(2) * height_m * Material::Plant.density_kg_m3()
    }

    #[test]
    fn a_car_at_town_speed_fells_a_young_tree_but_not_an_old_one() {
        let rules = DestructionRules::default();
        let car = |speed: f64| impact_energy_j(1_400.0, speed);
        let young = trunk_kg(6.0, 0.2);
        let old = trunk_kg(14.0, 0.6);
        assert!(damage_from(car(12.0), 12.0, Material::Plant, young, &rules) >= 1.0);
        assert!(damage_from(car(12.0), 12.0, Material::Plant, old, &rules) < 0.2);
        // And a motorway crash brings even that down in a few blows.
        assert!(damage_from(car(30.0), 30.0, Material::Plant, old, &rules) > 0.4);
    }

    #[test]
    fn a_slow_nudge_and_a_switched_off_rule_do_nothing() {
        let mut rules = DestructionRules::default();
        assert_eq!(
            damage_from(
                impact_energy_j(1_400.0, 2.0),
                2.0,
                Material::Glass,
                10.0,
                &rules
            ),
            0.0
        );
        rules.enabled = 0.0;
        assert_eq!(
            damage_from(
                impact_energy_j(1_400.0, 30.0),
                30.0,
                Material::Glass,
                10.0,
                &rules
            ),
            0.0
        );
    }

    #[test]
    fn a_crash_at_town_speed_cripples_a_car_and_braking_does_nothing() {
        let rules = DestructionRules::default();
        let tick = 1.0 / 60.0;
        // Braking as hard as tyres allow: one g.
        assert_eq!(crash(9.8 * tick, tick, &rules), (0.0, 0.0));
        // A parking bump.
        let (share, harm) = crash(2.0, tick, &rules);
        assert!(share > 0.0 && share < 0.03 && harm == 0.0, "{share} {harm}");
        // Into a wall at 54 km/h.
        let (share, harm) = crash(15.0, tick, &rules);
        assert!(share > 0.5 && share < 0.8, "{share}");
        assert!(harm > 30.0 && harm < 60.0, "{harm}");
        // And at motorway speed the car is wrecked.
        assert_eq!(crash(30.0, tick, &rules).0, 1.0);
        // The same loss of speed spread over a second is a hard stop, not a crash.
        assert_eq!(crash(15.0, 1.0, &rules), (0.0, 0.0));
    }

    #[test]
    fn a_damaged_car_limps_and_a_wrecked_one_does_not_go() {
        let rules = DestructionRules::default();
        assert_eq!(power_left(1.0, &rules), 1.0);
        assert_eq!(power_left(0.5, &rules), 1.0);
        assert!((power_left(0.25, &rules) - 0.5).abs() < 1e-12);
        assert_eq!(power_left(0.0, &rules), 0.0);
    }

    #[test]
    fn strength_scales_with_the_rule() {
        let mut rules = DestructionRules::default();
        let blow = impact_energy_j(1_400.0, 10.0);
        let usual = damage_from(blow, 10.0, Material::Masonry, 5_000.0, &rules);
        rules.strength_scale = 2.0;
        let strong = damage_from(blow, 10.0, Material::Masonry, 5_000.0, &rules);
        assert!((usual - 2.0 * strong).abs() < 1e-12 && usual > 0.0);
    }
}
