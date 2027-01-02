//! Fire: what burning does to a thing, and how it passes to the next.

use crate::condition::Condition;
use crate::material::Material;
use ow_rules::rule_struct;

/// The mass the rule's burning time is for, in kilograms.
const REFERENCE_MASS_KG: f64 = 1_000.0;
/// The least and most a thing's mass may stretch its burning time.
const MASS_STRETCH: (f64, f64) = (0.3, 6.0);
/// How much of its still-air reach a fire keeps straight into the wind.
const UPWIND_REACH: f64 = 0.5;
/// The relative humidity at and above which nothing catches, 0 to 1.
const TOO_DAMP: f64 = 0.95;
/// The least dryness counted, so a damp day slows fire without stopping it.
const LEAST_DRYNESS: f64 = 0.05;

rule_struct! {
    /// How fire burns and spreads.
    pub struct FireRules under "fire" {
        /// 1 lets things burn; 0 means nothing ever catches.
        enabled: 1.0,
        /// The chance of fire passing on is multiplied by this.
        spread_scale: 1.0,
        /// How long a tonne of the readiest fuel takes to burn out, in
        /// seconds.
        burn_seconds: 240.0,
        /// How far fire can pass in still air, in metres.
        reach_m: 12.0,
        /// How much further it passes downwind, in metres for each metre
        /// per second of wind.
        wind_reach_m_per_m_s: 1.5,
        /// The chance each second that the readiest fuel, bone dry and
        /// touching the fire, catches.
        catch_per_second: 0.05,
        /// Rain at and above this puts fires out, in millimetres an hour.
        rain_stops_mm_h: 2.0,
        /// How near a burning thing a person is hurt, in metres.
        harm_within_m: 4.0,
        /// The health a person that near loses each second.
        harm_per_second: 12.0,
    }
}

/// What one step of burning did to a thing.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct BurnStep {
    /// The share of the thing consumed in this step, 0 to 1.
    pub consumed: f64,
    /// True when the fire went out in this step, spent or rained out.
    pub went_out: bool,
    /// True when this step destroyed the thing.
    pub destroyed: bool,
}

/// Burns a thing of `material` and `mass_kg` for `dt` seconds under rain
/// of `rain_mm_h`. Does nothing to a thing that is not on fire.
pub fn burn(
    condition: &mut Condition,
    material: Material,
    mass_kg: f64,
    dt: f64,
    rain_mm_h: f64,
    rules: &FireRules,
) -> BurnStep {
    if !condition.burning {
        return BurnStep::default();
    }
    let dampened = 1.0 - rain_mm_h.max(0.0) / rules.rain_stops_mm_h.max(1e-6);
    if rules.enabled < 0.5 || !material.burns() || dampened <= 0.0 {
        condition.burning = false;
        return BurnStep {
            went_out: true,
            ..BurnStep::default()
        };
    }
    let stretch = (mass_kg.max(0.0) / REFERENCE_MASS_KG)
        .cbrt()
        .clamp(MASS_STRETCH.0, MASS_STRETCH.1);
    let whole_s = rules.burn_seconds.max(1e-3) * stretch / material.fuel();
    let left = 1.0 - f64::from(condition.burnt);
    let consumed = (dt.max(0.0) * dampened / whole_s).min(left);
    condition.burnt = (f64::from(condition.burnt) + consumed).clamp(0.0, 1.0) as f32;
    let destroyed = condition.hit(consumed * material.heat_weakens());
    let spent = condition.burnt >= 1.0;
    if spent {
        condition.burning = false;
    }
    BurnStep {
        consumed,
        went_out: spent,
        destroyed,
    }
}

/// The chance, 0 to 1, that fire passes in `dt` seconds to a thing of
/// `material` that is `distance_m` away.
///
/// `downwind` is the cosine of the angle between the way the wind blows
/// and the way from the fire to the thing: 1 straight downwind, -1
/// straight into the wind. `humidity` is relative, 0 to 1.
#[allow(clippy::too_many_arguments)]
pub fn catch_chance(
    distance_m: f64,
    downwind: f64,
    wind_m_s: f64,
    humidity: f64,
    rain_mm_h: f64,
    material: Material,
    dt: f64,
    rules: &FireRules,
) -> f64 {
    if rules.enabled < 0.5 || !material.burns() || humidity >= TOO_DAMP {
        return 0.0;
    }
    let dampened = 1.0 - rain_mm_h.max(0.0) / rules.rain_stops_mm_h.max(1e-6);
    if dampened <= 0.0 {
        return 0.0;
    }
    let downwind = if downwind.is_finite() {
        downwind.clamp(-1.0, 1.0)
    } else {
        0.0
    };
    let reach_m = if downwind >= 0.0 {
        rules.reach_m + rules.wind_reach_m_per_m_s * wind_m_s.max(0.0) * downwind
    } else {
        rules.reach_m * (1.0 + (1.0 - UPWIND_REACH) * downwind)
    };
    let distance_m = distance_m.max(0.0);
    if reach_m <= 0.0 || distance_m >= reach_m {
        return 0.0;
    }
    let closeness = 1.0 - distance_m / reach_m;
    let dryness = (1.0 - humidity.max(0.0)).max(LEAST_DRYNESS);
    let rate = rules.catch_per_second.max(0.0)
        * rules.spread_scale.max(0.0)
        * material.fuel()
        * closeness
        * closeness
        * dryness
        * dampened;
    1.0 - (-rate * dt.max(0.0)).exp()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn alight() -> Condition {
        Condition {
            burning: true,
            ..Condition::AS_BUILT
        }
    }

    #[test]
    fn a_wooden_thing_burns_out_and_is_destroyed_by_it() {
        let rules = FireRules::default();
        let mut state = alight();
        let (mut seconds, mut destroyed) = (0.0_f64, false);
        while state.burning && seconds < 10_000.0 {
            destroyed |= burn(&mut state, Material::Wood, 1_000.0, 1.0, 0.0, &rules).destroyed;
            seconds += 1.0;
        }
        assert!(!state.burning && state.burnt >= 1.0 && destroyed && state.is_destroyed());
        // 240 s for the readiest fuel; wood is 0.8 of that ready.
        assert!((seconds - 300.0).abs() <= 2.0, "{seconds}");
    }

    #[test]
    fn a_big_thing_burns_longer_than_a_small_one() {
        let rules = FireRules::default();
        let (mut small, mut big) = (alight(), alight());
        burn(&mut small, Material::Wood, 100.0, 30.0, 0.0, &rules);
        burn(&mut big, Material::Wood, 50_000.0, 30.0, 0.0, &rules);
        assert!(small.burnt > 2.0 * big.burnt && big.burnt > 0.0);
    }

    #[test]
    fn rain_slows_a_fire_and_heavy_rain_puts_it_out() {
        let rules = FireRules::default();
        let (mut dry, mut wet, mut soaked) = (alight(), alight(), alight());
        burn(&mut dry, Material::Plant, 500.0, 10.0, 0.0, &rules);
        burn(&mut wet, Material::Plant, 500.0, 10.0, 1.0, &rules);
        let step = burn(&mut soaked, Material::Plant, 500.0, 10.0, 3.0, &rules);
        assert!((dry.burnt - 2.0 * wet.burnt).abs() < 1e-6 && wet.burning);
        assert!(step.went_out && !soaked.burning && soaked.burnt == 0.0);
    }

    #[test]
    fn what_cannot_burn_does_not() {
        let rules = FireRules::default();
        let mut wall = alight();
        let step = burn(&mut wall, Material::Concrete, 9_000.0, 5.0, 0.0, &rules);
        assert!(step.went_out && !wall.burning && wall.integrity == 1.0);
        assert_eq!(
            catch_chance(1.0, 1.0, 5.0, 0.2, 0.0, Material::Steel, 60.0, &rules),
            0.0
        );
        let mut off = rules;
        off.enabled = 0.0;
        assert_eq!(
            catch_chance(1.0, 1.0, 5.0, 0.2, 0.0, Material::Wood, 60.0, &off),
            0.0
        );
    }

    #[test]
    fn fire_passes_further_downwind_and_more_readily_on_a_dry_day() {
        let rules = FireRules::default();
        let chance = |distance: f64, downwind: f64, wind: f64, humidity: f64| {
            catch_chance(
                distance,
                downwind,
                wind,
                humidity,
                0.0,
                Material::Plant,
                10.0,
                &rules,
            )
        };
        // Past its still-air reach only the wind carries it.
        assert_eq!(chance(20.0, 0.0, 15.0, 0.2), 0.0);
        assert!(chance(20.0, 1.0, 15.0, 0.2) > 0.0);
        assert_eq!(chance(20.0, -1.0, 15.0, 0.2), 0.0);
        // Into the wind it reaches half as far.
        assert!(chance(5.0, -1.0, 15.0, 0.2) > 0.0);
        assert_eq!(chance(7.0, -1.0, 15.0, 0.2), 0.0);
        // Nearer is likelier; dry is likelier than damp; fog stops it.
        assert!(chance(2.0, 0.0, 0.0, 0.2) > chance(8.0, 0.0, 0.0, 0.2));
        assert!(chance(2.0, 0.0, 0.0, 0.1) > 2.0 * chance(2.0, 0.0, 0.0, 0.7));
        assert_eq!(chance(2.0, 0.0, 0.0, 0.97), 0.0);
        // Rain as heavy as the rule stops it.
        assert_eq!(
            catch_chance(2.0, 0.0, 0.0, 0.5, 2.0, Material::Plant, 10.0, &rules),
            0.0
        );
    }

    #[test]
    fn the_chance_over_two_steps_is_the_chance_over_one_twice_as_long() {
        let rules = FireRules::default();
        let step = |dt: f64| catch_chance(3.0, 0.5, 6.0, 0.3, 0.5, Material::Wood, dt, &rules);
        let twice = 1.0 - (1.0 - step(1.0)) * (1.0 - step(1.0));
        assert!((twice - step(2.0)).abs() < 1e-12);
    }
}
