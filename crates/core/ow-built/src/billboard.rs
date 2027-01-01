//! Billboards on the roofs of low shops along main roads.
//!
//! The map knows none of them. Where one could stand and what is on it come from the tile, so
//! that everybody sees the same. What they advertise is made up.

use crate::entrance::{pads_on, roof_machines};
use crate::lettering::letters;
use crate::mesh::{BuiltMesh, Site, linear, local_corners, variation};
use crate::paint::{PAINT_FROM_LEVEL, Plan};
use crate::tile::{BuiltTile, GeoPoint, Purpose, RoadKind, Roof};
use ow_geo::Geodetic;
use ow_math::polygon::holds_point;
use ow_math::{SeededRng, hypot};
use std::collections::BTreeSet;

/// How wide and how high the picture on one is, in metres.
const BOARD_M: (f64, f64) = (9.6, 3.5);
/// How thick it is with its frame, and how wide the frame is, in metres.
const THICK_M: f64 = 0.5;
const FRAME_M: f64 = 0.14;
/// How far over the roof its lower edge is, in metres.
const OVER_ROOF_M: f64 = 1.9;
/// How far its posts stand from its middle and how thick they are, in metres.
const POSTS_AT_M: [f64; 3] = [-3.6, 0.0, 3.6];
const POST_M: f64 = 0.26;
/// How far out of the picture the walkway under it goes, and how thick that is, in metres.
const WALKWAY_M: (f64, f64) = (0.8, 0.07);
/// The least and the most a building is high that has one, in metres.
const ROOFS_M: (f64, f64) = (3.5, 11.0);
/// How far from the middle of the road the end of one may be, in metres.
const NEAR_ROAD_M: f64 = 26.0;
/// How far within the walls its ends and its sides stay, in metres.
const WITHIN_M: f64 = 0.4;
/// How far apart two are, how far they stay from the edges of a tile, both in metres, and how
/// many a tile has at most.
const APART_M: f64 = 130.0;
const FROM_EDGES_M: f64 = 50.0;
const MOST: usize = 4;
/// The share of the buildings with room for one that may have one.
const SHARE: f32 = 0.6;
/// How far before each other the layers of a picture are, in metres.
const LAYER_M: f64 = 0.03;
/// How far before a picture the same one is when it is lit, in metres.
const LIT_BEFORE_M: f64 = 0.012;
/// The steps in which room for one is looked for, in metres.
const STEP_M: f64 = 0.5;
/// How many corners stand for a circle.
const ROUND: usize = 20;

const STEEL: [u8; 3] = [92, 96, 100];
const FRAME: [u8; 3] = [58, 60, 64];

/// The picture beside the words.
#[derive(Clone, Copy)]
enum Picture {
    /// A sun over waves.
    Waves,
    /// Two scoops in a cone.
    Cone,
    /// A moon and stars.
    Night,
    /// An orange with its leaf.
    Orange,
    /// Mountains with snow on them.
    Peaks,
    /// A tail of an aeroplane.
    Tail,
}

/// What is on one: two large words, a line under them, the ground, the letters and the picture
/// with its two colours.
struct Advert {
    large: [&'static str; 2],
    small: &'static str,
    ground: [u8; 3],
    ink: [u8; 3],
    picture: Picture,
    colors: [[u8; 3]; 2],
}

const ADVERTS: [Advert; 10] = [
    Advert {
        large: ["Stand up", "today"],
        small: "Seven Pebbles Surf School",
        ground: [24, 128, 150],
        ink: [250, 246, 230],
        picture: Picture::Waves,
        colors: [[250, 196, 70], [12, 74, 104]],
    },
    Advert {
        large: ["Two scoops", "minimum"],
        small: "Golden Gull Ice Cream",
        ground: [246, 178, 188],
        ink: [120, 32, 58],
        picture: Picture::Cone,
        colors: [[255, 248, 232], [206, 142, 78]],
    },
    Advert {
        large: ["Sleep", "on it"],
        small: "Quiet Dune Mattresses",
        ground: [28, 34, 78],
        ink: [236, 232, 210],
        picture: Picture::Night,
        colors: [[246, 226, 150], [140, 150, 206]],
    },
    Advert {
        large: ["Peel", "one"],
        small: "Compass Oranges",
        ground: [248, 236, 206],
        ink: [44, 92, 50],
        picture: Picture::Orange,
        colors: [[238, 126, 24], [70, 130, 56]],
    },
    Advert {
        large: ["Go up", "come back"],
        small: "Copper Sparrow Boots",
        ground: [214, 108, 62],
        ink: [252, 240, 222],
        picture: Picture::Peaks,
        colors: [[84, 52, 60], [250, 246, 240]],
    },
    Advert {
        large: ["Fly", "slower"],
        small: "Blue Kite Airlines",
        ground: [232, 238, 242],
        ink: [22, 58, 120],
        picture: Picture::Tail,
        colors: [[32, 86, 168], [238, 92, 66]],
    },
    Advert {
        large: ["Harbor", "Lantern"],
        small: "The new series, every Friday",
        ground: [20, 22, 26],
        ink: [232, 60, 48],
        picture: Picture::Night,
        colors: [[236, 240, 240], [120, 60, 52]],
    },
    Advert {
        large: ["Call your", "mother"],
        small: "Marigold Phones",
        ground: [250, 188, 40],
        ink: [40, 34, 30],
        picture: Picture::Waves,
        colors: [[250, 250, 240], [214, 108, 34]],
    },
    Advert {
        large: ["Slow", "juice"],
        small: "Little Poppy Pantry",
        ground: [120, 160, 62],
        ink: [252, 250, 226],
        picture: Picture::Orange,
        colors: [[248, 206, 60], [40, 84, 40]],
    },
    Advert {
        large: ["The coast", "is clear"],
        small: "Old Pelican Window Cleaning",
        ground: [174, 214, 232],
        ink: [20, 52, 80],
        picture: Picture::Peaks,
        colors: [[44, 104, 130], [250, 252, 252]],
    },
];

/// Where a billboard stands.
struct Billboard {
    /// Its middle, on the plan from the first corner of its building, in metres.
    middle: Plan,
    /// The way it is long, straight away from the road.
    along: Plan,
    /// The height of the roof over the base of its building, in metres.
    roof_m: f64,
    /// Which building it is on.
    building: usize,
    /// What is on its two sides, by their places in the list.
    shows: [usize; 2],
}

/// The main road nearest to a place: how far off its middle is, and the way to it as a step of
/// a metre.
fn main_road(roads: &[(Plan, Plan)], at: Plan) -> Option<(f64, Plan)> {
    roads
        .iter()
        .filter_map(|(a, b)| {
            let way = (b.0 - a.0, b.1 - a.1);
            let square = (way.0 * way.0 + way.1 * way.1).max(1e-9);
            let share = ((at.0 - a.0) * way.0 + (at.1 - a.1) * way.1) / square;
            // Straight out from the road, and not from its end.
            if !(0.0..=1.0).contains(&share) {
                return None;
            }
            let to = (a.0 + way.0 * share - at.0, a.1 + way.1 * share - at.1);
            let away_m = hypot(to.0, to.1);
            (away_m > 0.0).then(|| (away_m, (to.0 / away_m, to.1 / away_m)))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
}

/// Whether a point is well within its tile.
fn is_well_within(tile: &BuiltTile, point: GeoPoint) -> bool {
    let bounds = tile.id.bounds();
    let at = Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, 0.0);
    let m_per_rad = ow_geo::MEAN_RADIUS_M;
    let north_m =
        (at.latitude_rad - bounds.south_rad).min(bounds.north_rad - at.latitude_rad) * m_per_rad;
    let east_m = (at.longitude_rad - bounds.west_rad).min(bounds.east_rad - at.longitude_rad)
        * m_per_rad
        * at.latitude_rad.cos();
    north_m > FROM_EDGES_M && east_m > FROM_EDGES_M
}

fn billboards(tile: &BuiltTile) -> Vec<Billboard> {
    let trades: BTreeSet<usize> = tile
        .places
        .iter()
        .filter(|place| place.is_shop())
        .map(|place| place.building as usize)
        .collect();
    let mut able: Vec<(f32, usize)> = trades
        .into_iter()
        .filter_map(|index| {
            let building = tile.buildings.get(index)?;
            let first = building.footprint.first()?;
            let is_low = (ROOFS_M.0..ROOFS_M.1).contains(&f64::from(building.height_m));
            let is_shop = matches!(building.purpose, Purpose::Other | Purpose::Workshop);
            let drawn = variation(*first);
            let may = building.roof == Roof::Flat && is_low && is_shop && drawn < SHARE;
            (may && is_well_within(tile, *first)).then_some((drawn, index))
        })
        .collect();
    able.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut found: Vec<(Billboard, Geodetic)> = Vec::new();
    for (drawn, index) in able {
        if found.len() >= MOST {
            break;
        }
        let Some(building) = tile.buildings.get(index) else {
            continue;
        };
        let Some(first) = building.footprint.first() else {
            continue;
        };
        let here = Geodetic::from_degrees(first.latitude_deg, first.longitude_deg, 0.0);
        let is_apart = found
            .iter()
            .all(|(_, other)| other.to_ecef().distance(here.to_ecef()) > APART_M);
        if !is_apart {
            continue;
        }
        let site = Site::at(*first, f64::from(building.base_m));
        let corners = local_corners(building, &site);
        let plan = |point: GeoPoint| {
            let (east, north, _) = site.local(point, f64::from(building.base_m));
            (east, north)
        };
        let roads: Vec<(Plan, Plan)> = tile
            .roads
            .iter()
            .filter(|road| road.kind == RoadKind::Major)
            .flat_map(|road| road.points.windows(2))
            .filter_map(|pair| match pair {
                [a, b] => Some((plan(a.point), plan(b.point))),
                _ => None,
            })
            .collect();
        // Nobody hides one behind a place where helicopters land.
        let pads = pads_on(tile, &site, f64::from(building.base_m));
        if !pads.is_empty() {
            continue;
        }
        let roof = (f64::from(building.height_m), f64::from(drawn));
        let machines = roof_machines(&corners, &pads, roof);
        let Some((middle, along)) = room_on(&corners, &roads, &machines) else {
            continue;
        };
        let mut rng = SeededRng::new(u64::from(drawn.to_bits()));
        let one = rng.index(ADVERTS.len());
        let other = (one + 1 + rng.index(ADVERTS.len() - 1)) % ADVERTS.len();
        let board = Billboard {
            middle,
            along,
            roof_m: f64::from(building.height_m),
            building: index,
            shows: [one, other],
        };
        found.push((board, here));
    }
    found.into_iter().map(|(board, _)| board).collect()
}

/// Where on a roof with these corners a billboard has room, as near as can be to the nearest
/// main road, and the way away from that. It stays clear of `machines`, each with how far it
/// reaches from its middle, in metres.
fn room_on(
    corners: &[Plan],
    roads: &[(Plan, Plan)],
    machines: &[(Plan, f64)],
) -> Option<(Plan, Plan)> {
    let count = corners.len().max(1) as f64;
    let center = corners.iter().fold((0.0, 0.0), |sum, at| {
        (sum.0 + at.0 / count, sum.1 + at.1 / count)
    });
    let (away_m, to_road) = main_road(roads, center)?;
    let along = (-to_road.0, -to_road.1);
    let half_m = BOARD_M.0 * 0.5 + FRAME_M + WITHIN_M;
    let half_out_m = THICK_M * 0.5 + WALKWAY_M.0 + WITHIN_M;
    let steps = (away_m / STEP_M) as usize;
    (0..=steps)
        .map(|step| {
            let from_road_m = half_m + step as f64 * STEP_M;
            let toward_m = away_m - from_road_m;
            let middle = (
                center.0 + to_road.0 * toward_m,
                center.1 + to_road.1 * toward_m,
            );
            (from_road_m, middle)
        })
        .take_while(|(from_road_m, _)| from_road_m - half_m < NEAR_ROAD_M)
        .filter(|(_, middle)| {
            machines.iter().all(|(at, reach_m)| {
                let to = (at.0 - middle.0, at.1 - middle.1);
                let on_m = (to.0 * along.0 + to.1 * along.1).abs();
                let out_m = (to.1 * along.0 - to.0 * along.1).abs();
                on_m > half_m + reach_m || out_m > half_out_m + reach_m
            })
        })
        .find(|(_, middle)| {
            [-1.0, -0.5, 0.0, 0.5, 1.0].iter().all(|share| {
                [-half_out_m, half_out_m].iter().all(|out_m| {
                    let on_m = half_m * share;
                    let at = (
                        middle.0 + along.0 * on_m - along.1 * out_m,
                        middle.1 + along.1 * on_m + along.0 * out_m,
                    );
                    holds_point(corners, at)
                })
            })
        })
        .map(|(_, middle)| (middle, along))
}

/// Adds the billboards of a tile, with what is on them when `painted`.
pub(crate) fn add_billboards(mesh: &mut BuiltMesh, tile: &BuiltTile, painted: bool) {
    if tile.id.level < PAINT_FROM_LEVEL {
        return;
    }
    with_faces(tile, |face, shows| {
        face.add_frame(mesh);
        if let Some(advert) = ADVERTS.get(shows).filter(|_| painted) {
            face.add_advert(mesh, advert);
        }
    });
    mesh.bare_from_here();
}

/// The pictures on the billboards of a tile alone, a little before their boards, in the colours
/// they have. They are lit after dark, and then this is to be drawn without any shade.
pub fn lit_billboards(tile: &BuiltTile) -> BuiltMesh {
    let mut mesh = BuiltMesh::new(tile);
    if tile.id.level >= PAINT_FROM_LEVEL {
        with_faces(tile, |mut face, shows| {
            face.before_m = LIT_BEFORE_M;
            if let Some(advert) = ADVERTS.get(shows) {
                face.add_advert(&mut mesh, advert);
            }
        });
    }
    mesh.bare_from_here();
    mesh
}

/// The buildings of a tile that have a billboard on them, by their places in its list.
pub(crate) fn with_billboards(tile: &BuiltTile) -> BTreeSet<usize> {
    billboards(tile)
        .iter()
        .map(|board| board.building)
        .collect()
}

/// Goes over both sides of all billboards of a tile, each with the place of what is on it in
/// the list.
fn with_faces(tile: &BuiltTile, mut each: impl FnMut(Face<'_>, usize)) {
    for board in billboards(tile) {
        let Some((building, first)) = tile
            .buildings
            .get(board.building)
            .and_then(|building| Some((building, building.footprint.first()?)))
        else {
            continue;
        };
        let site = Site::at(*first, f64::from(building.base_m));
        for (side, shows) in [1.0, -1.0].into_iter().zip(board.shows) {
            let face = Face {
                site: &site,
                board: &board,
                right: (board.along.0 * side, board.along.1 * side),
                before_m: 0.0,
            };
            each(face, shows);
        }
    }
}

/// One side of a billboard.
struct Face<'a> {
    site: &'a Site,
    board: &'a Billboard,
    /// The way to the right of whoever looks at it.
    right: Plan,
    /// How far before its board the picture is, in metres.
    before_m: f64,
}

impl Face<'_> {
    /// A place so far to the right of its middle, over its lower edge and out from the middle
    /// of the board, in metres.
    fn at(&self, across: f64, up: f64, out: f64) -> ow_math::DVec3 {
        // Whoever looks at it from the side it faces has its right on theirs.
        let faces = (self.right.1, -self.right.0);
        self.site.world(
            self.board.middle.0 + self.right.0 * across + faces.0 * out,
            self.board.middle.1 + self.right.1 * across + faces.1 * out,
            self.board.roof_m + OVER_ROOF_M + up,
        )
    }

    /// A flat shape whose corners run anticlockwise and which bulges nowhere inwards, on a
    /// layer of the picture.
    fn shape(&self, mesh: &mut BuiltMesh, corners: &[(f64, f64)], layer: u8, color: [u8; 3]) {
        let out = THICK_M * 0.5 + LAYER_M * f64::from(layer) + self.before_m;
        let color = linear(color, 1.0);
        let Some((first, others)) = corners.split_first() else {
            return;
        };
        for pair in others.windows(2) {
            if let [b, c] = pair {
                let corners = [*first, *b, *c].map(|(across, up)| self.at(across, up, out));
                mesh.triangle(corners, color);
            }
        }
    }

    fn rectangle(
        &self,
        mesh: &mut BuiltMesh,
        (left, low, right, high): (f64, f64, f64, f64),
        layer: u8,
        color: [u8; 3],
    ) {
        let corners = [(left, low), (right, low), (right, high), (left, high)];
        self.shape(mesh, &corners, layer, color);
    }

    fn disc(
        &self,
        mesh: &mut BuiltMesh,
        middle: (f64, f64),
        radius_m: f64,
        layer: u8,
        color: [u8; 3],
    ) {
        let corners: Vec<(f64, f64)> = (0..ROUND)
            .map(|corner| {
                let turn = corner as f64 / ROUND as f64 * std::f64::consts::TAU;
                (
                    middle.0 + turn.cos() * radius_m,
                    middle.1 + turn.sin() * radius_m,
                )
            })
            .collect();
        self.shape(mesh, &corners, layer, color);
    }

    /// Adds a box by its least and its most to the right, up and out.
    fn add_box(&self, mesh: &mut BuiltMesh, from: [f64; 3], to: [f64; 3], color: [u8; 3]) {
        let color = linear(color, 1.0);
        let ([left, low, back], [right, high, front]) = (from, to);
        for corners in [
            [
                (left, low, front),
                (right, low, front),
                (right, high, front),
                (left, high, front),
            ],
            [
                (right, low, back),
                (left, low, back),
                (left, high, back),
                (right, high, back),
            ],
            [
                (right, low, front),
                (right, low, back),
                (right, high, back),
                (right, high, front),
            ],
            [
                (left, low, back),
                (left, low, front),
                (left, high, front),
                (left, high, back),
            ],
            [
                (left, high, front),
                (right, high, front),
                (right, high, back),
                (left, high, back),
            ],
            [
                (left, low, back),
                (right, low, back),
                (right, low, front),
                (left, low, front),
            ],
        ] {
            mesh.quad(
                corners.map(|(across, up, out)| self.at(across, up, out)),
                color,
            );
        }
    }

    /// Adds what holds the picture: its half of the board and the walkway before it. The
    /// posts come with one side.
    fn add_frame(&self, mesh: &mut BuiltMesh) {
        let (half_m, high_m) = (BOARD_M.0 * 0.5, BOARD_M.1);
        let front = THICK_M * 0.5;
        self.add_box(
            mesh,
            [-half_m - FRAME_M, -FRAME_M, 0.0],
            [half_m + FRAME_M, high_m + FRAME_M, front],
            FRAME,
        );
        self.add_box(
            mesh,
            [-half_m, -FRAME_M - 0.45 - WALKWAY_M.1, 0.0],
            [half_m, -FRAME_M - 0.45, front + WALKWAY_M.0],
            STEEL,
        );
        // One side has its right away from the road, and that one brings the posts.
        if self.right.0 * self.board.along.0 + self.right.1 * self.board.along.1 < 0.0 {
            return;
        }
        for post in POSTS_AT_M {
            let half = POST_M * 0.5;
            self.add_box(
                mesh,
                [post - half, -OVER_ROOF_M - 0.2, -half],
                [post + half, 0.0, half],
                STEEL,
            );
        }
    }

    fn add_advert(&self, mesh: &mut BuiltMesh, advert: &Advert) {
        let (half_m, high_m) = (BOARD_M.0 * 0.5, BOARD_M.1);
        self.rectangle(mesh, (-half_m, 0.0, half_m, high_m), 1, advert.ground);
        self.add_picture(mesh, advert);
        let middle = -1.55;
        let room_m = 6.0;
        for (words, foot_m, letter_m) in [
            (advert.large[0], 2.2, 0.85),
            (advert.large[1], 1.1, 0.85),
            (advert.small, 0.35, 0.36),
        ] {
            for stroke in letters(words, letter_m, room_m).0 {
                let corners = stroke.map(|(across, up)| (middle + across, foot_m + up));
                self.shape(mesh, &corners, 2, advert.ink);
            }
        }
    }

    /// Adds the picture on the right of the words.
    fn add_picture(&self, mesh: &mut BuiltMesh, advert: &Advert) {
        let [first, second] = advert.colors;
        let (middle, right, high) = (3.2, BOARD_M.0 * 0.5, BOARD_M.1);
        match advert.picture {
            Picture::Waves => {
                self.disc(mesh, (middle, 1.9), 1.05, 2, first);
                // Waves along the whole foot of it, under the words' line.
                let from = 1.75;
                for number in 0..6_u8 {
                    let left = from + f64::from(number) * (right - from) / 6.0;
                    let to = left + (right - from) / 6.0;
                    let crest = left + (to - left) * 0.7;
                    let corners = [
                        (left, 0.0),
                        (to, 0.0),
                        (to, 0.75),
                        (crest, 1.25),
                        (left, 0.75),
                    ];
                    self.shape(mesh, &corners, 3, second);
                }
            }
            Picture::Cone => {
                let cone = [(middle, 0.2), (middle + 0.62, 1.65), (middle - 0.62, 1.65)];
                self.shape(mesh, &cone, 3, second);
                self.disc(mesh, (middle, 1.95), 0.68, 4, first);
                self.disc(mesh, (middle, 2.65), 0.55, 2, [226, 98, 112]);
            }
            Picture::Night => {
                self.disc(mesh, (middle, 1.85), 1.05, 2, first);
                self.disc(mesh, (middle + 0.5, 2.1), 0.9, 3, advert.ground);
                for (across, up, size) in [(0.75, 2.75, 0.12), (1.2, 1.5, 0.09), (0.55, 1.7, 0.07)]
                {
                    self.disc(mesh, (middle + across, up), size, 4, second);
                }
            }
            Picture::Orange => {
                self.disc(mesh, (middle, 1.55), 1.2, 2, first);
                let leaf = [
                    (middle, 2.65),
                    (middle + 0.45, 2.6),
                    (middle + 0.95, 3.05),
                    (middle + 0.4, 3.1),
                ];
                self.shape(mesh, &leaf, 3, second);
            }
            Picture::Peaks => {
                for (across, up, wide) in [(-0.45, 2.5, 1.15), (0.65, 3.0, 0.95)] {
                    let top = middle + across;
                    let left = (top - wide).max(1.7);
                    let mount = [(left, 0.0), ((top + wide).min(right), 0.0), (top, up)];
                    self.shape(mesh, &mount, 2, first);
                    let snow = |share: f64, x: f64| top + (x - top) * share;
                    let cap = [
                        (snow(0.3, left), up * 0.7),
                        (snow(0.3, (top + wide).min(right)), up * 0.7),
                        (top, up),
                    ];
                    self.shape(mesh, &cap, 3, second);
                }
            }
            Picture::Tail => {
                let tail = [
                    (middle - 0.9, 0.0),
                    (middle + 1.0, 0.0),
                    (middle + 1.45, high - 0.4),
                    (middle + 0.75, high - 0.4),
                ];
                self.shape(mesh, &tail, 2, first);
                self.disc(mesh, (middle + 0.68, 1.9), 0.42, 3, second);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::tests::sample;
    use ow_math::Vec3;

    /// A tile with a flat shop beside a main road.
    fn with_shop() -> BuiltTile {
        let mut tile = sample();
        tile.buildings[0].roof = Roof::Flat;
        tile.buildings[0].height_m = 5.0;
        // Twice as deep as it was.
        let mut corners = tile.buildings[0].footprint.clone();
        for corner in &mut corners[2..] {
            corner.latitude_deg += 10.0 / 110_900.0;
        }
        // To the middle of the tile, for none stands near the edge of one.
        let bounds = tile.id.bounds();
        let to = (
            (bounds.west_rad + bounds.east_rad).to_degrees() * 0.5 - corners[0].longitude_deg,
            (bounds.south_rad + bounds.north_rad).to_degrees() * 0.5 - corners[0].latitude_deg,
        );
        let road = tile.roads[0].points.iter_mut().map(|at| &mut at.point);
        for point in corners.iter_mut().chain(road) {
            point.longitude_deg += to.0;
            point.latitude_deg += to.1;
        }
        // The number it is drawn by comes from its first corner: one that may have a billboard.
        while variation(corners[0]) >= SHARE {
            corners[0].longitude_deg += 1e-8;
        }
        tile.buildings[0].footprint = corners;
        tile.roads[0].kind = RoadKind::Major;
        tile
    }

    #[test]
    fn one_stands_on_the_roof_of_a_low_shop_by_a_main_road_and_on_no_other() {
        let tile = with_shop();
        let drawn = variation(tile.buildings[0].footprint[0]);
        assert!(
            drawn < SHARE,
            "the made-up shop is one of the others: {drawn}"
        );
        let boards = billboards(&tile);
        assert_eq!(boards.len(), 1);
        // It is long straight away from the road, which runs to the east.
        assert!(boards[0].along.1 > 0.99, "{:?}", boards[0].along);
        assert_ne!(boards[0].shows[0], boards[0].shows[1]);
        let others: [&dyn Fn(&mut BuiltTile); 4] = [
            &|tile| tile.roads[0].kind = RoadKind::Residential,
            &|tile| tile.buildings[0].roof = Roof::Gabled,
            &|tile| tile.buildings[0].height_m = 30.0,
            &|tile| tile.places.clear(),
        ];
        for change in others {
            let mut other = with_shop();
            change(&mut other);
            assert!(billboards(&other).is_empty());
        }
    }

    #[test]
    fn its_pictures_are_lit_where_they_are() {
        let tile = with_shop();
        let mut painted = BuiltMesh::new(&tile);
        add_billboards(&mut painted, &tile, true);
        let mut bare = BuiltMesh::new(&tile);
        add_billboards(&mut bare, &tile, false);
        let lit = lit_billboards(&tile);
        assert!(!lit.is_empty());
        assert_eq!(
            lit.positions.len(),
            painted.positions.len() - bare.positions.len()
        );
    }

    #[test]
    fn it_stands_over_the_roof_within_the_walls_and_shows_both_ways() {
        let tile = with_shop();
        let mut mesh = BuiltMesh::new(&tile);
        add_billboards(&mut mesh, &tile, true);
        assert!(mesh.triangle_count() > 200);
        let (mut east, mut west) = (0, 0);
        let from = tile.buildings[0].footprint[0];
        for (position, normal) in mesh.positions.iter().zip(&mesh.normals) {
            let here = mesh.center + Vec3::from_array(*position).as_dvec3();
            let at = Geodetic::from_ecef(here);
            let east_m = (at.longitude_rad.to_degrees() - from.longitude_deg) * 92_300.0;
            let north_m = (at.latitude_rad.to_degrees() - from.latitude_deg) * 110_900.0;
            assert!((0.0..=20.0).contains(&east_m), "{east_m}");
            assert!((0.0..=20.0).contains(&north_m), "{north_m}");
            let over_m = at.height_m - 17.5;
            assert!((-0.3..7.0).contains(&over_m), "{over_m}");
            let ahead = Geodetic::from_ecef(here + Vec3::from_array(*normal).as_dvec3());
            let east_of = (ahead.longitude_rad - at.longitude_rad).to_degrees() * 92_300.0;
            east += usize::from(east_of > 0.9);
            west += usize::from(east_of < -0.9);
        }
        assert!(east > 100 && west > 100, "{east} {west}");
    }

    #[test]
    fn what_is_on_it_has_room_there() {
        for advert in &ADVERTS {
            for words in advert.large {
                let (_, long_m) = letters(words, 0.85, 6.0);
                assert!((1.0..=6.01).contains(&long_m), "{words}: {long_m}");
            }
        }
    }
}
