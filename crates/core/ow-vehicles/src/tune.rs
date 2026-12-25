//! Better parts for a car, and what they change.

use crate::CarRules;
use ow_rules::rule_struct;

/// How many parts of a car can be made better.
pub const TUNED_PARTS: usize = 3;

/// How far each part of a car has been made better, in stages from 0 for as
/// it was made: the engine, the brakes and the tyres.
pub type TuneStages = [u8; TUNED_PARTS];

rule_struct! {
    /// What better parts do for a car.
    pub struct TuneRules under "tune" {
        /// The most stages any part takes. 0 lets nobody tune a car.
        stages: 3.0,
        /// How much harder an engine pulls with each stage, as a share.
        engine: 0.15,
        /// How much harder the brakes bite with each stage, as a share.
        brakes: 0.2,
        /// How much better the tyres hold with each stage, as a share.
        tyres: 0.08,
    }
}

impl TuneRules {
    /// The most stages any part takes.
    pub fn most(&self) -> u8 {
        self.stages.clamp(0.0, 9.0) as u8
    }

    /// The rules a car made to `made` goes by with better parts in it.
    pub fn tuned(&self, made: &CarRules, stages: TuneStages) -> CarRules {
        let [engine, brakes, tyres] = stages.map(|stage| f64::from(stage.min(self.most())));
        CarRules {
            engine_torque_n_m: made.engine_torque_n_m * (1.0 + engine * self.engine.max(0.0)),
            brake_force_n: made.brake_force_n * (1.0 + brakes * self.brakes.max(0.0)),
            tyre_grip: made.tyre_grip * (1.0 + tyres * self.tyres.max(0.0)),
            ..*made
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_part_changes_its_own_thing_and_only_so_far() {
        let (rules, made) = (TuneRules::default(), CarRules::realistic());
        assert_eq!(rules.tuned(&made, [0; TUNED_PARTS]), made);
        let quick = rules.tuned(&made, [2, 0, 0]);
        assert!((quick.engine_torque_n_m / made.engine_torque_n_m - 1.3).abs() < 1e-9);
        assert_eq!(quick.tyre_grip, made.tyre_grip);
        assert_eq!(rules.tuned(&made, [9, 9, 9]), rules.tuned(&made, [3, 3, 3]));
    }
}
