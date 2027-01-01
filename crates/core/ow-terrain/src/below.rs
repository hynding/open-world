//! What lies under the surface: which soil, how deep it is, and the rock below it.
//!
//! A geologic map says of every place what was laid down there. From that, from how steep the
//! ground is and from how hollow it lies follows what a spade meets on its way down. The same
//! place has the same ground below it for everybody, for nothing is drawn by lot.

use ow_geo::GeoRect;
use ow_math::{SeededRng, lerp, smoothstep};

/// What a geologic map has at a place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Formation {
    /// Nothing is known of it.
    #[default]
    Unmapped,
    /// The sand of beaches and dunes, and of the shallow sea floor.
    Sand,
    /// What people have heaped up.
    Fill,
    /// What streams have laid down lately: silt, sand and gravel.
    YoungAlluvium,
    /// Old fans of streams, weathered to a red, clayey soil.
    OldFan,
    /// Old sea floor that was lifted out of the sea: soil over sand.
    Terrace,
    /// What has come down in a landslide.
    SlideDebris,
    /// Sandstone.
    Sandstone,
    /// Pebbles and boulders set in sandstone.
    Conglomerate,
    /// Mudstone, siltstone and shale.
    Mudstone,
    /// Slate and phyllite.
    Slate,
    /// Basalt and what else came from volcanoes.
    Volcanic,
    /// Granite and its kin.
    Granite,
    /// Limestone.
    Limestone,
}

/// Loose ground.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Soil {
    /// Sand.
    Sand,
    /// Dark, crumbling earth.
    Loam,
    /// Heavy, sticky clay.
    Clay,
    /// Stones in earth.
    Rubble,
}

/// Rock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rock {
    /// Sandstone.
    Sandstone,
    /// Conglomerate.
    Conglomerate,
    /// Mudstone and shale, which a machine breaks up.
    Mudstone,
    /// Slate.
    Slate,
    /// Basalt.
    Basalt,
    /// Granite.
    Granite,
    /// Limestone.
    Limestone,
}

/// What is met at some depth.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    /// Loose ground.
    Soil(Soil),
    /// Rock.
    Rock(Rock),
}

/// The ground below one place, from the surface down.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Below {
    /// What was mapped there.
    pub formation: Formation,
    /// The soil at the surface.
    pub top: Soil,
    /// How deep it reaches, in metres.
    pub top_m: f64,
    /// The soil under that, down to the rock.
    pub under: Soil,
    /// The rock, and how deep under the surface it begins in metres, if it is within reach.
    pub rock: Option<(Rock, f64)>,
}

/// Loose ground is this deep at the least where a map has nothing but loose ground, in
/// metres: deeper than anybody digs.
const DEEP_M: f64 = 6.0;
/// The soil over rock on level ground is as deep as [`Formation::mantle_m`] says times the
/// first, and gets less by the second for each metre that the ground rises for each metre.
const MANTLE: (f64, f64) = (1.4, 1.35);
/// How much of it there is from place to place, as the least and the most, both as shares.
const MANTLE_VARIES: (f64, f64) = (0.55, 1.45);
/// How much deeper soil has gathered for each metre that a place lies below what is round it,
/// and how much at the most, in metres.
const GATHERS: f64 = 0.35;
const GATHERS_MOST_M: f64 = 1.6;
/// Soil thinner than this is no soil: the rock is bare, in metres.
const BARE_M: f64 = 0.04;
/// How much of the soil over rock is dark earth.
const DARK_SHARE: f64 = 0.45;
/// How far apart the numbers are drawn that soil varies by, in radians of latitude: 14 m.
const VARIES_RAD: f64 = 14.0 / 6_371_009.0;
/// How far the edge between two formations wanders from the squares a map was read in, in
/// squares.
const WANDERS: f64 = 0.9;
/// Mixed into them.
const SALT: u64 = 0x736f_696c;

impl Formation {
    /// Every formation, in the order of their numbers in tiles.
    pub const ALL: [Self; 14] = [
        Self::Unmapped,
        Self::Sand,
        Self::Fill,
        Self::YoungAlluvium,
        Self::OldFan,
        Self::Terrace,
        Self::SlideDebris,
        Self::Sandstone,
        Self::Conglomerate,
        Self::Mudstone,
        Self::Slate,
        Self::Volcanic,
        Self::Granite,
        Self::Limestone,
    ];

    /// The number it has in tiles.
    pub fn number(self) -> u8 {
        let found = Self::ALL.iter().position(|one| *one == self);
        found.unwrap_or(0) as u8
    }

    /// The formation with a number, if there is one.
    pub fn from_number(number: u8) -> Option<Self> {
        Self::ALL.get(usize::from(number)).copied()
    }

    /// The rock that it is, unless it is loose ground.
    pub fn rock(self) -> Option<Rock> {
        Some(match self {
            Self::Sandstone => Rock::Sandstone,
            Self::Conglomerate => Rock::Conglomerate,
            Self::Mudstone => Rock::Mudstone,
            Self::Slate => Rock::Slate,
            Self::Volcanic => Rock::Basalt,
            Self::Granite => Rock::Granite,
            Self::Limestone => Rock::Limestone,
            _ => return None,
        })
    }

    /// How easily a steep bank of it comes down after rain, against others: 1 is as easily as
    /// one of which nothing is known.
    pub fn slides(self) -> f64 {
        match self {
            Self::SlideDebris => 2.5,
            Self::Fill => 2.0,
            Self::Mudstone => 1.8,
            Self::OldFan | Self::Terrace => 1.5,
            Self::YoungAlluvium | Self::Sand => 1.2,
            Self::Unmapped => 1.0,
            Self::Slate => 0.9,
            Self::Sandstone | Self::Conglomerate => 0.6,
            Self::Volcanic | Self::Limestone => 0.5,
            Self::Granite => 0.3,
        }
    }

    /// How deep the soil over the rock is on a gentle slope, in metres.
    fn mantle_m(self) -> f64 {
        match self {
            Self::Mudstone => 0.75,
            Self::Volcanic | Self::Granite => 0.55,
            Self::Slate => 0.4,
            _ => 0.45,
        }
    }

    /// The soils of it, the upper first, and how deep the upper reaches in metres. Over rock
    /// that is worked out from how deep both are.
    fn soils(self) -> (Soil, f64, Soil) {
        match self {
            Self::Sand => (Soil::Sand, 0.5, Soil::Sand),
            Self::Fill => (Soil::Loam, 0.25, Soil::Rubble),
            Self::YoungAlluvium => (Soil::Loam, 0.7, Soil::Sand),
            Self::OldFan => (Soil::Loam, 0.24, Soil::Clay),
            Self::Terrace => (Soil::Loam, 0.3, Soil::Sand),
            Self::SlideDebris => (Soil::Loam, 0.15, Soil::Rubble),
            Self::Mudstone | Self::Volcanic => (Soil::Loam, 0.0, Soil::Clay),
            Self::Unmapped => (Soil::Loam, DEEP_M, Soil::Loam),
            _ => (Soil::Loam, 0.0, Soil::Rubble),
        }
    }
}

impl Soil {
    /// A word for it, such as "clay".
    pub fn word(self) -> &'static str {
        match self {
            Self::Sand => "sand",
            Self::Loam => "earth",
            Self::Clay => "clay",
            Self::Rubble => "stony earth",
        }
    }
}

impl Rock {
    /// Every rock.
    pub const ALL: [Self; 7] = [
        Self::Sandstone,
        Self::Conglomerate,
        Self::Mudstone,
        Self::Slate,
        Self::Basalt,
        Self::Granite,
        Self::Limestone,
    ];

    /// A word for it, such as "slate".
    pub fn word(self) -> &'static str {
        match self {
            Self::Sandstone => "sandstone",
            Self::Conglomerate => "conglomerate",
            Self::Mudstone => "mudstone",
            Self::Slate => "slate",
            Self::Basalt => "basalt",
            Self::Granite => "granite",
            Self::Limestone => "limestone",
        }
    }

    /// Whether the bucket of a machine breaks it up.
    pub fn is_soft(self) -> bool {
        self == Self::Mudstone
    }

    /// Whether it was mud, sand or shells on the floor of a sea, and may hold what lived there.
    pub fn has_fossils(self) -> bool {
        matches!(self, Self::Sandstone | Self::Mudstone | Self::Limestone)
    }
}

/// How the surface lies at a place.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Lie {
    /// How much it rises, in metres for each metre along.
    pub rises: f64,
    /// How far it lies below what is round it, in metres; below zero on a ridge.
    pub hollow_m: f64,
}

impl Below {
    /// The ground below a place where `formation` was mapped and the surface lies as `lie`
    /// says. `varies`, from 0 to 1, is by how much there is more or less soil over rock.
    pub fn new(formation: Formation, lie: Lie, varies: f64) -> Self {
        let (top, top_m, under) = formation.soils();
        let Some(rock) = formation.rock() else {
            return Self {
                formation,
                top,
                top_m: top_m * lerp(0.8, 1.2, varies.clamp(0.0, 1.0)),
                under,
                rock: None,
            };
        };
        let (level, by_slope) = MANTLE;
        let lies_m = formation.mantle_m() * (level - by_slope * lie.rises.max(0.0)).max(0.0);
        let (least, most) = MANTLE_VARIES;
        let gathered_m = (lie.hollow_m * GATHERS).clamp(0.0, GATHERS_MOST_M);
        let deep_m = lies_m * lerp(least, most, varies.clamp(0.0, 1.0)) + gathered_m;
        let deep_m = if deep_m < BARE_M { 0.0 } else { deep_m };
        Self {
            formation,
            top,
            top_m: deep_m * DARK_SHARE,
            under,
            rock: Some((rock, deep_m)),
        }
    }

    /// Sand as far down as anybody digs, as on a beach.
    pub fn sand() -> Self {
        Self::new(Formation::Sand, Lie::default(), 0.5)
    }

    /// How deep the soil is, in metres.
    pub fn soil_m(&self) -> f64 {
        self.rock.map_or(DEEP_M, |(_, deep_m)| deep_m)
    }

    /// Whether it is heavy ground under the top, which holds water.
    pub fn is_clay(&self) -> bool {
        self.under == Soil::Clay
    }

    /// What is met on the way down, in words, such as "0.2 m of earth, clay, slate from 0.6 m".
    pub fn tell(&self) -> String {
        let top = self.top.word();
        let soil = if self.soil_m() < BARE_M {
            String::new()
        } else if self.under == self.top {
            format!("{top}, ")
        } else {
            format!("{:.1} m of {top}, {}, ", self.top_m, self.under.word())
        };
        match self.rock {
            Some((rock, from_m)) => format!("{soil}{} from {from_m:.1} m", rock.word()),
            None => soil.trim_end_matches(", ").to_owned(),
        }
    }

    /// What is met `deep_m` metres down.
    pub fn at(&self, deep_m: f64) -> Layer {
        match self.rock {
            Some((rock, from_m)) if deep_m >= from_m => Layer::Rock(rock),
            _ if deep_m < self.top_m => Layer::Soil(self.top),
            _ => Layer::Soil(self.under),
        }
    }
}

/// What a geologic map has over some ground, at the middles of equal squares.
#[derive(Debug, Clone, PartialEq)]
pub struct Formations {
    bounds: GeoRect,
    /// Row by row from the south-west.
    squares: Vec<Formation>,
}

impl Formations {
    /// The formations over `bounds`, row by row from the south-west, as many rows as columns.
    pub fn new(bounds: GeoRect, squares: Vec<Formation>) -> Self {
        Self { bounds, squares }
    }

    /// The ground they are of.
    pub fn bounds(&self) -> &GeoRect {
        &self.bounds
    }

    /// What is mapped at a place, given in radians, and by how much there is more or less soil
    /// there, from 0 to 1, or `None` where nothing is.
    pub fn at(&self, latitude_rad: f64, longitude_rad: f64) -> Option<(Formation, f64)> {
        formation_in(&self.squares, &self.bounds, (latitude_rad, longitude_rad))
    }
}

/// What `squares` have at a place inside `bounds`, as for [`Formations::at`].
pub(crate) fn formation_in(
    squares: &[Formation],
    bounds: &GeoRect,
    (latitude_rad, longitude_rad): (f64, f64),
) -> Option<(Formation, f64)> {
    let side = squares.len().isqrt();
    if side == 0 {
        return None;
    }
    // The squares do not show as squares: their edges wander.
    let varies = varies_at(latitude_rad, longitude_rad);
    let wander = (varies - 0.5) * WANDERS;
    let of = |share: f64, by: f64| {
        let square = (share * side as f64 + by).max(0.0) as usize;
        square.min(side - 1)
    };
    let row = of(
        (latitude_rad - bounds.south_rad) / bounds.height_rad(),
        -wander,
    );
    let column = of(
        (longitude_rad - bounds.west_rad) / bounds.width_rad(),
        wander,
    );
    let formation = *squares.get(row * side + column)?;
    (formation != Formation::Unmapped).then_some((formation, varies))
}

/// By how much soil is deeper or thinner at a place, given in radians, from 0 to 1.
fn varies_at(latitude_rad: f64, longitude_rad: f64) -> f64 {
    let (x, y) = (longitude_rad / VARIES_RAD, latitude_rad / VARIES_RAD);
    let corner = |dx: f64, dy: f64| {
        SeededRng::new(SALT)
            .fork((x.floor() + dx) as i64 as u64)
            .fork((y.floor() + dy) as i64 as u64)
            .next_f64()
    };
    let (u, v) = (
        smoothstep(0.0, 1.0, x - x.floor()),
        smoothstep(0.0, 1.0, y - y.floor()),
    );
    lerp(
        lerp(corner(0.0, 0.0), corner(1.0, 0.0), u),
        lerp(corner(0.0, 1.0), corner(1.0, 1.0), u),
        v,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lie(rises: f64, hollow_m: f64) -> Lie {
        Lie { rises, hollow_m }
    }

    #[test]
    fn numbers_and_formations_go_both_ways() {
        for formation in Formation::ALL {
            assert_eq!(Formation::from_number(formation.number()), Some(formation));
            assert!(formation.slides() > 0.0);
        }
        assert_eq!(Formation::from_number(14), None);
        assert_eq!(Formation::default().number(), 0);
    }

    #[test]
    fn soil_over_rock_is_thin_on_steep_ground_and_deep_in_hollows() {
        let deep =
            |rises, hollow_m| Below::new(Formation::Sandstone, lie(rises, hollow_m), 0.5).soil_m();
        assert!(deep(0.1, 0.0) > 2.0 * deep(0.8, 0.0));
        assert!(deep(0.4, 2.0) > deep(0.4, 0.0) + 0.6);
        assert_eq!(deep(0.4, -5.0), deep(0.4, 0.0));
        // A cliff is bare.
        assert_eq!(deep(1.5, 0.0), 0.0);
        let bare = Below::new(Formation::Slate, lie(2.0, 0.0), 1.0);
        assert_eq!(bare.at(0.0), Layer::Rock(Rock::Slate));
    }

    #[test]
    fn a_spade_meets_dark_earth_then_clay_then_rock() {
        let below = Below::new(Formation::Mudstone, lie(0.2, 0.0), 0.5);
        let (rock, from_m) = below.rock.unwrap();
        assert_eq!(rock, Rock::Mudstone);
        assert_eq!(below.at(0.0), Layer::Soil(Soil::Loam));
        assert_eq!(below.at(from_m - 0.01), Layer::Soil(Soil::Clay));
        assert_eq!(below.at(from_m), Layer::Rock(rock));
        assert_eq!(below.tell(), "0.4 m of earth, clay, mudstone from 0.8 m");
        assert_eq!(Below::sand().tell(), "sand");
    }

    #[test]
    fn loose_ground_has_no_rock_within_reach() {
        for formation in Formation::ALL {
            if formation.rock().is_none() {
                let below = Below::new(formation, lie(0.9, 0.0), 0.0);
                assert!(below.rock.is_none() && below.soil_m() > 3.0);
            }
        }
        assert_eq!(Below::sand().at(0.1), Layer::Soil(Soil::Sand));
        assert_eq!(Below::sand().at(2.0), Layer::Soil(Soil::Sand));
    }

    #[test]
    fn soil_varies_slowly_from_place_to_place() {
        let at = |metres: f64| varies_at(0.594, -2.068 + metres / 6_371_009.0);
        let (mut least, mut most) = (1.0_f64, 0.0_f64);
        for metres in 0..600 {
            let here = at(f64::from(metres));
            assert!((here - at(f64::from(metres) + 0.5)).abs() < 0.12);
            (least, most) = (least.min(here), most.max(here));
        }
        assert!(least < 0.25 && most > 0.75, "{least} to {most}");
    }
}
