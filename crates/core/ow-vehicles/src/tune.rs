//! Better parts for a car, and what they change.

use crate::CarRules;
use ow_rules::rule_struct;

/// How many parts of a car can be made better.
pub const TUNED_PARTS: usize = 3;

/// What is added to the stage of a car's tyres while they are flat.
pub const FLAT: u8 = 0x80;
/// Where the tyres are among the parts.
const TYRES: usize = 2;

/// Whether the tyres of a car with these parts are flat.
pub fn has_flat_tyres(stages: TuneStages) -> bool {
    stages[TYRES] & FLAT != 0
}

/// The same parts with the tyres flat, or with air in them again.
pub fn with_tyres_flat(mut stages: TuneStages, flat: bool) -> TuneStages {
    let tyres = &mut stages[TYRES];
    *tyres = if flat { *tyres | FLAT } else { *tyres & !FLAT };
    stages
}

/// How far each part of a car has been made better, in stages from 0 for as
/// it was made: the engine, the brakes and the tyres. The stage of the tyres
/// has [`FLAT`] added to it while they are flat.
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
        /// The share of its grip a car keeps on flat tyres, 0 to 1.
        flat_grip: 0.6,
        /// The share of its pull a car can use on flat tyres, 0 to 1.
        flat_pull: 0.45,
        /// What flat tyres add to the rolling resistance, as a share of the
        /// weight on a wheel.
        flat_drags: 0.11,
    }
}

impl TuneRules {
    /// The most stages any part takes.
    pub fn most(&self) -> u8 {
        self.stages.clamp(0.0, 9.0) as u8
    }

    /// These parts, with none made better than any can be.
    pub fn held_to(&self, stages: TuneStages) -> TuneStages {
        let held = stages.map(|stage| (stage & !FLAT).min(self.most()));
        with_tyres_flat(held, has_flat_tyres(stages))
    }

    /// The rules a car made to `made` goes by with better parts in it.
    pub fn tuned(&self, made: &CarRules, stages: TuneStages) -> CarRules {
        let held = with_tyres_flat(self.held_to(stages), false);
        let [engine, brakes, tyres] = held.map(f64::from);
        let (pull, grip, drags) = if has_flat_tyres(stages) {
            (
                self.flat_pull.clamp(0.0, 1.0),
                self.flat_grip.clamp(0.0, 1.0),
                self.flat_drags.max(0.0),
            )
        } else {
            (1.0, 1.0, 0.0)
        };
        CarRules {
            engine_torque_n_m: made.engine_torque_n_m
                * (1.0 + engine * self.engine.max(0.0))
                * pull,
            brake_force_n: made.brake_force_n * (1.0 + brakes * self.brakes.max(0.0)),
            tyre_grip: made.tyre_grip * (1.0 + tyres * self.tyres.max(0.0)) * grip,
            rolling_resistance: made.rolling_resistance + drags,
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

    #[test]
    fn flat_tyres_hold_less_and_are_as_good_as_before_once_mended() {
        let (rules, made) = (TuneRules::default(), CarRules::realistic());
        let flat = with_tyres_flat([1, 0, 2], true);
        assert!(has_flat_tyres(flat) && !has_flat_tyres([1, 0, 2]));
        let (limps, goes) = (rules.tuned(&made, flat), rules.tuned(&made, [1, 0, 2]));
        assert!(limps.tyre_grip < goes.tyre_grip && limps.tyre_grip > 0.3);
        assert!(limps.engine_torque_n_m < goes.engine_torque_n_m);
        assert!(limps.rolling_resistance > goes.rolling_resistance);
        assert_eq!(with_tyres_flat(rules.held_to(flat), false), [1, 0, 2]);
        assert_eq!(rules.held_to([9, 9, 9 | FLAT]), [3, 3, 3 | FLAT]);
    }
}
