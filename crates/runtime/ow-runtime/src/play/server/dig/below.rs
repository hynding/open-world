//! What lies below a place, as digging, planting and landslides meet it.

use crate::play::server::PlayServer;
use ow_destruction::DigRules;
use ow_geo::Geodetic;
use ow_terrain::{Below, Formation, Layer, Lie, Rock, Soil};
use ow_vehicles::MachineRules;

/// Sand, dark earth, clay and earth full of stones, as linear red, green, blue and alpha.
const SAND: [f32; 4] = [0.6, 0.52, 0.36, 1.0];
const LOAM: [f32; 4] = [0.17, 0.11, 0.065, 1.0];
const CLAY: [f32; 4] = [0.27, 0.115, 0.055, 1.0];
const RUBBLE: [f32; 4] = [0.3, 0.235, 0.155, 1.0];
/// What a bank of which nothing is known looks like once it has come down: its earth, its mud
/// and its stones.
const UNKNOWN_BANK: [[f32; 4]; 3] = [
    [0.21, 0.13, 0.075, 1.0],
    [0.14, 0.085, 0.045, 1.0],
    [0.36, 0.3, 0.23, 1.0],
];
/// How much darker wet earth is than dry, as a share of its colour.
const WET: f32 = 0.6;

/// The colour of a soil.
pub(in crate::play::server) fn color_of(soil: Soil) -> [f32; 4] {
    match soil {
        Soil::Sand => SAND,
        Soil::Loam => LOAM,
        Soil::Clay => CLAY,
        Soil::Rubble => RUBBLE,
    }
}

/// The colour of a fresh face of rock.
pub(in crate::play::server) fn color_of_rock(rock: Rock) -> [f32; 4] {
    match rock {
        Rock::Sandstone => [0.5, 0.4, 0.26, 1.0],
        Rock::Conglomerate => [0.42, 0.35, 0.27, 1.0],
        Rock::Mudstone => [0.38, 0.33, 0.25, 1.0],
        Rock::Slate => [0.11, 0.12, 0.14, 1.0],
        Rock::Basalt => [0.13, 0.105, 0.095, 1.0],
        Rock::Granite => [0.45, 0.42, 0.4, 1.0],
        Rock::Limestone => [0.58, 0.56, 0.5, 1.0],
    }
}

/// The colour of a layer.
pub(in crate::play::server) fn color_at(layer: Layer) -> [f32; 4] {
    match layer {
        Layer::Soil(soil) => color_of(soil),
        Layer::Rock(rock) => color_of_rock(rock),
    }
}

/// What `a_l` litres of one colour and `b_l` of another look like together.
pub(super) fn mixed((a, a_l): ([f32; 4], f64), (b, b_l): ([f32; 4], f64)) -> [f32; 4] {
    let share = (b_l / (a_l + b_l).max(1e-9)).clamp(0.0, 1.0) as f32;
    [0, 1, 2, 3].map(|part: usize| {
        let of = |color: [f32; 4]| color.get(part).copied().unwrap_or(1.0);
        of(a) + (of(b) - of(a)) * share
    })
}

/// How long a spadeful of a soil takes, and how much stamina, against one of earth.
pub(super) fn effort(rules: &DigRules, soil: Soil) -> f64 {
    match soil {
        Soil::Sand => rules.sand_effort,
        Soil::Loam => 1.0,
        Soil::Clay => rules.clay_effort,
        Soil::Rubble => rules.stony_effort,
    }
    .max(0.0)
}

/// How full the bucket of a digger gets in a layer, from 0 to 1, or the rock that stops it.
pub(super) fn bucket_share(rules: &MachineRules, layer: Layer) -> Result<f64, Rock> {
    let share = match layer {
        Layer::Soil(Soil::Clay) => rules.clay_share,
        Layer::Soil(Soil::Rubble) => rules.stony_share,
        Layer::Soil(_) => 1.0,
        Layer::Rock(rock) if rock.is_soft() => rules.soft_rock_share,
        Layer::Rock(rock) => return Err(rock),
    };
    Ok(share.clamp(0.0, 1.0))
}

/// What a bank that comes down brings with it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::play::server) struct BankOf {
    /// How easily it comes down, against the easiest there is, 0 to 1.
    pub(in crate::play::server) gives: f64,
    /// How many stones it brings and how large they are, as shares of what the rules say.
    pub(in crate::play::server) stones: (f64, f64),
    /// The colours of its earth, its mud and its stones.
    pub(in crate::play::server) colors: [[f32; 4]; 3],
}

/// The most easily that any bank comes down, against one of which nothing is known.
pub(in crate::play::server) const GIVES_MOST: f64 = 2.5;

impl BankOf {
    /// What the ground below a bank brings.
    pub(in crate::play::server) fn of(below: &Below) -> Self {
        let gives = (below.formation.slides() / GIVES_MOST).clamp(0.0, 1.0);
        if below.formation == Formation::Unmapped {
            return Self {
                gives,
                stones: (1.0, 1.0),
                colors: UNKNOWN_BANK,
            };
        }
        let (stones, stone) = match below.formation.rock() {
            // It falls apart into small pieces.
            Some(rock) if rock.is_soft() => ((1.3, 0.7), color_of_rock(rock)),
            Some(rock @ Rock::Slate) => ((1.4, 0.85), color_of_rock(rock)),
            Some(rock) => ((1.2, 1.25), color_of_rock(rock)),
            None if below.under == Soil::Rubble => ((1.0, 0.9), RUBBLE),
            // Earth, with a cobble in it here and there.
            None => ((0.35, 0.5), RUBBLE),
        };
        let earth = mixed((color_of(below.top), 1.0), (color_of(below.under), 2.0));
        let [red, green, blue, alpha] = earth;
        Self {
            gives,
            stones,
            colors: [earth, [red * WET, green * WET, blue * WET, alpha], stone],
        }
    }
}

impl PlayServer {
    /// What lies below a place: what the map of the ground has there, sand by the sea, and
    /// earth all the way down where nothing is known.
    pub(in crate::play::server) fn ground_below(&self, at: Geodetic) -> Below {
        let mapped = self.ground.below(at.latitude_rad, at.longitude_rad);
        if mapped.is_none_or(|below| below.top != Soil::Sand) && self.is_sand(at) {
            return Below::sand();
        }
        mapped.unwrap_or_else(|| Below::new(Formation::Unmapped, Lie::default(), 0.5))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sand_is_dug_sooner_than_earth_and_clay_later() {
        let rules = DigRules::default();
        let of = |soil| effort(&rules, soil);
        assert!(of(Soil::Sand) < of(Soil::Loam) && of(Soil::Loam) < of(Soil::Rubble));
        assert!(of(Soil::Rubble) < of(Soil::Clay));
    }

    #[test]
    fn a_bucket_breaks_soft_rock_and_hard_rock_stops_it() {
        let rules = MachineRules::default();
        let full = bucket_share(&rules, Layer::Soil(Soil::Loam));
        assert_eq!(full, Ok(1.0));
        let broken = bucket_share(&rules, Layer::Rock(Rock::Mudstone));
        assert!(broken.is_ok_and(|share| share > 0.0 && share < 0.5));
        let stopped = bucket_share(&rules, Layer::Rock(Rock::Granite));
        assert_eq!(stopped, Err(Rock::Granite));
    }

    #[test]
    fn earth_mixes_by_how_much_there_is_of_each() {
        let all = mixed((SAND, 0.0), (CLAY, 10.0));
        assert!((all[1] - CLAY[1]).abs() < 1e-6);
        assert_eq!(mixed((SAND, 10.0), (CLAY, 0.0)), SAND);
        let half = mixed((SAND, 5.0), (CLAY, 5.0));
        assert!((half[0] - (SAND[0] + CLAY[0]) / 2.0).abs() < 1e-6);
    }

    #[test]
    fn every_bank_has_stones_and_gives_way_sooner_or_later() {
        for formation in Formation::ALL {
            let bank = BankOf::of(&Below::new(formation, Lie::default(), 0.5));
            assert!(bank.gives > 0.0 && bank.gives <= 1.0, "{formation:?}");
            assert!(bank.stones.0 > 0.0 && bank.stones.1 > 0.0);
        }
        let of = |formation| BankOf::of(&Below::new(formation, Lie::default(), 0.5));
        assert!(of(Formation::SlideDebris).gives > 3.0 * of(Formation::Sandstone).gives);
        assert!(of(Formation::Sandstone).stones.1 > of(Formation::OldFan).stones.1);
    }
}
