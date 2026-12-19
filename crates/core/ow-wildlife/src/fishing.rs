//! Fishing with a rod from the shore or a pier.
//!
//! A cast puts a line in the water. After a while, sooner around dawn
//! and dusk, a fish bites; the angler has a few seconds to strike. A
//! strike in time lands a fish of a kind that lives in water that
//! deep, of a length drawn for the cast. The default is catch and
//! release. Everything is drawn from a seed, the same on every machine.

use ow_math::SeededRng;
use ow_rules::rule_struct;

rule_struct! {
    /// How fishing goes.
    pub struct FishingRules under "fishing" {
        /// 1 lets people fish; 0 leaves the rod a thing to carry.
        enabled: 1.0,
        /// How far a cast reaches over the ground, in metres.
        cast_m: 12.0,
        /// The shallowest water worth a cast, in metres.
        least_depth_m: 0.5,
        /// The soonest a fish bites after a cast at midday, in seconds.
        bite_after_s: 6.0,
        /// The latest a fish bites after a cast at midday, in seconds.
        bite_within_s: 30.0,
        /// How many times sooner fish bite at dawn and dusk than at midday.
        twilight_times: 2.5,
        /// How long the angler has to strike once a fish bites, in seconds.
        strike_s: 3.0,
        /// 1 keeps what is caught, to no purpose yet; 0 lets it go.
        keep: 0.0,
        /// How far an angler may step from where they cast before the
        /// line is reeled in, in metres.
        stay_within_m: 1.5,
    }
}

/// A kind of fish caught from the shore and piers of Santa Monica Bay.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Fish {
    /// Barred surfperch: the surf zone, over sand.
    Surfperch,
    /// California corbina: the shallowest surf.
    Corbina,
    /// Pacific chub mackerel: schools off piers.
    Mackerel,
    /// Jacksmelt: near the surface off piers.
    Jacksmelt,
    /// California halibut: on the bottom in deeper water.
    Halibut,
}

impl Fish {
    /// Every kind.
    pub const ALL: [Self; 5] = [
        Self::Surfperch,
        Self::Corbina,
        Self::Mackerel,
        Self::Jacksmelt,
        Self::Halibut,
    ];

    /// Its name in the lower case of running text.
    pub fn name(self) -> &'static str {
        match self {
            Self::Surfperch => "barred surfperch",
            Self::Corbina => "California corbina",
            Self::Mackerel => "Pacific chub mackerel",
            Self::Jacksmelt => "jacksmelt",
            Self::Halibut => "California halibut",
        }
    }

    /// The shallowest and deepest water it is caught in, in metres.
    pub fn depths_m(self) -> (f64, f64) {
        match self {
            Self::Surfperch => (0.5, 4.0),
            Self::Corbina => (0.5, 2.0),
            Self::Mackerel => (3.0, 60.0),
            Self::Jacksmelt => (2.0, 30.0),
            Self::Halibut => (3.0, 60.0),
        }
    }

    /// The shortest and longest it is caught at, in centimetres.
    pub fn lengths_cm(self) -> (f64, f64) {
        match self {
            Self::Surfperch => (15.0, 40.0),
            Self::Corbina => (30.0, 65.0),
            Self::Mackerel => (20.0, 45.0),
            Self::Jacksmelt => (20.0, 40.0),
            Self::Halibut => (40.0, 110.0),
        }
    }
}

/// A fish landed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Catch {
    /// What it is.
    pub fish: Fish,
    /// How long it is, in centimetres.
    pub length_cm: f64,
}

/// What became of a line in one step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineEvent {
    /// A fish has taken the bait: strike now.
    Bite,
    /// The fish got off: the angler was too slow.
    Missed,
}

/// A line in the water.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Line {
    /// What will be landed if the angler strikes in time.
    hooked: Catch,
    /// The seconds until the bite; negative once it has come.
    bite_in_s: f64,
    /// The seconds left to strike, once a fish has bitten.
    strike_left_s: f64,
}

/// How much sooner fish bite at an hour of the local day, 1 at midday
/// and midnight and `twilight_times` at six in the morning and evening.
fn eagerness(hour: f64, twilight_times: f64) -> f64 {
    let hour = hour.rem_euclid(24.0);
    let from_twilight = (hour - 6.0).abs().min((hour - 18.0).abs());
    let near = (1.0 - from_twilight / 3.0).clamp(0.0, 1.0);
    1.0 + (twilight_times.max(1.0) - 1.0) * near
}

impl Line {
    /// Casts into water `depth_m` deep at `hour` of the local day.
    /// `None` when the rules switch fishing off, the water is too
    /// shallow, or nothing lives in water that deep.
    pub fn cast(
        rng: &mut SeededRng,
        hour: f64,
        depth_m: f64,
        rules: &FishingRules,
    ) -> Option<Self> {
        if rules.enabled < 0.5 || depth_m.is_nan() || depth_m < rules.least_depth_m {
            return None;
        }
        let living: Vec<Fish> = Fish::ALL
            .into_iter()
            .filter(|fish| {
                let (least, most) = fish.depths_m();
                depth_m >= least && depth_m <= most
            })
            .collect();
        let fish = *living.get(rng.index(living.len().max(1)))?;
        let (shortest, longest) = fish.lengths_cm();
        // Small ones are commoner than big ones.
        let share = rng.next_f64() * rng.next_f64();
        let length_cm = shortest + (longest - shortest) * share;
        let soonest = rules.bite_after_s.max(0.0);
        let latest = rules.bite_within_s.max(soonest);
        let wait =
            (soonest + (latest - soonest) * rng.next_f64()) / eagerness(hour, rules.twilight_times);
        Some(Self {
            hooked: Catch { fish, length_cm },
            bite_in_s: wait,
            strike_left_s: rules.strike_s.max(0.0),
        })
    }

    /// True while a fish is on and the angler may strike.
    pub fn is_biting(&self) -> bool {
        self.bite_in_s <= 0.0 && self.strike_left_s > 0.0
    }

    /// True once the fish has got off: the line has nothing on it.
    pub fn is_spent(&self) -> bool {
        self.bite_in_s <= 0.0 && self.strike_left_s <= 0.0
    }

    /// Lets `dt` seconds pass.
    pub fn step(&mut self, dt: f64) -> Option<LineEvent> {
        let dt = dt.max(0.0);
        if self.bite_in_s > 0.0 {
            self.bite_in_s -= dt;
            return (self.bite_in_s <= 0.0).then_some(LineEvent::Bite);
        }
        if self.strike_left_s > 0.0 {
            self.strike_left_s -= dt;
            return (self.strike_left_s <= 0.0).then_some(LineEvent::Missed);
        }
        None
    }

    /// The angler strikes. Returns the fish if one was on.
    pub fn strike(&mut self) -> Option<Catch> {
        if !self.is_biting() {
            return None;
        }
        self.strike_left_s = 0.0;
        Some(self.hooked)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cast_waits_bites_and_lands_a_fish_struck_in_time() {
        let rules = FishingRules::default();
        let mut rng = SeededRng::new(7);
        let mut line = Line::cast(&mut rng, 12.0, 2.0, &rules).unwrap();
        assert!(line.strike().is_none(), "nothing is on yet");
        let mut waited = 0.0;
        while line.step(0.1) != Some(LineEvent::Bite) {
            waited += 0.1;
            assert!(waited < 60.0);
        }
        assert!(waited >= rules.bite_after_s - 0.2 && waited <= rules.bite_within_s + 0.2);
        assert!(line.is_biting());
        let landed = line.strike().unwrap();
        let (least, most) = landed.fish.depths_m();
        assert!((least..=most).contains(&2.0), "{landed:?}");
        let (shortest, longest) = landed.fish.lengths_cm();
        assert!(
            (shortest..=longest).contains(&landed.length_cm),
            "{landed:?}"
        );
        assert!(line.strike().is_none(), "one fish to a cast");
        assert!(line.is_spent());
    }

    #[test]
    fn a_slow_angler_loses_the_fish() {
        let rules = FishingRules::default();
        let mut line = Line::cast(&mut SeededRng::new(3), 12.0, 10.0, &rules).unwrap();
        let mut events = Vec::new();
        for _ in 0..600 {
            events.extend(line.step(0.1));
        }
        assert_eq!(events, [LineEvent::Bite, LineEvent::Missed]);
        assert!(line.is_spent() && line.strike().is_none());
    }

    #[test]
    fn fish_bite_sooner_at_dawn_and_live_where_the_water_suits_them() {
        let rules = FishingRules::default();
        let wait = |hour: f64| {
            (0..200)
                .map(|seed| {
                    let mut line =
                        Line::cast(&mut SeededRng::new(seed), hour, 5.0, &rules).unwrap();
                    let mut waited = 0.0;
                    while line.step(0.1) != Some(LineEvent::Bite) {
                        waited += 0.1;
                    }
                    waited
                })
                .sum::<f64>()
                / 200.0
        };
        assert!(
            wait(6.0) < wait(12.0) * 0.6,
            "{} against {}",
            wait(6.0),
            wait(12.0)
        );
        // The surf has its fish and deep water has others.
        for seed in 0..50 {
            let mut shallow = Line::cast(&mut SeededRng::new(seed), 12.0, 1.0, &rules).unwrap();
            shallow.bite_in_s = 0.0;
            let fish = shallow.strike().unwrap().fish;
            assert!(matches!(fish, Fish::Surfperch | Fish::Corbina), "{fish:?}");
        }
        assert!(Line::cast(&mut SeededRng::new(1), 12.0, 0.2, &rules).is_none());
        assert!(Line::cast(&mut SeededRng::new(1), 12.0, 500.0, &rules).is_none());
        let off = FishingRules {
            enabled: 0.0,
            ..rules
        };
        assert!(Line::cast(&mut SeededRng::new(1), 12.0, 5.0, &off).is_none());
    }
}
