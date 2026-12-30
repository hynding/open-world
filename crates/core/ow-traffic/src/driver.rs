//! One driver following the road and the car ahead.

use crate::TrafficRules;
use ow_math::SeededRng;

/// The exponent of the Intelligent Driver Model's free-road term.
const FREE_ROAD_EXPONENT: f64 = 4.0;

/// What is ahead of a driver in their lane.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ahead {
    /// The clear distance to it, bumper to bumper, in metres.
    pub gap_m: f64,
    /// How fast it is moving away along the lane, in metres per second;
    /// 0 for something standing still.
    pub speed_m_s: f64,
}

/// How somebody drives next to the usual.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Manner {
    /// How their speed on an open road compares with the usual, around 1.
    pub keenness: f64,
    /// The same for the time they keep to the car ahead and wait for before they
    /// pull out, around 1: more for the careful.
    pub headway: f64,
    /// The same for how hard they speed up, around 1.
    pub briskness: f64,
}

impl Manner {
    /// One who drives as is usual.
    pub const USUAL: Self = Self {
        keenness: 1.0,
        headway: 1.0,
        briskness: 1.0,
    };

    /// The manner of whoever is drawn with `rng`. Those in a hurry go faster, keep closer and
    /// set off harder. `rules` say how much drivers differ.
    pub fn draw(rng: &mut SeededRng, rules: &TrafficRules) -> Self {
        let differs = rules.manners.max(0.0);
        // Two draws, so that most are near the middle, and one more so that not all who are
        // quick are close behind others too.
        let hurry = rng.range(-0.5, 0.5) + rng.range(-0.5, 0.5);
        let own = rng.range(-0.25, 0.25);
        let least = 0.4;
        Self {
            keenness: (1.0 + 0.13 * hurry * differs).max(least),
            headway: (1.0 - (0.35 * hurry + own) * differs).max(least),
            briskness: (1.0 + (0.3 * hurry - own * 0.4) * differs).max(least),
        }
    }
}

/// One car's driver.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Driver {
    /// How far along the road's line the car is, in metres from the
    /// line's start.
    pub along_m: f64,
    /// True when the car travels from the line's start to its end.
    pub forward: bool,
    /// The car's speed, in metres per second.
    pub speed_m_s: f64,
    /// How they drive.
    pub manner: Manner,
}

/// What a step of driving did.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DriverStep {
    /// How far the car moved, in metres.
    pub moved_m: f64,
    /// The acceleration the driver chose, in metres per second squared;
    /// negative when braking.
    pub acceleration_m_s2: f64,
    /// True when the car has reached the end of the line in its
    /// direction of travel.
    pub at_end: bool,
}

impl Driver {
    /// The acceleration the driver chooses, in metres per second squared,
    /// for a road whose usual speed now is `usual_m_s` and with `ahead`
    /// in the lane, if anything is.
    pub fn acceleration_m_s2(
        &self,
        rules: &TrafficRules,
        usual_m_s: f64,
        ahead: Option<Ahead>,
    ) -> f64 {
        let wanted = (usual_m_s * rules.speed_scale * self.manner.keenness).max(0.1);
        let speed = self.speed_m_s.max(0.0);
        let most = (rules.acceleration_m_s2 * self.manner.briskness).max(0.1);
        let comfortable = rules.braking_m_s2.max(0.1);
        let free = 1.0 - (speed / wanted).powf(FREE_ROAD_EXPONENT);
        let held_back = ahead.map_or(0.0, |ahead| {
            let closing = speed - ahead.speed_m_s;
            let wanted_gap = rules.standstill_gap_m
                + (speed * rules.headway_s * self.manner.headway
                    + speed * closing / (2.0 * (most * comfortable).sqrt()))
                .max(0.0);
            let ratio = wanted_gap / ahead.gap_m.max(0.05);
            ratio * ratio
        });
        (most * (free - held_back)).max(-rules.hardest_braking_m_s2.abs())
    }

    /// Drives for `dt` seconds along a line `length_m` metres long.
    pub fn step(
        &mut self,
        dt: f64,
        rules: &TrafficRules,
        usual_m_s: f64,
        ahead: Option<Ahead>,
        length_m: f64,
    ) -> DriverStep {
        let dt = dt.max(0.0);
        let acceleration = self.acceleration_m_s2(rules, usual_m_s, ahead);
        let before = self.speed_m_s.max(0.0);
        self.speed_m_s = (before + acceleration * dt).max(0.0);
        // The distance covered while the speed changes evenly; a car that
        // brakes to a stop within the step does not roll backwards.
        let mut moved = (before + self.speed_m_s) * 0.5 * dt;
        if let Some(ahead) = ahead {
            // Never into what is ahead, whatever the step length.
            moved = moved.min((ahead.gap_m + ahead.speed_m_s * dt - 0.05).max(0.0));
        }
        let (next, at_end) = if self.forward {
            let next = self.along_m + moved;
            (next.min(length_m), next >= length_m)
        } else {
            let next = self.along_m - moved;
            (next.max(0.0), next <= 0.0)
        };
        let moved_m = (next - self.along_m).abs();
        self.along_m = next;
        DriverStep {
            moved_m,
            acceleration_m_s2: acceleration,
            at_end,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 60.0;

    fn driver() -> Driver {
        Driver {
            along_m: 0.0,
            forward: true,
            speed_m_s: 0.0,
            manner: Manner::USUAL,
        }
    }

    #[test]
    fn an_open_road_is_driven_at_its_usual_speed() {
        let rules = TrafficRules::default();
        let mut car = driver();
        let mut hardest: f64 = 0.0;
        for _ in 0..(40 * 60) {
            let step = car.step(DT, &rules, 12.5, None, 10_000.0);
            hardest = hardest.max(step.acceleration_m_s2);
        }
        assert!((car.speed_m_s - 12.5).abs() < 0.3, "{}", car.speed_m_s);
        assert!(hardest <= rules.acceleration_m_s2 + 1e-9);
    }

    #[test]
    fn those_in_a_hurry_keep_closer_and_everybody_stops_in_time() {
        let rules = TrafficRules::default();
        let mut keeps_m: Vec<f64> = Vec::new();
        for seed in 0..200 {
            let mut car = Driver {
                manner: Manner::draw(&mut SeededRng::new(seed), &rules),
                ..driver()
            };
            let mut lead_m = 40.0;
            for tick in 0..(80 * 60) {
                let speed_m_s = if tick < 60 * 60 { 11.0 } else { 0.0 };
                lead_m += speed_m_s * DT;
                let ahead = Ahead {
                    gap_m: lead_m - car.along_m,
                    speed_m_s,
                };
                car.step(DT, &rules, 20.0, Some(ahead), 10_000.0);
                assert!(lead_m > car.along_m, "{:?}", car.manner);
                if tick == 60 * 60 - 1 {
                    keeps_m.push(lead_m - car.along_m);
                }
            }
        }
        keeps_m.sort_by(f64::total_cmp);
        assert!(keeps_m[180] > keeps_m[20] + 4.0, "{keeps_m:?}");
        let alike = TrafficRules {
            manners: 0.0,
            ..rules
        };
        let drawn = Manner::draw(&mut SeededRng::new(5), &alike);
        assert_eq!(drawn, Manner::USUAL);
    }

    #[test]
    fn a_driver_stops_short_of_something_standing_in_the_lane() {
        let rules = TrafficRules::default();
        let mut car = driver();
        car.speed_m_s = 15.0;
        let wall_m = 120.0;
        let mut hardest_braking: f64 = 0.0;
        for _ in 0..(40 * 60) {
            let ahead = Ahead {
                gap_m: wall_m - car.along_m,
                speed_m_s: 0.0,
            };
            let step = car.step(DT, &rules, 15.0, Some(ahead), 10_000.0);
            hardest_braking = hardest_braking.max(-step.acceleration_m_s2);
        }
        assert!(car.speed_m_s < 0.05, "still moving at {}", car.speed_m_s);
        let gap = wall_m - car.along_m;
        assert!(gap > 1.5 && gap < 4.0, "stopped {gap} m short");
        assert!(hardest_braking < 4.5, "braked at {hardest_braking}");
    }

    #[test]
    fn a_driver_follows_a_slower_car_at_a_safe_distance() {
        let rules = TrafficRules::default();
        let mut car = driver();
        car.speed_m_s = 15.0;
        let mut leader_m = 40.0;
        let leader_speed = 8.0;
        let mut closest: f64 = f64::MAX;
        for _ in 0..(60 * 60) {
            leader_m += leader_speed * DT;
            let ahead = Ahead {
                gap_m: leader_m - car.along_m,
                speed_m_s: leader_speed,
            };
            car.step(DT, &rules, 15.0, Some(ahead), 100_000.0);
            closest = closest.min(leader_m - car.along_m);
        }
        assert!(
            (car.speed_m_s - leader_speed).abs() < 0.2,
            "{}",
            car.speed_m_s
        );
        let gap = leader_m - car.along_m;
        // The standstill gap plus the headway at the leader's speed.
        assert!(
            (gap - (2.5 + 8.0 * 1.5)).abs() < 2.5,
            "following at {gap} m"
        );
        assert!(closest > 2.0, "came within {closest} m");
    }

    #[test]
    fn a_car_never_passes_through_what_is_ahead_even_with_a_long_step() {
        let rules = TrafficRules::default();
        let mut car = driver();
        car.speed_m_s = 20.0;
        let ahead = Ahead {
            gap_m: 3.0,
            speed_m_s: 0.0,
        };
        let step = car.step(1.0, &rules, 20.0, Some(ahead), 1_000.0);
        assert!(step.moved_m <= 3.0);
    }

    #[test]
    fn the_end_of_the_line_is_reported_in_both_directions() {
        let rules = TrafficRules::default();
        let mut car = driver();
        car.speed_m_s = 10.0;
        car.along_m = 99.9;
        assert!(car.step(0.1, &rules, 10.0, None, 100.0).at_end);
        let mut back = Driver {
            along_m: 0.2,
            forward: false,
            speed_m_s: 10.0,
            manner: Manner::USUAL,
        };
        assert!(back.step(0.1, &rules, 10.0, None, 100.0).at_end);
        assert_eq!(back.along_m, 0.0);
    }
}
