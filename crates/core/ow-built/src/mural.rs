//! Pictures painted on the side walls of low shops, as many streets by this sea
//! have them.
//!
//! The map knows none of them. Which wall has one and what it shows come from the tile, so that
//! everybody sees the same. All of the pictures are our own.

use crate::entrance::Streets;
use crate::lettering::letters;
use crate::mesh::{
    BuiltMesh, Hole, Site, breaches_of, is_reversed, linear, local_corners, variation,
};
use crate::paint::{PAINT_FROM_LEVEL, Plan};
use crate::style::Style;
use crate::tile::{Building, BuiltTile, Purpose, Roof};
use ow_math::polygon::{holds_point, signed_area_m2};
use ow_math::{SeededRng, hypot};
use std::cell::OnceCell;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// The least and the most a wall is long and high that has one, in metres.
const LONG_M: (f64, f64) = (8.0, 34.0);
const HIGH_M: (f64, f64) = (3.6, 13.0);
/// The share of the buildings with such a wall that have one.
const SHARE: f64 = 0.4;
/// How near a street must be to the middle of the wall, so that somebody sees it, and how far
/// ahead of it, so that it is not the front, in metres.
const STREET_WITHIN_M: f64 = 38.0;
const STREET_BEYOND_M: f64 = 9.0;
/// A wall that is turned away from the street further than this is a back: how far it goes
/// along with the way there, 1 for a front and -1 for a wall behind the building.
const TURNED_AWAY: f64 = -0.35;
/// Nothing is built before the wall for so many metres, looked at in these steps.
const OPEN_FOR_M: [f64; 3] = [1.0, 3.5, 6.5];
/// How far under the top of the wall and from its ends the paint stops, in metres.
const UNDER_TOP_M: f64 = 0.3;
const FROM_ENDS_M: f64 = 0.12;
/// How far before the wall the ground of the picture is, and each layer before the one under
/// it, in metres.
const BEFORE_M: f64 = 0.02;
const LAYER_M: f64 = 0.008;
/// Of a piece smaller than this nothing is seen, in square metres.
const LEAST_M2: f64 = 1e-6;
/// How bright paint is that has been in the sun for some years.
const FADED: f32 = 0.9;
/// How many corners stand for a circle.
const ROUND: usize = 32;

type Color = [u8; 3];

/// Where a mural is.
pub(crate) struct Mural {
    /// The number of its wall once the corners run counter-clockwise.
    pub(crate) wall: usize,
    /// The ends of the wall from the first corner of the building, left and right as seen from
    /// before it, and how long it is, in metres.
    ends: (Plan, Plan),
    long_m: f64,
}

/// What the walls of a tile's buildings look out on, for finding which of them have a mural. It
/// is worked out once, and only when a building could have one.
pub(crate) struct Murals<'a> {
    tile: &'a BuiltTile,
    streets: OnceCell<Option<Streets>>,
    outlines: OnceCell<Vec<Outline>>,
}

/// The corners of a building on the plan of a tile's [`Streets`], and the corners least and most
/// east and north of what holds them, in metres.
struct Outline {
    corners: Vec<Plan>,
    least: Plan,
    most: Plan,
}

/// How far out of what holds a building a place is before it is passed over, in metres. Any
/// length well over how finely a place is rounded does.
const CLEAR_OF_M: f64 = 1.0;

impl Outline {
    fn of(streets: &Streets, building: &Building) -> Self {
        let places = building.footprint.iter();
        let corners: Vec<Plan> = places.map(|corner| streets.plan(*corner)).collect();
        let (mut least, mut most) = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
        for at in &corners {
            least = (least.0.min(at.0), least.1.min(at.1));
            most = (most.0.max(at.0), most.1.max(at.1));
        }
        Self {
            corners,
            least,
            most,
        }
    }

    fn holds(&self, at: Plan) -> bool {
        let is_by =
            |at: f64, least: f64, most: f64| (least - CLEAR_OF_M..=most + CLEAR_OF_M).contains(&at);
        is_by(at.0, self.least.0, self.most.0)
            && is_by(at.1, self.least.1, self.most.1)
            && holds_point(&self.corners, at)
    }
}

impl<'a> Murals<'a> {
    pub(crate) fn of(tile: &'a BuiltTile) -> Self {
        Self {
            tile,
            streets: OnceCell::new(),
            outlines: OnceCell::new(),
        }
    }

    /// Whether no building of the tile stands at a place.
    fn is_open(&self, streets: &Streets, at: Plan) -> bool {
        let outlines = self.outlines.get_or_init(|| {
            let buildings = self.tile.buildings.iter();
            buildings
                .map(|building| Outline::of(streets, building))
                .collect()
        });
        !outlines.iter().any(|outline| outline.holds(at))
    }
}

/// The mural of a building of a tile, if it has one.
pub(crate) fn mural_on(murals: &Murals<'_>, index: usize) -> Option<Mural> {
    let tile = murals.tile;
    let building = tile.buildings.get(index)?;
    let first = *building.footprint.first()?;
    let height_m = f64::from(building.height_m);
    let is_wanted = tile.id.level >= PAINT_FROM_LEVEL
        && building.roof != Roof::Deck
        && building.purpose == Purpose::Other
        // Ribs stand out from the walls of those.
        && building.style != Style::Deco
        && (HIGH_M.0..HIGH_M.1).contains(&height_m)
        && drawn(building) < SHARE;
    if !is_wanted {
        return None;
    }
    let site = Site::at(first, f64::from(building.base_m));
    let mut corners = local_corners(building, &site);
    let reversed = is_reversed(building, &site);
    if reversed {
        corners.reverse();
    }
    let count = corners.len();
    let doors: Vec<usize> = tile
        .places
        .iter()
        .filter(|place| place.building as usize == index && place.is_shop())
        .map(|place| {
            let edge = usize::from(place.edge) % count;
            if reversed {
                (2 * count - 2 - edge) % count
            } else {
                edge
            }
        })
        .collect();
    // All others have a door or a garage of their own somewhere.
    if doors.is_empty() {
        return None;
    }
    let streets = murals.streets.get_or_init(|| Streets::of(tile)).as_ref()?;
    let offset = streets.plan(first);
    let walls = corners.iter().zip(corners.iter().cycle().skip(1));
    walls
        .enumerate()
        .filter_map(|(wall, (from, to))| {
            let way = (to.0 - from.0, to.1 - from.1);
            let long_m = hypot(way.0, way.1);
            if !(LONG_M.0..LONG_M.1).contains(&long_m)
                || doors.contains(&wall)
                || building.is_cut(wall)
            {
                return None;
            }
            let out = (way.1 / long_m, -way.0 / long_m);
            let at = |share: f64, out_m: f64| {
                (
                    offset.0 + from.0 + way.0 * share + out.0 * out_m,
                    offset.1 + from.1 + way.1 * share + out.1 * out_m,
                )
            };
            let ahead_m = streets.ahead(at(0.5, 0.0), out, false);
            let is_front = ahead_m.is_some_and(|(ahead_m, ..)| ahead_m < STREET_BEYOND_M);
            let is_seen = streets.nearest(at(0.5, 2.0)).is_some_and(|to| {
                let away_m = hypot(to.0, to.1);
                let turned = (to.0 * out.0 + to.1 * out.1) / away_m.max(1e-6);
                away_m < STREET_WITHIN_M && turned > TURNED_AWAY
            });
            let has_room = || {
                OPEN_FOR_M.iter().all(|out_m| {
                    [0.1, 0.5, 0.9]
                        .iter()
                        .all(|share| murals.is_open(streets, at(*share, *out_m)))
                })
            };
            (!is_front && is_seen && has_room()).then_some(Mural {
                wall,
                ends: (*from, *to),
                long_m,
            })
        })
        .max_by(|a, b| a.long_m.total_cmp(&b.long_m))
}

/// A number from 0 to 1 of a building's own.
fn drawn(building: &Building) -> f64 {
    let first = building.footprint.first();
    first.map_or(1.0, |first| {
        (f64::from(variation(*first)) * 4_099.0).fract()
    })
}

/// Adds the murals of a tile, but for where a wall is knocked in, which `lost_walls` says.
pub(crate) fn add_murals(mesh: &mut BuiltMesh, tile: &BuiltTile, lost_walls: &dyn Fn(u32) -> u64) {
    let murals = Murals::of(tile);
    for (index, building) in tile.buildings.iter().enumerate() {
        let Some((mural, first)) = mural_on(&murals, index).zip(building.footprint.first()) else {
            continue;
        };
        let site = Site::at(*first, f64::from(building.base_m));
        let height_m = f64::from(building.height_m);
        let stored = local_corners(building, &site);
        let holes = breaches_of(&stored, height_m, lost_walls(index as u32))
            .into_iter()
            .filter(|(wall, _)| *wall == mural.wall)
            .map(|(_, hole)| hole)
            .collect();
        let mut canvas = Canvas {
            long_m: mural.long_m,
            high_m: height_m - UNDER_TOP_M,
            holes,
            shapes: Vec::new(),
        };
        let mut rng = SeededRng::new(building.number());
        paint(&mut canvas, &mut rng);
        let (from, to) = mural.ends;
        let along = (
            (to.0 - from.0) / mural.long_m,
            (to.1 - from.1) / mural.long_m,
        );
        for (corners, layer, color) in canvas.shapes {
            let out_m = BEFORE_M + LAYER_M * f64::from(layer);
            let at = |(across, up): Plan| {
                site.world(
                    from.0 + along.0 * across + along.1 * out_m,
                    from.1 + along.1 * across - along.0 * out_m,
                    up,
                )
            };
            let color = linear(color, FADED);
            let Some((first, others)) = corners.split_first() else {
                continue;
            };
            for pair in others.windows(2) {
                if let [b, c] = pair {
                    mesh.triangle([at(*first), at(*b), at(*c)], color);
                }
            }
        }
    }
    mesh.bare_from_here();
}

/// The part of a flat shape that bulges nowhere inwards on one side of a line across or up:
/// where `sign` times the coordinate `of` is at least `sign` times `least`.
fn cut(corners: &[Plan], of: fn(Plan) -> f64, least: f64, sign: f64) -> Vec<Plan> {
    let over = |at: Plan| (of(at) - least) * sign;
    let mut left = Vec::with_capacity(corners.len() + 2);
    for (a, b) in corners.iter().zip(corners.iter().cycle().skip(1)) {
        let (over_a, over_b) = (over(*a), over(*b));
        if over_a >= 0.0 {
            left.push(*a);
        }
        if (over_a >= 0.0) != (over_b >= 0.0) {
            let share = over_a / (over_a - over_b);
            left.push((a.0 + (b.0 - a.0) * share, a.1 + (b.1 - a.1) * share));
        }
    }
    left
}

const ACROSS: fn(Plan) -> f64 = |at| at.0;
const UP: fn(Plan) -> f64 = |at| at.1;

/// A wall to paint on: places are metres to the right of its left end and up from its foot.
struct Canvas {
    long_m: f64,
    high_m: f64,
    /// Where there is no wall.
    holes: Vec<Hole>,
    /// The shapes, each on a layer over the ones under it.
    shapes: Vec<(Vec<Plan>, u8, Color)>,
}

impl Canvas {
    /// A flat shape whose corners run anticlockwise and which bulges nowhere inwards. What of it
    /// goes past the edges of the wall is left out.
    fn shape(&mut self, corners: &[Plan], layer: u8, color: Color) {
        let mut whole = cut(corners, ACROSS, FROM_ENDS_M, 1.0);
        whole = cut(&whole, ACROSS, self.long_m - FROM_ENDS_M, -1.0);
        whole = cut(&whole, UP, 0.0, 1.0);
        whole = cut(&whole, UP, self.high_m, -1.0);
        let mut pieces = vec![whole];
        for (left, right, low, high) in &self.holes {
            pieces = pieces
                .into_iter()
                .flat_map(|piece| {
                    let beside = cut(&cut(&piece, ACROSS, *left, 1.0), ACROSS, *right, -1.0);
                    [
                        cut(&piece, ACROSS, *left, -1.0),
                        cut(&piece, ACROSS, *right, 1.0),
                        cut(&beside, UP, *low, -1.0),
                        cut(&beside, UP, *high, 1.0),
                    ]
                })
                .collect();
        }
        let shown = pieces
            .into_iter()
            .filter(|piece| signed_area_m2(piece) > LEAST_M2);
        self.shapes.extend(shown.map(|piece| (piece, layer, color)));
    }

    fn band(&mut self, (from, to): (f64, f64), layer: u8, color: Color) {
        let long = self.long_m;
        self.shape(
            &[(0.0, from), (long, from), (long, to), (0.0, to)],
            layer,
            color,
        );
    }

    /// A round shape so far to each side of its middle and up, turned to the left.
    fn round(&mut self, at: Plan, (wide, high): Plan, turned_rad: f64, layer: u8, color: Color) {
        let (sin, cos) = turned_rad.sin_cos();
        let corners: Vec<Plan> = (0..ROUND)
            .map(|corner| {
                let turn = corner as f64 / ROUND as f64 * TAU;
                let (x, y) = (turn.cos() * wide, turn.sin() * high);
                (at.0 + x * cos - y * sin, at.1 + x * sin + y * cos)
            })
            .collect();
        self.shape(&corners, layer, color);
    }

    fn disc(&mut self, at: Plan, radius: f64, layer: u8, color: Color) {
        self.round(at, (radius, radius), 0.0, layer, color);
    }

    /// A pointed leaf from one place to another, so wide at its middle.
    fn leaf(&mut self, from: Plan, to: Plan, wide: f64, layer: u8, color: Color) {
        let way = (to.0 - from.0, to.1 - from.1);
        let long = hypot(way.0, way.1).max(1e-6);
        let aside = (-way.1 / long * wide * 0.5, way.0 / long * wide * 0.5);
        let at = |share: f64, side: f64| {
            (
                from.0 + way.0 * share + aside.0 * side,
                from.1 + way.1 * share + aside.1 * side,
            )
        };
        let corners = [
            from,
            at(0.25, -0.8),
            at(0.5, -1.0),
            at(0.78, -0.6),
            to,
            at(0.78, 0.6),
            at(0.5, 1.0),
            at(0.25, 0.8),
        ];
        self.shape(&corners, layer, color);
    }

    /// A part of a ring about a place, between two distances from there and two directions.
    fn ring(
        &mut self,
        at: Plan,
        (inner, outer): (f64, f64),
        (from_rad, to_rad): (f64, f64),
        layer: u8,
        color: Color,
    ) {
        const STEPS: usize = 12;
        let place = |step: usize, far: f64| {
            let turn = from_rad + (to_rad - from_rad) * step as f64 / STEPS as f64;
            (at.0 + turn.cos() * far, at.1 + turn.sin() * far)
        };
        for step in 0..STEPS {
            let corners = [
                place(step, inner),
                place(step, outer),
                place(step + 1, outer),
                place(step + 1, inner),
            ];
            self.shape(&corners, layer, color);
        }
    }
}

/// Paints one of the pictures.
fn paint(canvas: &mut Canvas, rng: &mut SeededRng) {
    const PICTURES: [fn(&mut Canvas, &mut SeededRng); 6] =
        [evening, whale, poppies, blocks, stripes, hummingbird];
    if let Some(picture) = PICTURES.get(rng.index(PICTURES.len())) {
        picture(canvas, rng);
    }
}

/// The sun going down in the sea behind palms.
fn evening(canvas: &mut Canvas, rng: &mut SeededRng) {
    const SKY: [Color; 6] = [
        [252, 206, 104],
        [248, 164, 84],
        [236, 118, 88],
        [200, 84, 106],
        [138, 64, 118],
        [78, 50, 108],
    ];
    const SEA: [Color; 3] = [[28, 58, 98], [36, 84, 122], [52, 108, 138]];
    const DARK: Color = [34, 24, 48];
    let (long, high) = (canvas.long_m, canvas.high_m);
    let horizon = high * 0.3;
    for (step, color) in SKY.into_iter().enumerate() {
        let at = |step: usize| horizon + (high - horizon) * step as f64 / SKY.len() as f64;
        canvas.band((at(step), at(step + 1)), 0, color);
    }
    let sun = (long * rng.range(0.3, 0.7), horizon);
    for (size, layer, color) in [
        (0.58, 1, [250, 188, 98]),
        (0.45, 2, [253, 222, 130]),
        (0.32, 3, [255, 244, 196]),
    ] {
        canvas.disc(sun, high * size, layer, color);
    }
    for (step, color) in SEA.into_iter().enumerate() {
        let at = |step: usize| horizon * step as f64 / SEA.len() as f64;
        canvas.band((at(step), at(step + 1)), 4, color);
    }
    // The light of the sun on the water, broken by the waves.
    for step in 0..6 {
        let up = horizon * (0.9 - 0.15 * f64::from(step));
        let wide = high * (0.3 - 0.025 * f64::from(step)) * rng.range(0.6, 1.2);
        let at = (sun.0 + high * rng.range(-0.05, 0.05), up);
        canvas.round(at, (wide, high * 0.014), 0.0, 5, [253, 214, 130]);
    }
    let palms = (long / 7.0).ceil() as usize;
    for palm in 0..palms {
        let foot = long * (palm as f64 + rng.range(0.15, 0.85)) / palms as f64;
        let top = (
            foot + high * rng.range(-0.15, 0.15),
            high * rng.range(0.62, 0.85),
        );
        let thick = high * 0.018;
        canvas.shape(
            &[
                (foot - thick * 1.4, 0.0),
                (foot + thick * 1.4, 0.0),
                (top.0 + thick * 0.7, top.1),
                (top.0 - thick * 0.7, top.1),
            ],
            6,
            DARK,
        );
        for frond in 0..9 {
            let turn = PI * (f64::from(frond) / 8.0 * 1.3 - 0.15);
            let far = high * rng.range(0.13, 0.17);
            let bend = (
                top.0 + turn.cos() * far,
                top.1 + turn.sin() * far * 0.8 + high * 0.015,
            );
            let tip = (
                bend.0 + turn.cos() * far * 0.55,
                bend.1 + turn.sin() * far * 0.2 - far * 0.55,
            );
            canvas.leaf(top, bend, high * 0.035, 6, DARK);
            canvas.leaf(bend, tip, high * 0.03, 6, DARK);
        }
    }
}

/// A grey whale and its calf under the light of the surface, between kelp.
fn whale(canvas: &mut Canvas, rng: &mut SeededRng) {
    const WATER: [Color; 6] = [
        [14, 46, 86],
        [18, 66, 110],
        [24, 90, 134],
        [36, 116, 156],
        [58, 146, 176],
        [102, 180, 196],
    ];
    let (long, high) = (canvas.long_m, canvas.high_m);
    for (step, color) in WATER.into_iter().enumerate() {
        let at = |step: usize| high * step as f64 / WATER.len() as f64;
        canvas.band((at(step), at(step + 1)), 0, color);
    }
    let size = (long * 0.28).min(high * 0.95);
    let middle = (long * 0.47, high * 0.56);
    let calf = (middle.0 + size * 0.75, middle.1 - size * 0.32);
    for ((x, y), half) in [(middle, size), (calf, size * 0.42)] {
        let at = |across: f64, up: f64| (x + across * half, y + up * half);
        let (skin, belly, mark) = ([86, 102, 116], [168, 180, 184], [204, 210, 206]);
        canvas.round(at(0.0, 0.0), (half, half * 0.25), 0.06, 2, skin);
        canvas.round(at(0.45, 0.0), (half * 0.56, half * 0.24), 0.0, 2, skin);
        canvas.round(at(0.4, -0.12), (half * 0.52, half * 0.1), 0.03, 3, belly);
        // The tail, on a stem.
        canvas.leaf(at(-0.7, -0.02), at(-1.32, 0.1), half * 0.2, 2, skin);
        canvas.leaf(at(-1.24, 0.08), at(-1.62, 0.34), half * 0.17, 2, skin);
        canvas.leaf(at(-1.24, 0.09), at(-1.66, -0.08), half * 0.17, 2, skin);
        canvas.leaf(
            at(0.3, -0.12),
            at(-0.02, -0.46),
            half * 0.17,
            4,
            [70, 84, 98],
        );
        canvas.disc(at(0.72, 0.0), half * 0.022, 4, [20, 24, 30]);
        for _ in 0..14 {
            let spot = at(rng.range(-0.7, 0.8), rng.range(0.05, 0.17));
            canvas.disc(spot, half * rng.range(0.008, 0.022), 4, mark);
        }
    }
    let stems = (long / 1.6) as usize;
    for stem in 0..stems {
        let foot = long * (stem as f64 + rng.range(0.0, 1.0)) / stems as f64;
        let edge = (foot / long - 0.5).abs() * 2.0;
        let tall = high * (0.18 + 0.6 * edge * edge) * rng.range(0.7, 1.1);
        let sway = rng.range(-0.1, 0.1) * tall;
        let green = if stem % 2 == 0 {
            [88, 112, 44]
        } else {
            [122, 132, 54]
        };
        canvas.leaf(
            (foot, -tall * 0.2),
            (foot + sway, tall),
            high * 0.035,
            5,
            green,
        );
        for blade in 1..6 {
            let share = f64::from(blade) / 6.0;
            let from = (foot + sway * share, tall * share);
            let side = if blade % 2 == 0 { 1.0 } else { -1.0 };
            let tip = (from.0 + side * high * 0.09, from.1 + high * 0.05);
            canvas.leaf(from, tip, high * 0.026, 5, green);
        }
    }
    for _ in 0..12 {
        let at = (
            middle.0 + size * rng.range(0.7, 1.1),
            middle.1 + size * rng.range(0.1, 0.5),
        );
        canvas.disc(at, high * rng.range(0.006, 0.018), 1, [206, 232, 234]);
    }
}

/// Poppies on the hills in spring.
fn poppies(canvas: &mut Canvas, rng: &mut SeededRng) {
    let (long, high) = (canvas.long_m, canvas.high_m);
    let sky = [
        [250, 226, 178],
        [214, 226, 206],
        [160, 208, 220],
        [112, 180, 212],
    ];
    for (step, color) in sky.into_iter().enumerate() {
        let at = |step: usize| high * (0.3 + 0.7 * step as f64 / sky.len() as f64);
        canvas.band((at(step), at(step + 1)), 0, color);
    }
    canvas.band((0.0, high * 0.32), 0, [82, 126, 66]);
    for (at, up, wide, layer, color) in [
        (0.2, 0.22, 0.42, 1, [124, 152, 122]),
        (0.85, 0.2, 0.5, 1, [108, 142, 116]),
        (0.55, 0.12, 0.5, 2, [110, 152, 78]),
        (0.05, 0.06, 0.42, 3, [82, 126, 66]),
    ] {
        let hill = (long * wide, high * 0.36);
        canvas.round((long * at, high * up), hill, 0.0, layer, color);
    }
    let flowers = (long / 0.75) as usize;
    for flower in 0..flowers {
        let across = long * (flower as f64 + rng.range(0.1, 0.9)) / flowers as f64;
        let up = high * rng.range(0.14, 0.62);
        let size = high * rng.range(0.055, 0.1);
        let foot = (across + rng.range(-0.3, 0.3), -0.1);
        canvas.leaf(foot, (across, up), high * 0.014, 4, [46, 92, 52]);
        let petal = if flower % 3 == 0 {
            [250, 172, 42]
        } else {
            [240, 122, 30]
        };
        for (aside, layer) in [(-0.55, 5), (0.55, 5), (0.0, 6)] {
            let at = (across + aside * size, up + size * 0.5);
            let color = if layer == 5 {
                petal.map(|part| (f64::from(part) * 0.86) as u8)
            } else {
                petal
            };
            canvas.round(at, (size * 0.62, size * 0.8), -aside * 0.5, layer, color);
        }
        canvas.disc((across, up), size * 0.2, 7, [120, 60, 30]);
    }
}

/// Squares, each with a shape of few lines, in few colours.
fn blocks(canvas: &mut Canvas, rng: &mut SeededRng) {
    const COLORS: [Color; 6] = [
        [236, 226, 204],
        [226, 92, 62],
        [242, 178, 62],
        [32, 110, 128],
        [28, 48, 82],
        [234, 150, 150],
    ];
    let rows = (canvas.high_m / 1.9).round().max(2.0);
    let side = canvas.high_m / rows;
    let columns = (canvas.long_m / side).ceil();
    let mut last = 0;
    for square in 0..(rows * columns) as usize {
        let (row, column) = (square as f64 % rows, (square as f64 / rows).floor());
        let (left, low) = (column * side, row.floor() * side);
        let (right, top) = (left + side, low + side);
        let ground = (last + 1 + rng.index(COLORS.len() - 1)) % COLORS.len();
        let ink = (ground + 1 + rng.index(COLORS.len() - 1)) % COLORS.len();
        last = ground;
        let (Some(ground), Some(ink)) = (COLORS.get(ground), COLORS.get(ink)) else {
            continue;
        };
        let corners = [(left, low), (right, low), (right, top), (left, top)];
        canvas.shape(&corners, 0, *ground);
        let middle = (left + side * 0.5, low + side * 0.5);
        let corner = rng.index(4);
        let turn = corner as f64 * FRAC_PI_2;
        let from = corners.get(corner).copied().unwrap_or(middle);
        match rng.index(5) {
            0 => canvas.disc(middle, side * 0.36, 1, *ink),
            1 => canvas.ring(from, (0.0, side), (turn, turn + FRAC_PI_2), 1, *ink),
            2 => {
                for share in [0.25, 0.6, 0.95] {
                    let ring = (side * (share - 0.17), side * share);
                    canvas.ring(from, ring, (turn, turn + FRAC_PI_2), 1, *ink);
                }
            }
            3 => {
                let pick = |by: usize| corners.get((corner + by) % 4).copied().unwrap_or(from);
                canvas.shape(&[pick(0), pick(1), pick(2)], 1, *ink);
            }
            _ => {
                let foot = (middle.0, low);
                canvas.ring(foot, (0.0, side * 0.5), (0.0, PI), 1, *ink);
                canvas.ring((middle.0, middle.1), (0.0, side * 0.5), (0.0, PI), 1, *ink);
            }
        }
    }
}

/// Broad stripes that run along the wall and turn up, with two words.
fn stripes(canvas: &mut Canvas, rng: &mut SeededRng) {
    const WORDS: [&str; 5] = [
        "good morning",
        "stay a while",
        "slow down",
        "this way to the sea",
        "hello sunshine",
    ];
    const COLORS: [Color; 5] = [
        [122, 46, 40],
        [204, 78, 44],
        [236, 138, 50],
        [246, 194, 92],
        [46, 122, 128],
    ];
    let (long, high) = (canvas.long_m, canvas.high_m);
    canvas.band((0.0, high), 0, [244, 234, 212]);
    let wide = high * 0.09;
    let (first, inner) = (high * 0.14, high * 0.12);
    // About this place they turn up.
    let turn = (
        long * rng.range(0.66, 0.78),
        first + wide * COLORS.len() as f64 + inner,
    );
    for (number, color) in COLORS.into_iter().enumerate() {
        let low = first + wide * number as f64;
        let corners = [
            (0.0, low),
            (turn.0, low),
            (turn.0, low + wide),
            (0.0, low + wide),
        ];
        canvas.shape(&corners, 1, color);
        let far = turn.1 - low;
        canvas.ring(turn, (far - wide, far), (-FRAC_PI_2, 0.0), 1, color);
        let (left, right) = (turn.0 + far - wide, turn.0 + far);
        let up = [(left, turn.1), (right, turn.1), (right, high), (left, high)];
        canvas.shape(&up, 1, color);
    }
    let words = WORDS
        .get(rng.index(WORDS.len()))
        .copied()
        .unwrap_or("hello");
    let room = turn.0 * 0.86;
    let foot = turn.1 + high * 0.02;
    for stroke in letters(words, high * 0.17, room).0 {
        let corners = stroke.map(|(across, up)| (turn.0 * 0.5 + across, foot + up));
        canvas.shape(&corners, 1, [122, 46, 40]);
    }
}

/// A hummingbird before flowers as large as itself.
fn hummingbird(canvas: &mut Canvas, rng: &mut SeededRng) {
    let (long, high) = (canvas.long_m, canvas.high_m);
    canvas.band((0.0, high), 0, [30, 62, 74]);
    let blooms = (long / (high * 0.62)).ceil() as usize;
    let colors = [
        [232, 88, 118],
        [246, 160, 74],
        [236, 214, 118],
        [204, 108, 178],
    ];
    for bloom in 0..blooms {
        let across = long * (bloom as f64 + rng.range(0.3, 0.7)) / blooms as f64;
        let is_low = bloom % 2 == 0;
        let up = high * if is_low { 0.24 } else { 0.8 } + high * rng.range(-0.06, 0.06);
        let size = high * rng.range(0.2, 0.28);
        for leaf in 0..5 {
            let turn = rng.range(0.0, TAU) + f64::from(leaf);
            let tip = (
                across + turn.cos() * size * 1.7,
                up + turn.sin() * size * 1.7,
            );
            let green = if leaf % 2 == 0 {
                [58, 124, 88]
            } else {
                [96, 154, 92]
            };
            canvas.leaf((across, up), tip, size * 0.55, 1, green);
        }
        let color = colors.get(rng.index(colors.len())).copied();
        let color = color.unwrap_or([232, 88, 118]);
        for (petals, far, layer, shade) in [(9, 1.0, 2, 0.8), (7, 0.66, 3, 1.0)] {
            for petal in 0..petals {
                let turn = f64::from(petal) / f64::from(petals) * TAU;
                let tip = (
                    across + turn.cos() * size * far,
                    up + turn.sin() * size * far,
                );
                let color = color.map(|part| (f64::from(part) * shade) as u8);
                canvas.leaf((across, up), tip, size * 0.6 * far, layer, color);
            }
        }
        canvas.disc((across, up), size * 0.16, 4, [250, 226, 120]);
    }
    let half = high * 0.32;
    let (x, y) = (long * 0.5, high * 0.46);
    let at = |across: f64, up: f64| (x + across * half, y + up * half);
    let (green, wing) = ([38, 156, 124], [150, 206, 206]);
    for tip in [(-0.75, 1.35), (-0.45, 1.5), (-0.1, 1.5)] {
        canvas.leaf(at(-0.1, 0.1), at(tip.0, tip.1), half * 0.3, 5, wing);
    }
    for tip in [(-1.15, -0.95), (-1.3, -0.75), (-1.0, -1.1)] {
        canvas.leaf(
            at(-0.4, -0.35),
            at(tip.0, tip.1),
            half * 0.2,
            5,
            [24, 92, 96],
        );
    }
    canvas.round(at(-0.1, -0.05), (half * 0.62, half * 0.27), 0.7, 6, green);
    canvas.round(
        at(0.02, -0.12),
        (half * 0.42, half * 0.17),
        0.75,
        7,
        [226, 232, 214],
    );
    canvas.disc(at(0.42, 0.42), half * 0.24, 8, green);
    canvas.round(
        at(0.42, 0.25),
        (half * 0.2, half * 0.13),
        0.5,
        9,
        [226, 44, 98],
    );
    canvas.leaf(at(0.58, 0.46), at(1.4, 0.62), half * 0.06, 9, [24, 24, 28]);
    canvas.disc(at(0.5, 0.48), half * 0.04, 9, [16, 16, 20]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::tests::sample;

    /// A tile with a shop whose door is to the south, on the road, and a side long enough.
    fn with_shop() -> BuiltTile {
        let mut tile = sample();
        tile.buildings[0].roof = Roof::Flat;
        tile.buildings[0].height_m = 6.0;
        for corner in &mut tile.buildings[0].footprint[2..] {
            corner.latitude_deg += 10.0 / 110_900.0;
        }
        while drawn(&tile.buildings[0]) >= SHARE {
            tile.buildings[0].footprint[0].longitude_deg += 1e-8;
        }
        tile
    }

    #[test]
    fn one_is_on_the_side_of_a_shop_and_neither_on_its_front_nor_where_something_stands() {
        let tile = with_shop();
        let mural = mural_on(&Murals::of(&tile), 0).unwrap();
        assert_ne!(mural.wall, usize::from(tile.places[0].edge));
        assert!((LONG_M.0..LONG_M.1).contains(&mural.long_m));
        let changes: [&dyn Fn(&mut BuiltTile); 4] = [
            &|tile| tile.places.clear(),
            &|tile| tile.buildings[0].height_m = 30.0,
            &|tile| tile.buildings[0].purpose = Purpose::Flats,
            &|tile| {
                // Two more as wide, to its left and to its right.
                for side in [-1.0, 1.0] {
                    let mut beside = tile.buildings[0].clone();
                    for corner in &mut beside.footprint {
                        corner.longitude_deg += side * 20.5 / 92_300.0;
                    }
                    tile.buildings.push(beside);
                }
            },
        ];
        for change in changes {
            let mut other = with_shop();
            change(&mut other);
            let found = mural_on(&Murals::of(&other), 0).map(|mural| mural.wall);
            assert_ne!(found, Some(mural.wall));
        }
    }

    #[test]
    fn it_faces_out_a_little_before_its_wall_and_not_over_a_hole() {
        let tile = with_shop();
        let mut mesh = BuiltMesh::new(&tile);
        add_murals(&mut mesh, &tile, &|_| 0);
        let whole = mesh.triangle_count();
        assert!(whole > 50, "{whole}");
        let wall = mural_on(&Murals::of(&tile), 0).unwrap();
        let (from, to) = wall.ends;
        let out = ((to.1 - from.1) / wall.long_m, (from.0 - to.0) / wall.long_m);
        let first = tile.buildings[0].footprint[0];
        let site = Site::at(first, f64::from(tile.buildings[0].base_m));
        let faces = site.world(out.0, out.1, 0.0) - site.world(0.0, 0.0, 0.0);
        for normal in &mesh.normals {
            let normal = ow_math::Vec3::from_array(*normal).as_dvec3();
            assert!(normal.dot(faces) > 0.99, "{normal:?}");
        }
        let mut gone = BuiltMesh::new(&tile);
        add_murals(&mut gone, &tile, &|_| u64::MAX >> 16);
        assert_ne!(gone.triangle_count(), whole);
    }

    #[test]
    fn all_pictures_stay_on_their_wall_and_run_anticlockwise() {
        for (picture, long_m) in [evening, whale, poppies, blocks, stripes, hummingbird]
            .into_iter()
            .zip([8.0, 12.0, 20.0, 33.0, 15.0, 28.0])
        {
            let hole = (3.0, 5.0, 0.0, 2.5);
            let mut canvas = Canvas {
                long_m,
                high_m: 5.0,
                holes: vec![hole],
                shapes: Vec::new(),
            };
            picture(&mut canvas, &mut SeededRng::new(7));
            assert!(canvas.shapes.len() < 4_000, "{}", canvas.shapes.len());
            for (corners, _, _) in &canvas.shapes {
                assert!(signed_area_m2(corners) > -1e-9, "{corners:?}");
                let count = corners.len() as f64;
                let sum = corners.iter().fold((0.0, 0.0), |sum: Plan, at| {
                    (sum.0 + at.0 / count, sum.1 + at.1 / count)
                });
                let is_in_hole =
                    sum.0 > hole.0 + 1e-6 && sum.0 < hole.1 - 1e-6 && sum.1 < hole.3 - 1e-6;
                assert!(!is_in_hole, "{sum:?}");
                for at in corners {
                    assert!((0.0..=long_m).contains(&at.0) && (-1e-9..=5.0).contains(&at.1));
                }
            }
        }
    }
}
