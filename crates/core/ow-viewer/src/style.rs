//! The kinds of map, and the colour of the ground in each.

/// The colour of a point, as a picture has it: red, green and blue.
type Color = [f64; 3];

/// Land and sea on the street map.
const PAPER: Color = [242.0, 238.0, 228.0];
const PAPER_HIGH: Color = [214.0, 222.0, 196.0];
const PAPER_SEA: Color = [158.0, 200.0, 224.0];
/// How high ground is, in metres, that has the second of these.
const PAPER_HIGH_FROM_M: f64 = 400.0;
/// The land of the terrain map by its height in metres.
const HEIGHTS: [(f64, Color); 8] = [
    (0.0, [150.0, 190.0, 142.0]),
    (60.0, [180.0, 205.0, 150.0]),
    (200.0, [220.0, 218.0, 164.0]),
    (500.0, [226.0, 196.0, 138.0]),
    (1_000.0, [206.0, 160.0, 112.0]),
    (2_000.0, [174.0, 128.0, 100.0]),
    (3_500.0, [196.0, 182.0, 176.0]),
    (5_000.0, [250.0, 250.0, 252.0]),
];
/// Its sea by its depth in metres.
const DEPTHS: [(f64, Color); 5] = [
    (0.0, [178.0, 214.0, 230.0]),
    (50.0, [148.0, 194.0, 222.0]),
    (1_000.0, [104.0, 160.0, 204.0]),
    (4_000.0, [66.0, 118.0, 176.0]),
    (8_000.0, [38.0, 78.0, 140.0]),
];
/// Where the light comes from that shades slopes: the north-west and above, as
/// map-makers draw it. East, north and up.
const LIGHT: [f64; 3] = [-0.5, 0.5, 0.707];
/// How dark and how bright a slope may be, against level ground.
const SHADE_LEAST: f64 = 0.5;
const SHADE_MOST: f64 = 1.16;
/// How much of the shading the street map has, and the sea floor.
const PAPER_SHADE: f64 = 0.45;
const SEA_SHADE: f64 = 0.3;
/// Slopes are steepened by the width of a point divided by this many metres, to
/// this power, so that mountains are seen on a map of a continent.
const STEEPER_FROM_M: f64 = 60.0;
const STEEPER_POWER: f64 = 0.75;
/// The distances there may be between two contour lines, in metres, and how many
/// points of a picture a moderate slope has to have between them.
const CONTOURS_M: [f64; 6] = [10.0, 20.0, 50.0, 100.0, 200.0, 500.0];
const POINTS_BETWEEN: f64 = 10.0;
const MODERATE_SLOPE: f64 = 0.5;
/// Points wider than this, in metres, have no contour lines.
const CONTOURS_TO_M: f64 = 40.0;
/// How dark a contour line is, and every fifth.
const CONTOUR: f64 = 0.84;
const FIFTH: f64 = 0.64;

/// A kind of map.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MapStyle {
    /// The ground as it is seen from above.
    #[default]
    Satellite,
    /// Pale land that streets and names stand out from.
    Street,
    /// Colours for heights and depths, slopes in shade, and contour lines.
    Terrain,
}

/// The ground at one point of a picture.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GroundShape {
    /// Its height above the sea, in metres. Negative under the sea.
    pub height_m: f64,
    /// The heights of the next points to the east and the north, in metres.
    pub east_m: f64,
    /// See [`GroundShape::east_m`].
    pub north_m: f64,
    /// How far off those points are, in metres.
    pub point_m: f64,
}

fn mix(a: Color, b: Color, share: f64) -> Color {
    let share = share.clamp(0.0, 1.0);
    [0, 1, 2].map(|at: usize| {
        let (from, to) = (
            a.get(at).copied().unwrap_or(0.0),
            b.get(at).copied().unwrap_or(0.0),
        );
        from + (to - from) * share
    })
}

fn ramp(stops: &[(f64, Color)], value: f64) -> Color {
    let mut before = stops.first().copied().unwrap_or((0.0, [0.0; 3]));
    for stop in stops {
        if value <= stop.0 {
            let span = (stop.0 - before.0).max(f64::EPSILON);
            return mix(before.1, stop.1, (value - before.0) / span);
        }
        before = *stop;
    }
    before.1
}

impl GroundShape {
    /// How bright the slope is against level ground.
    fn shade(&self) -> f64 {
        let steeper = (self.point_m / STEEPER_FROM_M).max(1.0).powf(STEEPER_POWER) / self.point_m;
        let east = (self.east_m - self.height_m) * steeper;
        let north = (self.north_m - self.height_m) * steeper;
        let [from_east, from_north, from_above] = LIGHT;
        let lit = (from_above - east * from_east - north * from_north)
            / (east * east + north * north + 1.0).sqrt();
        (lit / from_above).clamp(SHADE_LEAST, SHADE_MOST)
    }

    /// How dark a contour line makes this point; 1 where there is none.
    fn contour(&self) -> f64 {
        if self.point_m > CONTOURS_TO_M || self.height_m <= 0.0 {
            return 1.0;
        }
        let wanted = self.point_m * MODERATE_SLOPE * POINTS_BETWEEN;
        let apart = CONTOURS_M
            .into_iter()
            .find(|apart| *apart >= wanted)
            .unwrap_or(500.0);
        let crossed = |apart: f64| {
            let step = |height_m: f64| (height_m / apart).floor();
            step(self.height_m) != step(self.east_m) || step(self.height_m) != step(self.north_m)
        };
        if crossed(apart * 5.0) {
            FIFTH
        } else if crossed(apart) {
            CONTOUR
        } else {
            1.0
        }
    }
}

impl MapStyle {
    /// The kinds of map, in the order they are gone through.
    pub const ALL: [Self; 3] = [Self::Satellite, Self::Street, Self::Terrain];

    /// The next kind of map, and after the last the first again.
    pub fn next(self) -> Self {
        match self {
            Self::Satellite => Self::Street,
            Self::Street => Self::Terrain,
            Self::Terrain => Self::Satellite,
        }
    }

    /// What it is called.
    pub fn name(self) -> &'static str {
        match self {
            Self::Satellite => "satellite",
            Self::Street => "street",
            Self::Terrain => "terrain",
        }
    }

    /// The map with a name.
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|style| style.name() == name)
    }

    /// The colour of the ground on this map as red, green and blue in the sRGB
    /// curve. `None` for the map that shows the ground as it is seen.
    pub fn color(self, ground: &GroundShape) -> Option<[u8; 3]> {
        let is_sea = ground.height_m <= 0.0;
        let shaded = |of: f64| 1.0 + (ground.shade() - 1.0) * of;
        let (color, light) = match self {
            Self::Satellite => return None,
            Self::Street if is_sea => (PAPER_SEA, 1.0),
            Self::Street => (
                mix(PAPER, PAPER_HIGH, ground.height_m / PAPER_HIGH_FROM_M),
                shaded(PAPER_SHADE),
            ),
            Self::Terrain if is_sea => (ramp(&DEPTHS, -ground.height_m), shaded(SEA_SHADE)),
            Self::Terrain => (
                ramp(&HEIGHTS, ground.height_m),
                shaded(1.0) * ground.contour(),
            ),
        };
        Some(color.map(|channel| (channel * light).round().clamp(0.0, 255.0) as u8))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ground(height_m: f64, east_m: f64, north_m: f64, point_m: f64) -> GroundShape {
        GroundShape {
            height_m,
            east_m,
            north_m,
            point_m,
        }
    }

    fn bright(style: MapStyle, ground: &GroundShape) -> u32 {
        style
            .color(ground)
            .unwrap()
            .into_iter()
            .map(u32::from)
            .sum()
    }

    #[test]
    fn every_map_comes_round_again_and_is_known_by_its_name() {
        let mut style = MapStyle::default();
        for _ in 0..MapStyle::ALL.len() {
            assert_eq!(MapStyle::named(style.name()), Some(style));
            style = style.next();
        }
        assert_eq!(style, MapStyle::Satellite);
        assert!(MapStyle::named("treasure").is_none());
    }

    #[test]
    fn only_drawn_maps_colour_the_ground_and_their_sea_is_blue() {
        let sea = ground(-20.0, -20.0, -20.0, 30.0);
        assert!(MapStyle::Satellite.color(&sea).is_none());
        for style in [MapStyle::Street, MapStyle::Terrain] {
            let [red, _, blue] = style.color(&sea).unwrap();
            assert!(blue > red);
        }
        let deep = ground(-4_000.0, -4_000.0, -4_000.0, 30.0);
        assert!(bright(MapStyle::Terrain, &deep) < bright(MapStyle::Terrain, &sea));
    }

    #[test]
    fn slopes_away_from_the_light_are_in_shade() {
        // Ground that rises to the east faces west, where the light is.
        let lit = ground(103.0, 105.0, 103.0, 10.0);
        let dark = ground(103.0, 101.0, 103.0, 10.0);
        for style in [MapStyle::Street, MapStyle::Terrain] {
            assert!(bright(style, &lit) > bright(style, &dark));
        }
    }

    #[test]
    fn contour_lines_run_where_a_height_is_crossed_and_every_fifth_is_darker() {
        let point_m = 2.4;
        let none = ground(43.0, 44.0, 43.0, point_m);
        let line = ground(39.5, 40.5, 39.5, point_m);
        let fifth = ground(99.5, 100.5, 99.5, point_m);
        assert_eq!(none.contour(), 1.0);
        assert!(line.contour() < 1.0 && fifth.contour() < line.contour());
        // From far away there would be nothing but lines.
        assert_eq!(ground(99.5, 100.5, 99.5, 300.0).contour(), 1.0);
    }
}
