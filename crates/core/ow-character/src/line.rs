//! Lines shot from a launcher that hold two things together, and the winch that takes them in.

use crate::handling::taut_pull_n;
use ow_rules::rule_struct;

rule_struct! {
    /// A launcher whose lines hold two things together.
    pub struct LineRules under "line" {
        /// 1 lets people shoot lines; 0 does not.
        enabled: 1.0,
        /// The farthest a line is shot, and the longest it gets, in metres.
        range_m: 80.0,
        /// How fast the winch takes a line in, in metres per second.
        reel_m_s: 7.0,
        /// The shortest it takes a line in to, in metres.
        shortest_m: 1.5,
        /// The most the winch pulls with, in newtons. It slips when more is asked of it.
        winch_n: 24000.0,
        /// The pull that parts a line whose winch stands still, in newtons.
        breaks_n: 70000.0,
        /// The most lines one person has out at once. The oldest goes first.
        most: 6.0,
    }
}

/// The weight of what a line holds that nothing moves, in kilograms: a wall, or the ground.
pub const HOLDS_FAST_KG: f64 = 1e9;
/// How many times its range a line may be stretched to while its winch slips.
const SLIPS_TO: f64 = 1.25;

/// A line between two things.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Line {
    /// How much of it is out, in metres.
    pub long_m: f64,
    /// Whether the winch takes it in.
    pub reels: bool,
}

impl Line {
    /// Lets `dt` seconds pass and returns how hard the line pulls its two ends together, in
    /// newtons, or `None` when it parts. The ends are `apart_m` metres apart, part at
    /// `parting_m_s`, and hold things of the two masses in kilograms.
    pub fn step(
        &mut self,
        dt: f64,
        (apart_m, parting_m_s): (f64, f64),
        masses_kg: (f64, f64),
        rules: &LineRules,
    ) -> Option<f64> {
        if !apart_m.is_finite() || !parting_m_s.is_finite() || apart_m > rules.range_m * SLIPS_TO {
            return None;
        }
        let was_m = self.long_m;
        if self.reels {
            let taken_m = rules.reel_m_s.max(0.0) * dt.max(0.0);
            // What hangs slack is taken in at once.
            let long_m = self.long_m.min(apart_m) - taken_m;
            self.long_m = long_m.max(rules.shortest_m.max(0.1)).min(was_m);
        }
        let pull_n = taut_pull_n(self.long_m, (apart_m, parting_m_s), masses_kg);
        if !self.reels {
            return (pull_n <= rules.breaks_n).then_some(pull_n);
        }
        let most_n = rules.winch_n.max(0.0);
        if pull_n > most_n {
            // The winch slips, and has taken nothing in.
            self.long_m = was_m;
        }
        Some(pull_n.min(most_n))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 60.0;

    /// Reels something of `mass_kg` that `rubs_n` newtons hold back towards a wall `apart_m`
    /// metres off for so many seconds. Returns how far off it is then, and the hardest pull.
    fn reeled(mass_kg: f64, rubs_n: f64, apart_m: f64, seconds: f64) -> (f64, f64) {
        let rules = LineRules::default();
        let mut line = Line {
            long_m: apart_m,
            reels: true,
        };
        let (mut apart_m, mut parting_m_s, mut hardest_n) = (apart_m, 0.0_f64, 0.0_f64);
        for _ in 0..(seconds / DT) as u32 {
            let ends = (apart_m, parting_m_s);
            let pull_n = line
                .step(DT, ends, (mass_kg, HOLDS_FAST_KG), &rules)
                .unwrap();
            hardest_n = hardest_n.max(pull_n);
            parting_m_s -= pull_n / mass_kg * DT;
            // Rubbing only ever slows.
            let rub = (rubs_n / mass_kg * DT).min(parting_m_s.abs());
            parting_m_s -= rub * parting_m_s.signum();
            apart_m = (apart_m + parting_m_s * DT).max(0.0);
        }
        (apart_m, hardest_n)
    }

    #[test]
    fn a_car_and_a_crate_come_in_and_the_winch_is_never_asked_too_much() {
        for (mass_kg, rubs_n) in [(20.0, 100.0), (1_500.0, 11_000.0)] {
            let (apart_m, hardest_n) = reeled(mass_kg, rubs_n, 30.0, 12.0);
            assert!(apart_m < 2.5, "{mass_kg} kg is still {apart_m} m off");
            assert!(hardest_n <= LineRules::default().winch_n);
        }
        // What it cannot move stays, and the line holds.
        assert!(reeled(50_000.0, 400_000.0, 30.0, 12.0).0 > 29.0);
    }

    #[test]
    fn a_line_holds_what_hangs_on_it_and_parts_when_torn() {
        let rules = LineRules::default();
        let mut line = Line {
            long_m: 10.0,
            reels: false,
        };
        let car = (1_500.0, HOLDS_FAST_KG);
        assert_eq!(line.step(DT, (9.0, 3.0), car, &rules), Some(0.0));
        assert!(line.step(DT, (10.2, 0.0), car, &rules).is_some());
        assert_eq!(line.long_m, 10.0);
        assert_eq!(line.step(DT, (16.0, 20.0), car, &rules), None);
        assert_eq!(line.step(DT, (rules.range_m * 2.0, 0.0), car, &rules), None);
        assert_eq!(line.step(DT, (f64::NAN, 0.0), car, &rules), None);
    }
}
