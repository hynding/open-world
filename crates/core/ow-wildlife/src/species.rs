//! Which animals there are, where each lives and when it is about.

use ow_rules::rule_struct;

rule_struct! {
    /// How much wildlife there is.
    pub struct WildlifeRules under "wildlife" {
        /// The number of flocks and pods is multiplied by this; 0 leaves
        /// the world empty of animals.
        density: 1.0,
        /// The most animals that are out around the players at once.
        most_animals: 48.0,
        /// 1 has vehicles that hit an animal send it tumbling, to get up and
        /// run off; 0 has them pass through it.
        harm: 1.0,
        /// How near a fast vehicle must come to frighten an animal, in
        /// metres.
        shuns_vehicles_m: 18.0,
    }
}

/// A kind of place an animal lives in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Habitat {
    /// Open water.
    Sea,
    /// Where the land meets the sea: beach, pier and surf.
    Shore,
    /// Streets and buildings.
    Town,
    /// Open land: hills, canyons and scrub.
    Hills,
}

/// A kind of animal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Species {
    /// A western gull: loose flocks along the shore.
    Gull,
    /// A brown pelican: lines low over the sea.
    Pelican,
    /// An American crow: small bands over the town.
    Crow,
    /// A red-tailed hawk: one or two, circling high over the hills.
    Hawk,
    /// A common bottlenose dolphin: pods just off the beach.
    Dolphin,
    /// A mule deer: small herds grazing on the hills.
    Deer,
    /// A coyote: one or two, mostly at dusk and dawn.
    Coyote,
    /// A brush rabbit: a few together, never far from the scrub.
    Rabbit,
}

impl Species {
    /// Every species.
    pub const ALL: [Species; 8] = [
        Species::Gull,
        Species::Pelican,
        Species::Crow,
        Species::Hawk,
        Species::Dolphin,
        Species::Deer,
        Species::Coyote,
        Species::Rabbit,
    ];

    /// The species' name.
    pub fn name(self) -> &'static str {
        match self {
            Species::Gull => "gull",
            Species::Pelican => "pelican",
            Species::Crow => "crow",
            Species::Hawk => "hawk",
            Species::Dolphin => "dolphin",
            Species::Deer => "deer",
            Species::Coyote => "coyote",
            Species::Rabbit => "rabbit",
        }
    }

    /// Where the species lives.
    pub fn habitat(self) -> Habitat {
        match self {
            Species::Gull => Habitat::Shore,
            Species::Pelican | Species::Dolphin => Habitat::Sea,
            Species::Crow => Habitat::Town,
            Species::Hawk | Species::Deer | Species::Coyote | Species::Rabbit => Habitat::Hills,
        }
    }

    /// True for an animal that swims.
    pub fn swims(self) -> bool {
        self == Species::Dolphin
    }

    /// True for an animal that goes on its feet. One that neither swims
    /// nor walks flies.
    pub fn walks(self) -> bool {
        matches!(self, Species::Deer | Species::Coyote | Species::Rabbit)
    }

    /// True for a bird.
    pub fn flies(self) -> bool {
        !self.swims() && !self.walks()
    }

    /// The fastest it goes when it flees, in metres per second.
    pub fn run_m_s(self) -> f64 {
        match self {
            Species::Deer => 13.0,
            Species::Coyote => 11.0,
            Species::Rabbit => 9.0,
            other => other.cruise_m_s() * 1.3,
        }
    }

    /// How near someone on foot may come before it flees, in metres; 0 for
    /// one that takes no notice of people.
    pub fn shy_m(self) -> f64 {
        match self {
            Species::Deer => 24.0,
            Species::Coyote => 16.0,
            Species::Rabbit => 9.0,
            _ => 0.0,
        }
    }

    /// What one weighs, in kilograms.
    pub fn mass_kg(self) -> f64 {
        match self {
            Species::Gull => 1.0,
            Species::Pelican => 3.5,
            Species::Crow => 0.45,
            Species::Hawk => 1.1,
            Species::Dolphin => 200.0,
            Species::Deer => 60.0,
            Species::Coyote => 14.0,
            Species::Rabbit => 0.8,
        }
    }

    /// The fewest and the most animals in one group.
    pub fn group_size(self) -> (u32, u32) {
        match self {
            Species::Gull => (5, 12),
            Species::Pelican => (4, 9),
            Species::Crow => (3, 7),
            Species::Hawk => (1, 2),
            Species::Dolphin => (3, 8),
            Species::Deer => (2, 6),
            Species::Coyote => (1, 2),
            Species::Rabbit => (2, 4),
        }
    }

    /// The speed the animal travels at, in metres per second.
    pub fn cruise_m_s(self) -> f64 {
        match self {
            Species::Gull => 10.0,
            Species::Pelican => 12.0,
            Species::Crow => 9.0,
            Species::Hawk => 11.0,
            Species::Dolphin => 3.5,
            Species::Deer => 1.2,
            Species::Coyote => 1.7,
            Species::Rabbit => 0.5,
        }
    }

    /// The lowest and highest the animal keeps, in metres above the
    /// ground or the sea under it; below zero is under water.
    pub fn height_band_m(self) -> (f64, f64) {
        match self {
            Species::Gull => (6.0, 40.0),
            Species::Pelican => (1.5, 12.0),
            Species::Crow => (8.0, 30.0),
            Species::Hawk => (60.0, 160.0),
            Species::Dolphin => (-3.0, -0.3),
            Species::Deer | Species::Coyote | Species::Rabbit => (0.0, 0.1),
        }
    }

    /// The animal's size: its wing span or width, its body's height and
    /// its length, in metres.
    pub fn size_m(self) -> (f64, f64, f64) {
        match self {
            Species::Gull => (1.4, 0.2, 0.62),
            Species::Pelican => (2.1, 0.3, 1.3),
            Species::Crow => (0.95, 0.16, 0.45),
            Species::Hawk => (1.25, 0.2, 0.55),
            Species::Dolphin => (0.6, 0.6, 2.8),
            Species::Deer => (0.42, 1.45, 1.5),
            Species::Coyote => (0.26, 0.66, 1.1),
            Species::Rabbit => (0.13, 0.24, 0.34),
        }
    }

    /// The animal's main colour, as linear red, green, blue and alpha.
    pub fn color(self) -> [f32; 4] {
        match self {
            Species::Gull => [0.86, 0.86, 0.84, 1.0],
            Species::Pelican => [0.42, 0.36, 0.3, 1.0],
            Species::Crow => [0.03, 0.03, 0.035, 1.0],
            Species::Hawk => [0.45, 0.25, 0.14, 1.0],
            Species::Dolphin => [0.33, 0.37, 0.42, 1.0],
            Species::Deer => [0.36, 0.25, 0.16, 1.0],
            Species::Coyote => [0.38, 0.31, 0.22, 1.0],
            Species::Rabbit => [0.27, 0.2, 0.13, 1.0],
        }
    }

    /// How far the point a group gathers around roams from where the
    /// group was first seen, in metres.
    pub fn range_m(self) -> f64 {
        match self {
            Species::Gull => 120.0,
            Species::Pelican => 200.0,
            Species::Crow => 90.0,
            Species::Hawk => 220.0,
            Species::Dolphin => 150.0,
            Species::Deer => 70.0,
            Species::Coyote => 110.0,
            Species::Rabbit => 22.0,
        }
    }

    /// The share of the species' groups that are about, 0 to 1, at an
    /// hour of the local day in the weather given by the rain rate in
    /// millimetres per hour and the wind speed in metres per second.
    /// Deer graze at dawn and dusk above all and coyotes go about in the dark.
    /// Birds roost at night and sit out heavy rain and gales; gulls fly
    /// at dawn and dusk above all; dolphins take no notice of rain.
    pub fn presence(self, hour: f64, rain_mm_h: f64, wind_m_s: f64) -> f64 {
        let hour = hour.rem_euclid(24.0);
        let bump = |centre: f64, width: f64| {
            let away = (hour - centre).abs();
            let x = away.min(24.0 - away) / width;
            (-x * x).exp()
        };
        // Daylight, by the clock: full from seven to six, none at night.
        let day = (((hour - 5.5) / 1.5).clamp(0.0, 1.0)).min(((19.5 - hour) / 1.5).clamp(0.0, 1.0));
        let by_hour = match self {
            Species::Gull => (0.55 * day + 0.45 * (bump(7.0, 1.5) + bump(17.5, 1.5))).min(1.0),
            Species::Pelican => 0.9 * day,
            Species::Crow => (0.6 * day + 0.4 * bump(17.0, 1.2)).min(1.0),
            // Hawks ride the warm air of the middle of the day.
            Species::Hawk => bump(13.0, 3.5),
            Species::Dolphin => 0.35 + 0.45 * (bump(8.0, 2.5) + bump(17.0, 2.5)).min(1.0),
            Species::Deer => (0.4 * day + 0.6 * (bump(6.5, 1.8) + bump(18.5, 1.8))).min(1.0),
            Species::Coyote => (0.2 + 0.6 * (bump(5.5, 2.0) + bump(20.0, 2.5))).min(1.0),
            // Out to feed at both ends of the day, and under a bush at noon.
            Species::Rabbit => (0.3 + 0.7 * (bump(7.0, 2.0) + bump(18.0, 2.2))).min(1.0),
        };
        let by_weather = if self.swims() {
            1.0
        } else {
            let rain = 1.0 - (rain_mm_h / 8.0).clamp(0.0, 1.0) * 0.9;
            let gale = 1.0 - ((wind_m_s - 10.0) / 10.0).clamp(0.0, 1.0) * 0.8;
            rain * gale
        };
        (by_hour * by_weather).clamp(0.0, 1.0)
    }

    /// True for a small animal that keeps to a patch of its own, so that
    /// there may be some wherever larger ones live too.
    pub fn is_underfoot(self) -> bool {
        self == Species::Rabbit
    }

    /// The species that live in a habitat.
    pub fn living_in(habitat: Habitat) -> impl Iterator<Item = Species> {
        Self::ALL
            .into_iter()
            .filter(move |species| species.habitat() == habitat)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn birds_roost_at_night_and_shelter_from_storms() {
        for species in [
            Species::Gull,
            Species::Pelican,
            Species::Crow,
            Species::Hawk,
        ] {
            assert!(
                species.presence(2.0, 0.0, 2.0) < 0.05,
                "{species:?} at night"
            );
            let fair = species.presence(13.0, 0.0, 3.0);
            let storm = species.presence(13.0, 14.0, 18.0);
            assert!(fair > 0.5, "{species:?} at midday is {fair}");
            assert!(storm < 0.2 * fair, "{species:?} in a storm is {storm}");
        }
    }

    #[test]
    fn gulls_fly_most_at_dawn_and_dusk_and_dolphins_ignore_rain() {
        assert!(Species::Gull.presence(7.0, 0.0, 3.0) > Species::Gull.presence(12.0, 0.0, 3.0));
        assert_eq!(
            Species::Dolphin.presence(9.0, 14.0, 18.0),
            Species::Dolphin.presence(9.0, 0.0, 0.0)
        );
        assert!(Species::Dolphin.presence(2.0, 0.0, 0.0) > 0.2);
    }

    #[test]
    fn every_habitat_has_someone_living_in_it() {
        for habitat in [Habitat::Sea, Habitat::Shore, Habitat::Town, Habitat::Hills] {
            assert!(Species::living_in(habitat).count() >= 1, "{habitat:?}");
        }
        for species in Species::ALL {
            let (low, high) = species.height_band_m();
            assert!(low < high);
            let (few, many) = species.group_size();
            assert!(few >= 1 && few <= many);
            assert_eq!(species.swims(), high < 0.0);
        }
    }
}
