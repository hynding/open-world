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
        /// The share, 0 to 1, of the places in town a raccoon might be that a skunk has.
        skunk_share: 0.28,
        /// The share, 0 to 1, of those places that an opossum has.
        opossum_share: 0.3,
        /// The share, 0 to 1, of the places on the hills a hawk might be that an owl has
        /// instead, to hunt over by night.
        owl_share: 0.45,
        /// The share, 0 to 1, of those places that a turkey vulture has by day.
        vulture_share: 0.3,
        /// The share, 0 to 1, of the places in town crows might be that parakeets have.
        parakeet_share: 0.3,
        /// The share, 0 to 1, of the places on the hills rabbits might be that quail have.
        quail_share: 0.4,
        /// The share of the groups of sea lions that are harbour seals instead.
        seal_share: 0.35,
        /// The share of the usual distance at which animals run from someone
        /// who keeps low, 0 to 1.
        crouched_share: 0.45,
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
    /// A gray whale: one or two on their way along the coast, in winter and
    /// spring.
    GrayWhale,
    /// A California sea lion: a few that hunt and rest off the beach.
    SeaLion,
    /// A harbour seal: one or two close in by the rocks, where sea lions might be
    /// instead. It keeps quiet, and well away from people.
    HarbourSeal,
    /// A young white shark: on its own in the warm shallows of summer, after
    /// rays and not after people.
    WhiteShark,
    /// A raccoon: a family of them about the bins and gardens of the town at night.
    Raccoon,
    /// A bobcat: on its own on the hills, where a coyote might be instead.
    Bobcat,
    /// A mountain lion: hardly ever there, on its own on the hills in the dark, and gone
    /// before anyone is near.
    MountainLion,
    /// A striped skunk: on its own in the gardens of the town at night, where a raccoon
    /// might be instead, in no hurry to get out of anyone's way.
    Skunk,
    /// A Virginia opossum: on its own in town at night.
    Opossum,
    /// A great horned owl: low and silent over the hills at night, but for its hooting.
    Owl,
    /// A turkey vulture: one or two that rock on raised wings over the hills all day.
    Vulture,
    /// A red-masked parakeet: green flocks that rush screeching over the town.
    Parakeet,
    /// A California quail: a covey that runs about under the scrub.
    Quail,
    /// A house cat: on its own about the gardens of the town by day.
    Cat,
}

/// How a species leaps out of the water.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Leaps {
    /// The share of the times it comes up that it leaps, and the share of its
    /// leaps after which it leaps again.
    pub(crate) chance: f64,
    pub(crate) again: f64,
    /// How far above the water its underside is at the top, in metres.
    pub(crate) peak_m: f64,
    /// How fast it goes along meanwhile, in metres per second.
    pub(crate) along_m_s: f64,
    /// How steeply it comes out, nose up, and falls back, nose down, in radians. A
    /// whale falls on its side.
    pub(crate) up_rad: f64,
    pub(crate) down_rad: f64,
}

/// How many days a year has.
const YEAR_DAYS: f64 = 365.2425;
/// How long a species takes to arrive or to leave, in days.
const COMES_DAYS: f64 = 14.0;
/// The days of the year from which to which there are fawns with spots, and how large they are
/// against a doe on the first and on the last of them.
const FAWNS_DAYS: (f64, f64) = (155.0, 285.0);
const FAWN_SIZE: (f64, f64) = (0.45, 0.7);
/// The coats of cats: brown and grey tabby, ginger, black, black with a white breast, white.
pub(crate) const CATS: [[f32; 4]; 6] = [
    [0.2, 0.15, 0.1, 1.0],
    [0.2, 0.2, 0.2, 1.0],
    [0.5, 0.22, 0.06, 1.0],
    [0.016, 0.014, 0.012, 1.0],
    [0.014, 0.014, 0.02, 1.0],
    [0.72, 0.7, 0.66, 1.0],
];

impl Species {
    /// Every species.
    pub const ALL: &[Species] = &[
        Species::Gull,
        Species::Pelican,
        Species::Crow,
        Species::Hawk,
        Species::Dolphin,
        Species::Deer,
        Species::Coyote,
        Species::Rabbit,
        Species::GrayWhale,
        Species::SeaLion,
        Species::WhiteShark,
        Species::Raccoon,
        Species::Bobcat,
        Species::MountainLion,
        Species::Skunk,
        Species::Opossum,
        Species::Owl,
        Species::Vulture,
        Species::Parakeet,
        Species::Quail,
        Species::Cat,
        Species::HarbourSeal,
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
            Species::GrayWhale => "gray whale",
            Species::HarbourSeal => "harbour seal",
            Species::SeaLion => "sea lion",
            Species::WhiteShark => "young white shark",
            Species::Raccoon => "raccoon",
            Species::Bobcat => "bobcat",
            Species::MountainLion => "mountain lion",
            Species::Skunk => "skunk",
            Species::Opossum => "opossum",
            Species::Vulture => "turkey vulture",
            Species::Parakeet => "parakeet",
            Species::Quail => "quail",
            Species::Cat => "cat",
            Species::Owl => "owl",
        }
    }

    /// Where the species lives.
    pub fn habitat(self) -> Habitat {
        match self {
            Species::Gull => Habitat::Shore,
            Species::Pelican
            | Species::Dolphin
            | Species::GrayWhale
            | Species::SeaLion
            | Species::HarbourSeal
            | Species::WhiteShark => Habitat::Sea,
            Species::Crow
            | Species::Raccoon
            | Species::Skunk
            | Species::Opossum
            | Species::Parakeet
            | Species::Cat => Habitat::Town,
            Species::Hawk
            | Species::Deer
            | Species::Coyote
            | Species::Rabbit
            | Species::Bobcat
            | Species::MountainLion
            | Species::Owl
            | Species::Vulture
            | Species::Quail => Habitat::Hills,
        }
    }

    /// True for an animal that swims.
    pub fn swims(self) -> bool {
        matches!(
            self,
            Species::Dolphin
                | Species::GrayWhale
                | Species::SeaLion
                | Species::HarbourSeal
                | Species::WhiteShark
        )
    }

    /// True for an animal that goes on its feet. One that neither swims
    /// nor walks flies.
    pub fn walks(self) -> bool {
        matches!(
            self,
            Species::Deer
                | Species::Coyote
                | Species::Rabbit
                | Species::Raccoon
                | Species::Bobcat
                | Species::MountainLion
                | Species::Skunk
                | Species::Opossum
                | Species::Quail
                | Species::Cat
        )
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
            Species::Raccoon => 5.0,
            Species::Bobcat => 12.0,
            Species::MountainLion => 16.0,
            // It has no need to hurry.
            Species::Skunk => 2.6,
            Species::Opossum => 3.2,
            Species::Quail => 4.2,
            Species::Cat => 8.5,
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
            Species::HarbourSeal => 11.0,
            Species::SeaLion => 5.0,
            Species::WhiteShark => 7.0,
            Species::Raccoon => 5.0,
            Species::Bobcat => 26.0,
            Species::MountainLion => 45.0,
            // It lets people come nearer than is good for them.
            Species::Skunk => 1.6,
            Species::Opossum => 3.5,
            Species::Quail => 8.0,
            // Some let people come quite near.
            Species::Cat => 2.2,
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
            Species::GrayWhale => 20_000.0,
            Species::HarbourSeal => 80.0,
            Species::SeaLion => 90.0,
            Species::WhiteShark => 150.0,
            Species::Raccoon => 7.0,
            Species::Bobcat => 9.0,
            Species::MountainLion => 50.0,
            Species::Skunk => 3.0,
            Species::Opossum => 3.5,
            Species::Vulture => 1.8,
            Species::Parakeet => 0.12,
            Species::Quail => 0.18,
            Species::Cat => 4.3,
            Species::Owl => 1.4,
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
            Species::GrayWhale => (1, 2),
            Species::HarbourSeal => (1, 2),
            Species::SeaLion => (2, 5),
            Species::WhiteShark => (1, 1),
            Species::Raccoon => (1, 4),
            Species::Bobcat => (1, 1),
            Species::MountainLion => (1, 1),
            Species::Skunk | Species::Opossum | Species::Owl | Species::Cat => (1, 1),
            Species::Vulture => (1, 3),
            Species::Parakeet => (7, 14),
            Species::Quail => (5, 10),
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
            Species::GrayWhale => 2.0,
            Species::HarbourSeal => 1.5,
            Species::SeaLion => 2.2,
            Species::WhiteShark => 1.4,
            Species::Raccoon => 0.6,
            Species::Bobcat => 1.3,
            Species::MountainLion => 1.4,
            Species::Skunk => 0.5,
            Species::Opossum => 0.45,
            Species::Vulture => 9.5,
            Species::Parakeet => 13.0,
            Species::Quail => 0.5,
            Species::Cat => 0.7,
            Species::Owl => 6.0,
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
            Species::GrayWhale => (-7.0, -4.5),
            Species::HarbourSeal => (-2.2, -0.8),
            Species::SeaLion => (-2.5, -0.9),
            Species::WhiteShark => (-1.8, -1.0),
            Species::Deer
            | Species::Coyote
            | Species::Rabbit
            | Species::Raccoon
            | Species::Bobcat
            | Species::MountainLion
            | Species::Skunk
            | Species::Opossum
            | Species::Quail
            | Species::Cat => (0.0, 0.1),
            Species::Vulture => (35.0, 120.0),
            Species::Parakeet => (6.0, 18.0),
            Species::Owl => (5.0, 16.0),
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
            Species::GrayWhale => (5.0, 2.6, 12.5),
            Species::HarbourSeal => (0.95, 0.52, 1.65),
            Species::SeaLion => (1.5, 0.75, 2.1),
            Species::WhiteShark => (1.1, 0.8, 2.4),
            Species::Raccoon => (0.24, 0.34, 0.85),
            Species::Bobcat => (0.24, 0.6, 0.85),
            Species::MountainLion => (0.36, 0.95, 2.1),
            Species::Skunk => (0.2, 0.34, 0.68),
            Species::Opossum => (0.2, 0.27, 0.78),
            Species::Vulture => (1.75, 0.24, 0.7),
            Species::Parakeet => (0.42, 0.09, 0.3),
            Species::Quail => (0.12, 0.25, 0.26),
            Species::Cat => (0.12, 0.3, 0.55),
            Species::Owl => (1.2, 0.26, 0.52),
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
            Species::GrayWhale => [0.13, 0.14, 0.15, 1.0],
            Species::HarbourSeal => [0.3, 0.29, 0.26, 1.0],
            Species::SeaLion => [0.1, 0.06, 0.035, 1.0],
            Species::WhiteShark => [0.2, 0.22, 0.24, 1.0],
            Species::Raccoon => [0.16, 0.15, 0.14, 1.0],
            Species::Bobcat => [0.4, 0.27, 0.16, 1.0],
            Species::MountainLion => [0.42, 0.29, 0.17, 1.0],
            Species::Skunk => [0.02, 0.02, 0.022, 1.0],
            Species::Opossum => [0.4, 0.39, 0.37, 1.0],
            Species::Vulture => [0.03, 0.022, 0.018, 1.0],
            Species::Parakeet => [0.1, 0.36, 0.035, 1.0],
            Species::Quail => [0.17, 0.17, 0.18, 1.0],
            Species::Cat => [0.2, 0.15, 0.1, 1.0],
            Species::Owl => [0.2, 0.15, 0.1, 1.0],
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
            Species::GrayWhale => 320.0,
            Species::HarbourSeal => 45.0,
            Species::SeaLion => 90.0,
            Species::WhiteShark => 110.0,
            Species::Raccoon => 18.0,
            Species::Bobcat => 90.0,
            Species::MountainLion => 160.0,
            Species::Skunk => 20.0,
            Species::Opossum => 14.0,
            Species::Vulture => 240.0,
            Species::Parakeet => 170.0,
            Species::Quail => 24.0,
            Species::Cat => 16.0,
            Species::Owl => 110.0,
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
            // Under way by day and by night.
            Species::GrayWhale => 0.8,
            Species::HarbourSeal => 0.4 + 0.3 * day,
            Species::SeaLion => 0.45 + 0.4 * day,
            Species::WhiteShark => 0.3 + 0.5 * day,
            Species::Dolphin => 0.35 + 0.45 * (bump(8.0, 2.5) + bump(17.0, 2.5)).min(1.0),
            Species::Deer => (0.4 * day + 0.6 * (bump(6.5, 1.8) + bump(18.5, 1.8))).min(1.0),
            Species::Coyote => (0.2 + 0.6 * (bump(5.5, 2.0) + bump(20.0, 2.5))).min(1.0),
            // Out to feed at both ends of the day, and under a bush at noon.
            Species::Rabbit => (0.3 + 0.7 * (bump(7.0, 2.0) + bump(18.0, 2.2))).min(1.0),
            // Asleep up a tree or under a house all day.
            Species::Raccoon => 0.5 * (1.0 - day),
            Species::Skunk | Species::Opossum => 0.55 * (1.0 - day),
            Species::Owl => 0.8 * (1.0 - day),
            Species::Vulture => 0.8 * bump(13.0, 4.5),
            // Off to feed in the morning, and all together to roost before dark.
            Species::Parakeet => (0.5 * day + 0.5 * (bump(8.0, 1.5) + bump(17.0, 1.5))).min(1.0),
            Species::Quail => day * (0.4 + 0.6 * (bump(8.0, 2.0) + bump(17.0, 2.0)).min(1.0)),
            Species::Cat => 0.65 * day,
            Species::Bobcat => (0.15 + 0.6 * (bump(6.0, 2.0) + bump(19.5, 2.5))).min(1.0),
            // It keeps out of sight as long as it is light.
            Species::MountainLion => 0.05 + 0.75 * (1.0 - day),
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

    /// How many of the species there are on a day of the year, counted from the
    /// first of January, against its best time: 0 when it is far away, and 1 all
    /// year for one that stays. Gray whales pass on their way south from the
    /// middle of December and north again until May, and young white sharks come
    /// to the beaches with the warm water, from June to October.
    pub fn in_season(self, day_of_year: f64) -> f64 {
        let (comes, goes) = match self {
            Species::GrayWhale => (348.0, 135.0),
            Species::WhiteShark => (152.0, 300.0),
            _ => return 1.0,
        };
        let into = (day_of_year - comes).rem_euclid(YEAR_DAYS);
        let left = (goes - comes).rem_euclid(YEAR_DAYS) - into;
        (into.min(left) / COMES_DAYS).clamp(0.0, 1.0)
    }

    /// How deep the water must be for the species, in metres; 0 for one that
    /// does not swim.
    pub fn needs_depth_m(self) -> f64 {
        match self {
            Species::GrayWhale => 8.5,
            Species::Dolphin => 3.5,
            Species::HarbourSeal => 2.6,
            Species::SeaLion => 3.0,
            Species::WhiteShark => 2.0,
            _ => 0.0,
        }
    }

    /// How often one that swims comes up, in seconds, and how far above the
    /// water its underside is then, in metres: a dolphin rolls, a whale shows
    /// its back, a sea lion its head and a shark its fin.
    pub(crate) fn surfacing(self) -> (f64, f64) {
        match self {
            Species::GrayWhale => (26.0, -1.9),
            // It shows no more than its round head.
            Species::HarbourSeal => (13.0, -0.26),
            Species::SeaLion => (16.0, -0.35),
            Species::WhiteShark => (30.0, -0.66),
            _ => (9.0, 0.35),
        }
    }

    /// How it leaps out of the water now and then instead of only coming up to
    /// breathe; nothing for one that does not.
    pub(crate) fn leaps(self) -> Option<Leaps> {
        match self {
            Species::GrayWhale => Some(Leaps {
                chance: 0.1,
                again: 0.55,
                peak_m: 2.6,
                along_m_s: 3.0,
                up_rad: 1.05,
                down_rad: 0.1,
            }),
            Species::Dolphin => Some(Leaps {
                chance: 0.06,
                again: 0.35,
                peak_m: 1.9,
                along_m_s: 5.5,
                up_rad: 0.95,
                down_rad: 0.95,
            }),
            _ => None,
        }
    }

    /// In how many of the places it could live a species does, against the
    /// others that live there.
    pub fn commonness(self) -> usize {
        match self {
            Species::Pelican | Species::Dolphin => 3,
            Species::SeaLion => 2,
            // Only where a coyote, a raccoon, a hawk or a sea lion might have been.
            Species::Bobcat
            | Species::HarbourSeal
            | Species::MountainLion
            | Species::Skunk
            | Species::Opossum
            | Species::Owl
            | Species::Vulture
            | Species::Parakeet
            | Species::Quail
            | Species::Cat => 0,
            _ => 1,
        }
    }

    /// The species that is there instead in some of the places one could live, for a
    /// number drawn evenly from 0 to 1 for the place. There are few bobcats and hardly
    /// any mountain lions, and `rules` say how many skunks, opossums and owls.
    pub fn gives_way_to(self, drawn: f64, rules: &WildlifeRules) -> Option<Species> {
        match self {
            Species::Coyote if drawn < 0.3 => Some(Species::Bobcat),
            Species::Coyote if drawn > 0.95 => Some(Species::MountainLion),
            Species::Raccoon if drawn < rules.skunk_share => Some(Species::Skunk),
            Species::Raccoon if drawn >= 1.0 - rules.opossum_share => Some(Species::Opossum),
            Species::Hawk if drawn < rules.owl_share => Some(Species::Owl),
            Species::Hawk if drawn >= 1.0 - rules.vulture_share => Some(Species::Vulture),
            Species::Crow if drawn < rules.parakeet_share => Some(Species::Parakeet),
            Species::SeaLion if drawn < rules.seal_share => Some(Species::HarbourSeal),
            Species::Rabbit if drawn < rules.quail_share => Some(Species::Quail),
            _ => None,
        }
    }

    /// Whether it runs after animals of another species. What it is after gets away.
    pub fn hunts(self, other: Species) -> bool {
        matches!(self, Species::Coyote | Species::Bobcat)
            && matches!(other, Species::Rabbit | Species::Quail)
    }

    /// The species that is about by day where this one is about by night.
    pub fn by_day(self) -> Option<Species> {
        matches!(self, Species::Raccoon | Species::Skunk | Species::Opossum).then_some(Species::Cat)
    }

    /// The colour of one of the species for a number drawn evenly from 0 to 1 for it, as
    /// linear red, green, blue and alpha. No two cats need look alike.
    pub fn color_of_one(self, drawn: f64) -> [f32; 4] {
        if self != Species::Cat {
            return self.color();
        }
        let which = (drawn.clamp(0.0, 1.0) * CATS.len() as f64) as usize;
        CATS.get(which).copied().unwrap_or(self.color())
    }

    /// How near one of a group on foot lets another come, and how far from the middle of
    /// their group they go, in metres.
    pub(crate) fn keeps_apart_m(self) -> (f64, f64) {
        match self {
            Species::Quail => (0.45, 4.0),
            _ => (1.6, 14.0),
        }
    }

    /// How large the young that go with their mothers are, against her, on a day of the
    /// year, or nothing while there are none so small. Deer are born in early summer and have
    /// lost their spots by the middle of the autumn.
    pub fn young(self, day_of_year: f64) -> Option<f64> {
        let into = (day_of_year - FAWNS_DAYS.0) / (FAWNS_DAYS.1 - FAWNS_DAYS.0);
        let has_some = self == Species::Deer && (0.0..1.0).contains(&into);
        has_some.then_some(FAWN_SIZE.0 + (FAWN_SIZE.1 - FAWN_SIZE.0) * into)
    }

    /// True for a small animal that keeps to a patch of its own, so that
    /// there may be some wherever larger ones live too.
    pub fn is_underfoot(self) -> bool {
        matches!(
            self,
            Species::Rabbit
                | Species::Raccoon
                | Species::Skunk
                | Species::Opossum
                | Species::Quail
                | Species::Cat
        )
    }

    /// The species that live in a habitat.
    pub fn living_in(habitat: Habitat) -> impl Iterator<Item = Species> {
        Self::ALL
            .iter()
            .copied()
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
    fn raccoons_are_out_only_at_night() {
        assert_eq!(Species::Raccoon.presence(13.0, 0.0, 2.0), 0.0);
        assert!(Species::Raccoon.presence(1.0, 0.0, 2.0) > 0.4);
        // A bobcat is never picked by itself, only in a coyote's place.
        assert_eq!(Species::Bobcat.commonness(), 0);
        let rules = WildlifeRules::default();
        let there = |drawn: f64| Species::Coyote.gives_way_to(drawn, &rules);
        assert_eq!(there(0.1), Some(Species::Bobcat));
        assert_eq!(
            (there(0.5), there(0.99)),
            (None, Some(Species::MountainLion))
        );
        assert_eq!(Species::Deer.gives_way_to(0.1, &rules), None);
        for species in Species::ALL.iter().copied() {
            for drawn in [0.0, 0.99] {
                if let Some(other) = species.gives_way_to(drawn, &rules) {
                    assert_eq!(species.habitat(), other.habitat());
                }
            }
        }
    }

    #[test]
    fn some_places_have_a_skunk_an_opossum_or_an_owl_by_night() {
        let rules = WildlifeRules::default();
        let there = |species: Species, drawn: f64| species.gives_way_to(drawn, &rules);
        assert_eq!(there(Species::Raccoon, 0.1), Some(Species::Skunk));
        assert_eq!(there(Species::Raccoon, 0.5), None);
        assert_eq!(there(Species::Raccoon, 0.9), Some(Species::Opossum));
        assert_eq!(there(Species::Hawk, 0.1), Some(Species::Owl));
        for species in [Species::Skunk, Species::Opossum, Species::Owl] {
            assert_eq!(species.presence(13.0, 0.0, 2.0), 0.0, "{species:?}");
            assert!(species.presence(0.5, 0.0, 2.0) > 0.4, "{species:?}");
        }
        assert!(Species::Owl.flies() && !Species::Skunk.flies());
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
    fn whales_pass_in_winter_and_sharks_come_in_summer() {
        let (january, march, august) = (15.0, 75.0, 227.0);
        assert_eq!(Species::GrayWhale.in_season(january), 1.0);
        assert_eq!(Species::GrayWhale.in_season(march), 1.0);
        assert_eq!(Species::GrayWhale.in_season(august), 0.0);
        assert_eq!(Species::WhiteShark.in_season(august), 1.0);
        assert_eq!(Species::WhiteShark.in_season(january), 0.0);
        assert_eq!(Species::Dolphin.in_season(january), 1.0);
        // They come and go over days and not from one to the next.
        for day in 0..366 {
            let (now, next) = (f64::from(day), f64::from(day + 1));
            for species in Species::ALL.iter().copied() {
                let change = species.in_season(now) - species.in_season(next);
                assert!(change.abs() < 0.1, "{species:?} on day {day}");
            }
        }
    }

    #[test]
    fn swimmers_have_room_under_them_and_show_when_they_come_up() {
        for species in Species::ALL
            .iter()
            .copied()
            .filter(|species| species.swims())
        {
            let (low, _) = species.height_band_m();
            let (_, up_m) = species.surfacing();
            let height_m = species.size_m().1;
            assert!(species.needs_depth_m() > -low, "{species:?} is aground");
            assert!((0.05..1.0).contains(&(up_m + height_m)), "{species:?}");
        }
    }

    #[test]
    fn every_habitat_has_someone_living_in_it() {
        for habitat in [Habitat::Sea, Habitat::Shore, Habitat::Town, Habitat::Hills] {
            assert!(Species::living_in(habitat).count() >= 1, "{habitat:?}");
        }
        for species in Species::ALL.iter().copied() {
            let (low, high) = species.height_band_m();
            assert!(low < high);
            let (few, many) = species.group_size();
            assert!(few >= 1 && few <= many);
            assert_eq!(species.swims(), high < 0.0);
        }
    }
    #[test]
    fn cats_are_about_by_day_where_others_are_by_night() {
        for night in [Species::Raccoon, Species::Skunk, Species::Opossum] {
            assert_eq!(night.by_day(), Some(Species::Cat));
        }
        assert_eq!(Species::Crow.by_day(), None);
        assert!(Species::Cat.presence(13.0, 0.0, 2.0) > 0.5);
        assert_eq!(Species::Cat.presence(1.0, 0.0, 2.0), 0.0);
        let coats = [0.0, 0.2, 0.4, 0.6, 0.8, 1.0].map(|drawn| Species::Cat.color_of_one(drawn));
        for (index, coat) in coats.iter().enumerate().take(5) {
            assert!(!coats[index + 1..5].contains(coat));
        }
        let crow = Species::Crow;
        assert_eq!(crow.color_of_one(0.7), crow.color());
    }

    #[test]
    fn there_are_fawns_in_summer_and_they_grow() {
        assert_eq!(Species::Deer.young(20.0), None);
        assert_eq!(Species::Rabbit.young(200.0), None);
        let (june, september) = (Species::Deer.young(165.0), Species::Deer.young(260.0));
        assert!(june.is_some_and(|june| september.is_some_and(|later| later > june)));
    }
}
