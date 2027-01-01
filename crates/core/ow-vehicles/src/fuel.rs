//! What an engine burns, and what it costs to fill a car up.

use ow_rules::rule_struct;

/// The energy in a litre of petrol, in joules.
const PETROL_J_PER_L: f64 = 34.2e6;

rule_struct! {
    /// How cars, motorcycles, boats and aircraft use fuel.
    pub struct FuelRules under "fuel" {
        /// How many times faster than in life an engine burns fuel: 1 is as
        /// in life, 0 never burns any and nothing needs filling up.
        burns: 8.0,
        /// How much a car's tank holds, in litres.
        tank_l: 50.0,
        /// How much a motorcycle's tank holds, in litres.
        bike_tank_l: 16.0,
        /// How much a boat's tank holds, in litres.
        boat_tank_l: 90.0,
        /// How much an aeroplane's tanks hold, in litres.
        plane_tank_l: 100.0,
        /// How much a helicopter's tanks hold, in litres.
        helicopter_tank_l: 180.0,
        /// How much a jet's tanks hold, in litres.
        jet_tank_l: 2_000.0,
        /// How much a heavy helicopter's tanks hold, in litres.
        heavy_helicopter_tank_l: 1_500.0,
        /// How much a jet ski's tank holds, in litres.
        jet_ski_tank_l: 60.0,
        /// The share of the energy in petrol an engine turns into work, 0 to 1.
        engine_share: 0.25,
        /// What an engine burns standing still, in litres per hour.
        idle_l_per_hour: 0.9,
        /// What a litre costs at a filling station, in dollars.
        dollars_per_litre: 1.3,
        /// The least a car found at the kerb has in its tank, as a share of
        /// a full one.
        found_least: 0.25,
        /// How near a filling station's door a car must stand to be filled
        /// up, in metres.
        pump_reach_m: 30.0,
        /// How near the middle of a helipad an aircraft must stand to be
        /// filled up there, in metres.
        pad_reach_m: 10.0,
        /// How near the edge of a pier a boat must lie to be filled up there,
        /// in metres.
        pier_reach_m: 12.0,
    }
}

impl FuelRules {
    /// Whether anything burns fuel at all.
    pub fn is_burnt(&self) -> bool {
        self.burns > 0.0
    }

    /// How much a tank holds, in litres: never nothing.
    pub fn tank(&self) -> f64 {
        self.tank_l.max(1.0)
    }

    /// What an engine that gives `power_w` watts burns in `dt` seconds, in
    /// litres.
    pub fn burnt_l(&self, power_w: f64, dt: f64) -> f64 {
        let working = power_w.max(0.0) / (self.engine_share.clamp(0.01, 1.0) * PETROL_J_PER_L);
        let idling = self.idle_l_per_hour.max(0.0) / 3_600.0;
        self.burns.max(0.0) * (working + idling) * dt.max(0.0)
    }

    /// What `litres` cost at a filling station, in cents.
    pub fn price_cents(&self, litres: f64) -> i64 {
        (litres.max(0.0) * self.dollars_per_litre.max(0.0) * 100.0).round() as i64
    }

    /// What filling up a car's tank with `has_l` litres in it costs, in
    /// cents.
    pub fn filling_cents(&self, has_l: f64) -> i64 {
        self.price_cents(self.tank() - has_l)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_engine_burns_about_what_a_real_one_does() {
        let rules = FuelRules {
            burns: 1.0,
            ..FuelRules::default()
        };
        // About what a small car needs to go 100 km/h, for an hour.
        let litres = rules.burnt_l(16_000.0, 3_600.0);
        assert!((5.0..11.0).contains(&litres), "{litres}");
        assert!(rules.burnt_l(0.0, 60.0) > 0.0);
        let never = FuelRules {
            burns: 0.0,
            ..FuelRules::default()
        };
        assert!(never.burnt_l(80_000.0, 60.0) == 0.0 && !never.is_burnt());
    }

    #[test]
    fn filling_up_costs_what_is_missing() {
        let rules = FuelRules::default();
        assert_eq!(rules.filling_cents(50.0), 0);
        assert_eq!(rules.filling_cents(40.0), 1_300);
        assert_eq!(rules.filling_cents(90.0), 0);
    }
}
