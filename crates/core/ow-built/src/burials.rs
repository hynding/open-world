//! The headstones of cemeteries.
//!
//! The map has the outline of a cemetery and not its graves, so rows of stones are laid out over
//! the grass between its roads, its paths, its trees and its buildings. No stone has a name. There
//! are tens of thousands of them in a large one, so they are not in the meshes of the tiles:
//! whoever draws them asks for one square at a time.

use crate::grounds::Kit;
use crate::lights::{Clear, within_of_stretch};
use crate::mesh::{BuiltMesh, Site, linear};
use crate::paint::Footing;
use crate::tile::{BuiltTile, GeoPoint, PavedKind, RoadKind};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::{DVec3, SeededRng, hypot};

/// How long the side of a square of graves is, in metres.
pub const BURIAL_SQUARE_M: f64 = 36.0;
/// How far apart the stones of a row and the rows are where soldiers lie, and elsewhere, in
/// metres.
const SOLDIERS_APART_M: Plan = (1.5, 3.0);
const APART_M: Plan = (2.25, 3.6);
/// The share of the places elsewhere that have a stone, and how far one may be out of its row,
/// in metres.
const TAKEN_SHARE: f64 = 0.72;
const ASKEW_M: f64 = 0.22;
/// How far from the edge of a road, of a path and from a tree a stone is, in metres.
const FROM_ROADS_M: f64 = 1.6;
const FROM_PATHS_M: f64 = 1.0;
const FROM_TREES_M: f64 = 1.3;
/// How far from anything else that stands there, as a tomb, in metres.
const FROM_THINGS_M: f64 = 0.7;
/// How far a stone goes into the ground, in metres.
const DEEP_M: f64 = 0.25;
/// Colours, as sRGB.
const MARBLE: [u8; 3] = [226, 226, 220];
const GRANITES: [[u8; 3]; 5] = [
    [150, 150, 148],
    [118, 116, 116],
    [172, 160, 148],
    [196, 194, 186],
    [96, 92, 94],
];

type Plan = (f64, f64);

/// What a stone looks like.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Look {
    /// An upright slab with a rounded top, the same for every soldier.
    Soldier,
    /// An upright slab.
    Slab,
    /// A block on a base.
    Block,
    /// A plate that lies in the grass.
    Plate,
    /// A pillar that narrows towards its top.
    Pillar,
}

/// A headstone.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Headstone {
    /// Where it stands.
    pub point: GeoPoint,
    faces: Plan,
    look: Look,
    /// How large it is against others of its look, and which colour it has.
    scale: f64,
    color: [u8; 3],
}

struct Ground {
    outline: Footing,
    /// Where the rows are counted from, and the way they run, one metre long.
    from: Plan,
    along: Plan,
    soldiers: bool,
}

/// A square of graves: the cemetery's number in its tile, and which square it is along the rows
/// and across them.
pub type BurialSquare = (usize, i32, i32);

/// The cemeteries of a tile.
pub struct Burials {
    id: TileId,
    frame: LocalFrame,
    grounds: Vec<Ground>,
    clear: Clear,
    /// The stretches of the paths, and half as wide as each is, in metres.
    paths: Vec<(Plan, Plan, f64)>,
    /// What else stands there, as tombs and benches, and how far it reaches, in metres.
    things: Vec<(Plan, f64)>,
}

impl Burials {
    /// Those of a tile, if it has any.
    pub fn of(tile: &BuiltTile) -> Option<Self> {
        let is_one = |kind| matches!(kind, PavedKind::Cemetery | PavedKind::SoldiersCemetery);
        if !tile.areas.iter().any(|area| is_one(area.kind)) {
            return None;
        }
        let frame = LocalFrame::at(tile.id.bounds().center());
        let local = |point: GeoPoint| {
            let at = Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, 0.0);
            let at = frame.to_local(at.to_ecef());
            (at.x, -at.z)
        };
        let cemeteries = tile.areas.iter().filter(|area| is_one(area.kind));
        let grounds = cemeteries.filter_map(|area| {
            let corners: Vec<Plan> = area.outline.iter().map(|c| local(c.point)).collect();
            let from = *corners.first()?;
            let next = corners.iter().cycle().skip(1);
            let longest = corners
                .iter()
                .zip(next)
                .map(|(a, b)| (b.0 - a.0, b.1 - a.1))
                .max_by(|a, b| hypot(a.0, a.1).total_cmp(&hypot(b.0, b.1)))?;
            let long_m = hypot(longest.0, longest.1).max(1e-6);
            Some(Ground {
                outline: Footing::new(corners),
                from,
                along: (longest.0 / long_m, longest.1 / long_m),
                soldiers: area.kind == PavedKind::SoldiersCemetery,
            })
        });
        let grounds: Vec<Ground> = grounds.collect();
        let mut paths = Vec::new();
        for path in tile.roads.iter().filter(|r| r.kind == RoadKind::Path) {
            let half_m = f64::from(path.width_m) * 0.5;
            paths.extend(path.points.windows(2).filter_map(|pair| match pair {
                [a, b] => Some((local(a.point), local(b.point), half_m)),
                _ => None,
            }));
        }
        let things = tile.standing.iter().map(|thing| {
            let (long, deep, _) = thing.kind.size_m();
            (local(thing.point), hypot(long, deep) * 0.5)
        });
        Some(Self {
            things: things.collect(),
            id: tile.id,
            clear: Clear::new(tile, &local),
            frame,
            grounds,
            paths,
        })
    }

    /// The squares that have some of their graves within so many metres of a place, each with
    /// how far its middle is, in metres. Heights do not count.
    pub fn squares_near(&self, place: Geodetic, within_m: f64) -> Vec<(BurialSquare, f64)> {
        let at = Geodetic::new(place.latitude_rad, place.longitude_rad, 0.0);
        let at = self.frame.to_local(at.to_ecef());
        let at = (at.x, -at.z);
        let mut near = Vec::new();
        let reach = (within_m / BURIAL_SQUARE_M).ceil() as i32 + 1;
        for (number, ground) in self.grounds.iter().enumerate() {
            let (along_m, across_m) = ground.turned(at);
            let square = |m: f64| (m / BURIAL_SQUARE_M).floor() as i32;
            for column in square(along_m) - reach..=square(along_m) + reach {
                for row in square(across_m) - reach..=square(across_m) + reach {
                    let middle = |square: i32| (f64::from(square) + 0.5) * BURIAL_SQUARE_M;
                    let middle = (middle(column), middle(row));
                    let away_m = hypot(middle.0 - along_m, middle.1 - across_m);
                    if away_m < within_m && ground.is_touched(middle) {
                        near.push(((number, column, row), away_m));
                    }
                }
            }
        }
        near
    }

    /// The stones of a square that are in this tile. Everybody comes to the same ones.
    pub fn stones(&self, (number, column, row): BurialSquare) -> Vec<Headstone> {
        let Some(ground) = self.grounds.get(number) else {
            return Vec::new();
        };
        let apart_m = if ground.soldiers {
            SOLDIERS_APART_M
        } else {
            APART_M
        };
        // Every place in the rows whose number lies in the square.
        let numbers = |square: i32, apart_m: f64| {
            let first = f64::from(square) * BURIAL_SQUARE_M / apart_m;
            let last = f64::from(square + 1) * BURIAL_SQUARE_M / apart_m;
            first.ceil() as i32..last.ceil() as i32
        };
        let middle = ground.place(
            (f64::from(column) + 0.5) * BURIAL_SQUARE_M,
            (f64::from(row) + 0.5) * BURIAL_SQUARE_M,
        );
        let paths: Vec<&(Plan, Plan, f64)> = self
            .paths
            .iter()
            .filter(|(a, b, half_m)| within_of_stretch(middle, *a, *b, half_m + BURIAL_SQUARE_M))
            .collect();
        let things: Vec<&(Plan, f64)> = (self.things.iter())
            .filter(|(at, reach_m)| {
                hypot(at.0 - middle.0, at.1 - middle.1) < reach_m + BURIAL_SQUARE_M
            })
            .collect();
        let mut stones = Vec::new();
        for line in numbers(row, apart_m.1) {
            for place in numbers(column, apart_m.0) {
                let seed = (i64::from(line) << 32 ^ i64::from(place)) as u64;
                let mut rng = SeededRng::new(seed);
                let drawn = [rng.next_f64(), rng.next_f64(), rng.next_f64()];
                let mut at = (f64::from(place) * apart_m.0, f64::from(line) * apart_m.1);
                if !ground.soldiers {
                    if drawn[0] > TAKEN_SHARE {
                        continue;
                    }
                    at.0 += (drawn[1] - 0.5) * 2.0 * ASKEW_M;
                    at.1 += (drawn[2] - 0.5) * 2.0 * ASKEW_M;
                }
                let at = ground.place(at.0, at.1);
                let is_free = ground.outline.holds(at)
                    && self.clear.with_room(at, None, FROM_ROADS_M, FROM_TREES_M)
                    && (things.iter()).all(|(thing, reach_m)| {
                        hypot(thing.0 - at.0, thing.1 - at.1) > reach_m + FROM_THINGS_M
                    })
                    && !paths
                        .iter()
                        .any(|(a, b, half_m)| within_of_stretch(at, *a, *b, half_m + FROM_PATHS_M));
                if !is_free {
                    continue;
                }
                let there = self.frame.to_world(DVec3::new(at.0, 0.0, -at.1));
                let there = Geodetic::from_ecef(there);
                let (north, east) = (there.latitude_rad, there.longitude_rad);
                if TileId::containing(self.id.level, north, east) != self.id {
                    continue;
                }
                stones.push(ground.stone(
                    GeoPoint::new(east.to_degrees(), north.to_degrees()),
                    &mut rng,
                ));
            }
        }
        stones
    }

    /// A mesh of stones, each with the height of the ground under it, in metres above the
    /// ellipsoid. Seen from `far` off a stone is only its front.
    pub fn mesh(&self, stones: &[(Headstone, f64)], far: bool) -> BuiltMesh {
        let mut mesh = BuiltMesh::new(&BuiltTile::empty(self.id));
        for (stone, ground_m) in stones {
            let mut kit = Kit {
                mesh: &mut mesh,
                site: Site::at(stone.point, *ground_m),
                along: stone.faces,
            };
            stone.stands(&mut kit, far);
        }
        mesh
    }
}

impl Ground {
    /// A place by how far it is along the rows and across them, in metres.
    fn place(&self, along_m: f64, across_m: f64) -> Plan {
        (
            self.from.0 + self.along.0 * along_m - self.along.1 * across_m,
            self.from.1 + self.along.1 * along_m + self.along.0 * across_m,
        )
    }

    /// The other way about.
    fn turned(&self, at: Plan) -> Plan {
        let (x, y) = (at.0 - self.from.0, at.1 - self.from.1);
        (
            x * self.along.0 + y * self.along.1,
            y * self.along.0 - x * self.along.1,
        )
    }

    /// Whether some of a square round a middle is in it, looked at in a few places.
    fn is_touched(&self, middle: Plan) -> bool {
        let steps = [-0.5, -0.25, 0.0, 0.25, 0.5];
        steps.iter().any(|x| {
            steps.iter().any(|y| {
                let at = self.place(
                    middle.0 + x * BURIAL_SQUARE_M,
                    middle.1 + y * BURIAL_SQUARE_M,
                );
                self.outline.holds(at)
            })
        })
    }

    fn stone(&self, point: GeoPoint, rng: &mut SeededRng) -> Headstone {
        // They look across the rows.
        let faces = (-self.along.1, self.along.0);
        if self.soldiers {
            return Headstone {
                point,
                faces,
                look: Look::Soldier,
                scale: 1.0,
                color: MARBLE,
            };
        }
        let look = match rng.next_f64() {
            share if share < 0.38 => Look::Slab,
            share if share < 0.62 => Look::Block,
            share if share < 0.95 => Look::Plate,
            _ => Look::Pillar,
        };
        Headstone {
            point,
            faces,
            look,
            scale: rng.range(0.8, 1.2),
            color: GRANITES[rng.index(GRANITES.len())],
        }
    }
}

impl Headstone {
    fn stands(&self, kit: &mut Kit<'_>, far: bool) {
        let color = linear(self.color, 1.0);
        let by = |m: f64| m * self.scale;
        match self.look {
            Look::Soldier => slab(kit, (0.33, 0.6, 0.1), 0.05, color, far),
            Look::Slab => slab(kit, (by(0.62), by(0.85), 0.14), by(0.12), color, far),
            Look::Block => {
                slab(kit, (by(0.85), by(0.62), 0.24), 0.0, color, far);
                if !far {
                    let (wide, thick) = (by(0.85) * 0.5 + 0.1, 0.22);
                    kit.block(
                        (-thick, -wide, -DEEP_M),
                        (thick, wide, 0.12),
                        linear(self.color, 0.85),
                    );
                }
            }
            Look::Plate => {
                // Nothing of it is seen from far off.
                if !far {
                    kit.block((-0.17, -0.3, -DEEP_M), (0.17, 0.3, 0.05), color);
                }
            }
            Look::Pillar => {
                let high = by(1.7);
                let (foot, top) = (0.2, 0.12);
                let corner = |half: f64, x: f64, y: f64, up: f64| (x * half, y * half, up);
                for (x, y) in [(1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0)] {
                    let (nx, ny) = (-y, x);
                    kit.face(
                        [
                            corner(foot, x, y, -DEEP_M),
                            corner(foot, nx, ny, -DEEP_M),
                            corner(top, nx, ny, high),
                            corner(top, x, y, high),
                        ],
                        color,
                    );
                    let tip = (0.0, 0.0, high + 0.14);
                    kit.face(
                        [corner(top, x, y, high), corner(top, nx, ny, high), tip, tip],
                        color,
                    );
                }
            }
        }
    }
}

/// An upright slab so wide, so high and so thick, whose top is rounded by so much, in metres.
fn slab(
    kit: &mut Kit<'_>,
    (wide_m, high_m, thick_m): (f64, f64, f64),
    round_m: f64,
    color: [f32; 4],
    far: bool,
) {
    let (half, deep) = (wide_m * 0.5, thick_m * 0.5);
    let side_m = high_m - round_m;
    if far {
        kit.sheet(
            [
                (0.0, -half, 0.0),
                (0.0, half, 0.0),
                (0.0, half * 0.8, high_m),
                (0.0, -half * 0.8, high_m),
            ],
            color,
        );
        return;
    }
    // The front, from its left foot round to its right one.
    let edge = [
        (-half, -DEEP_M),
        (-half, side_m),
        (-half * 0.5, side_m + round_m * 0.8),
        (half * 0.5, side_m + round_m * 0.8),
        (half, side_m),
        (half, -DEEP_M),
    ];
    for (front, turn) in [(deep, false), (-deep, true)] {
        let at = |index: usize| {
            let (left, up) = edge[index];
            (front, left, up)
        };
        for corners in [[0, 5, 4, 1], [1, 4, 3, 2]] {
            let mut corners = corners.map(at);
            if turn {
                corners.reverse();
            }
            kit.face(corners, color);
        }
    }
    for pair in edge.windows(2) {
        let [(from, low), (to, high)] = pair else {
            continue;
        };
        kit.face(
            [
                (-deep, *from, *low),
                (deep, *from, *low),
                (deep, *to, *high),
                (-deep, *to, *high),
            ],
            color,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::tests::sample;
    use crate::tile::{PavedArea, RoadPoint};
    use ow_math::Vec3;

    fn cemetery(kind: PavedKind) -> BuiltTile {
        let mut tile = sample();
        tile.trees.clear();
        tile.buildings.clear();
        let bounds = tile.id.bounds();
        let corner = |east: f64, north: f64| RoadPoint {
            point: GeoPoint::new(
                (bounds.west_rad + (bounds.east_rad - bounds.west_rad) * east).to_degrees(),
                (bounds.south_rad + (bounds.north_rad - bounds.south_rad) * north).to_degrees(),
            ),
            height_m: 30.0,
        };
        // Half of it lies in the next tile.
        tile.areas = vec![PavedArea {
            kind,
            outline: vec![
                corner(0.8, 0.4),
                corner(1.2, 0.4),
                corner(1.2, 0.6),
                corner(0.8, 0.6),
            ],
        }];
        tile
    }

    fn all(tile: &BuiltTile) -> (Burials, Vec<Headstone>) {
        let burials = Burials::of(tile).unwrap();
        let middle = tile.areas[0].outline[2].point;
        let middle = Geodetic::from_degrees(middle.latitude_deg, middle.longitude_deg, 0.0);
        let squares = burials.squares_near(middle, 2_000.0);
        let stones = squares.iter().flat_map(|(at, _)| burials.stones(*at));
        let stones = stones.collect();
        (burials, stones)
    }

    #[test]
    fn stones_stand_in_the_cemetery_and_once_in_the_tile_they_are_in() {
        for kind in [PavedKind::Cemetery, PavedKind::SoldiersCemetery] {
            let mut tile = cemetery(kind);
            tile.roads.clear();
            let (_, stones) = all(&tile);
            assert!(stones.len() > 1_000, "{kind:?} {}", stones.len());
            let edge = tile.id.bounds();
            for stone in &stones {
                let (east, north) = (stone.point.longitude_deg, stone.point.latitude_deg);
                assert!(edge.contains(north.to_radians(), east.to_radians()));
            }
            assert_eq!(all(&tile).1, stones);
        }
        assert!(Burials::of(&sample()).is_none());
    }

    #[test]
    fn no_stone_stands_in_a_tomb() {
        let mut tile = cemetery(PavedKind::Cemetery);
        tile.roads.clear();
        tile.standing.clear();
        let (_, before) = all(&tile);
        let point = before[before.len() / 2].point;
        tile.standing.push(crate::tile::Standing {
            kind: crate::FittingKind::Outdoor(crate::OutdoorKind::Mausoleum),
            point,
            base_m: 30.0,
            heading_rad: Some(0.0),
        });
        let (_, after) = all(&tile);
        let gone = before.len() - after.len();
        assert!((1..12).contains(&gone), "{gone}");
        assert!(after.iter().all(|stone| stone.point != point));
    }

    #[test]
    fn a_stone_stands_on_its_ground_and_is_simpler_from_afar() {
        let tile = cemetery(PavedKind::Cemetery);
        let (burials, stones) = all(&tile);
        let stones: Vec<(Headstone, f64)> = stones.iter().map(|s| (*s, 40.0)).collect();
        let (near, far) = (burials.mesh(&stones, false), burials.mesh(&stones, true));
        assert!(far.triangle_count() * 3 < near.triangle_count());
        for at in &near.positions {
            let at = near.center + Vec3::from_array(*at).as_dvec3();
            let up_m = Geodetic::from_ecef(at).height_m - 40.0;
            assert!((-0.4..2.4).contains(&up_m), "{up_m}");
        }
    }
}
