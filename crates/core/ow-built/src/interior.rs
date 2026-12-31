//! What stands in the rooms of a house somebody lives in.
//!
//! The map knows nothing of it, so it is ours: a bed, a wardrobe, a kitchen
//! counter, a table, a sofa and a bookcase, each with its back to a wall with room for it, the
//! same for everybody who holds the same tile. They are solid.

use crate::finish::{add_picture, add_rug};
use crate::home::Placed;
use crate::mesh::{BuiltMesh, Hole, Site, linear};
use ow_math::hypot;
use ow_math::polygon::holds_point;
use ow_props::Prop;

/// A place in metres east and north of a building's first corner.
type Plan = (f64, f64);

/// A box that is a part of a piece of furniture. Seen by whoever stands before it with its
/// wall behind it, it goes from right to left, from its back towards them, and up from the
/// floor, all in metres from the piece's right end at its back.
struct Part {
    across_m: (f64, f64),
    out_m: (f64, f64),
    up_m: (f64, f64),
    /// Its colour, as sRGB.
    color: [u8; 3],
}

/// A piece of furniture.
struct Piece {
    /// Along the wall and out from it, in metres. All its parts are within.
    size_m: (f64, f64),
    /// How far its back is from the inside of the wall, in metres.
    off_wall_m: f64,
    /// What it is to whoever walks into it.
    parts: &'static [Part],
    /// How it looks, with its main colour as sRGB.
    model: (Prop, [u8; 3]),
}

const fn part(across_m: (f64, f64), out_m: (f64, f64), up_m: (f64, f64), color: [u8; 3]) -> Part {
    Part {
        across_m,
        out_m,
        up_m,
        color,
    }
}

const PLASTER: [u8; 3] = [222, 218, 210];
const PINE: [u8; 3] = [166, 120, 74];
const WALNUT: [u8; 3] = [118, 84, 56];
const DARK_WALNUT: [u8; 3] = [84, 58, 40];
const LINEN: [u8; 3] = [232, 228, 218];
const BLANKET: [u8; 3] = [104, 138, 164];
const CUPBOARD: [u8; 3] = [214, 210, 200];
const STONE: [u8; 3] = [92, 90, 88];
const STEEL: [u8; 3] = [168, 172, 176];
const BLACK: [u8; 3] = [34, 34, 36];
const SOFA: [u8; 3] = [112, 118, 96];
const CUSHION: [u8; 3] = [136, 142, 116];

/// A bed, its head to the wall.
const BED: [Part; 7] = [
    part((0.0, 1.5), (0.0, 0.06), (0.0, 1.0), WALNUT),
    part((0.0, 1.5), (0.06, 2.0), (0.0, 0.26), WALNUT),
    part((0.04, 1.46), (0.06, 1.96), (0.26, 0.46), LINEN),
    part((0.02, 1.48), (0.62, 1.98), (0.28, 0.52), BLANKET),
    part((0.02, 1.48), (0.62, 0.86), (0.52, 0.55), LINEN),
    part((0.12, 0.7), (0.12, 0.5), (0.46, 0.58), LINEN),
    part((0.8, 1.38), (0.12, 0.5), (0.46, 0.58), LINEN),
];
/// A wardrobe with two doors.
const WARDROBE: [Part; 5] = [
    part((0.0, 1.6), (0.0, 0.56), (0.0, 2.0), DARK_WALNUT),
    part((0.03, 0.79), (0.56, 0.59), (0.1, 1.96), WALNUT),
    part((0.81, 1.57), (0.56, 0.59), (0.1, 1.96), WALNUT),
    part((0.72, 0.75), (0.59, 0.6), (0.95, 1.15), STEEL),
    part((0.85, 0.88), (0.59, 0.6), (0.95, 1.15), STEEL),
];
/// A kitchen counter with a hob and a sink, and cupboards over it.
const KITCHEN: [Part; 12] = [
    part((0.0, 2.4), (0.0, 0.54), (0.0, 0.86), WALNUT),
    part((0.0, 2.4), (0.0, 0.6), (0.86, 0.9), STONE),
    part((0.02, 0.59), (0.54, 0.57), (0.1, 0.84), CUPBOARD),
    part((0.61, 1.19), (0.54, 0.57), (0.1, 0.84), CUPBOARD),
    part((1.21, 1.79), (0.54, 0.57), (0.1, 0.84), STEEL),
    part((1.81, 2.38), (0.54, 0.57), (0.1, 0.84), CUPBOARD),
    part((1.24, 1.76), (0.08, 0.52), (0.9, 0.91), BLACK),
    part((0.3, 0.86), (0.12, 0.5), (0.9, 0.905), STEEL),
    part((0.56, 0.59), (0.05, 0.08), (0.9, 1.15), STEEL),
    part((0.56, 0.59), (0.08, 0.24), (1.12, 1.15), STEEL),
    part((0.0, 1.19), (0.0, 0.32), (1.45, 2.1), CUPBOARD),
    part((1.8, 2.4), (0.0, 0.32), (1.45, 2.1), CUPBOARD),
];
/// A small bathroom of its own walls: those, a shower with its screen, a basin and a toilet.
const BATHROOM: [Part; 12] = [
    part((0.0, 0.08), (0.0, 1.9), (0.0, 2.15), PLASTER),
    part((2.22, 2.3), (0.0, 1.9), (0.0, 2.15), PLASTER),
    part((0.08, 0.3), (1.82, 1.9), (0.0, 2.15), PLASTER),
    part((1.1, 2.22), (1.82, 1.9), (0.0, 2.15), PLASTER),
    part((0.3, 1.1), (1.82, 1.9), (2.0, 2.15), PLASTER),
    part((0.0, 2.3), (0.0, 1.9), (2.15, 2.2), PLASTER),
    part((0.21, 0.59), (0.01, 0.2), (0.0, 0.81), CUPBOARD),
    part((0.21, 0.59), (0.2, 0.63), (0.0, 0.43), CUPBOARD),
    part((0.72, 1.27), (0.01, 0.41), (0.72, 0.84), CUPBOARD),
    part((0.9, 1.1), (0.07, 0.27), (0.0, 0.72), CUPBOARD),
    part((1.42, 2.22), (0.0, 0.81), (0.0, 0.09), CUPBOARD),
    part((1.39, 1.41), (0.0, 0.81), (0.08, 1.92), STEEL),
];
/// A table with a bowl on it.
const TABLE: [Part; 6] = [
    part((0.0, 1.4), (0.0, 0.8), (0.71, 0.75), PINE),
    part((0.05, 0.11), (0.05, 0.11), (0.0, 0.71), PINE),
    part((1.29, 1.35), (0.05, 0.11), (0.0, 0.71), PINE),
    part((1.29, 1.35), (0.69, 0.75), (0.0, 0.71), PINE),
    part((0.05, 0.11), (0.69, 0.75), (0.0, 0.71), PINE),
    part((0.58, 0.82), (0.28, 0.52), (0.75, 0.83), BLANKET),
];
/// A sofa.
const COUCH: [Part; 6] = [
    part((0.0, 1.9), (0.0, 0.22), (0.08, 0.82), SOFA),
    part((0.0, 1.9), (0.22, 0.85), (0.08, 0.28), SOFA),
    part((0.0, 0.18), (0.22, 0.85), (0.28, 0.6), SOFA),
    part((1.72, 1.9), (0.22, 0.85), (0.28, 0.6), SOFA),
    part((0.2, 0.94), (0.22, 0.84), (0.28, 0.44), CUSHION),
    part((0.96, 1.7), (0.22, 0.84), (0.28, 0.44), CUSHION),
];
/// A bookcase with some books in it.
const BOOKCASE: [Part; 14] = [
    part((0.0, 1.0), (0.0, 0.03), (0.0, 1.8), DARK_WALNUT),
    part((0.0, 0.03), (0.03, 0.3), (0.0, 1.8), WALNUT),
    part((0.97, 1.0), (0.03, 0.3), (0.0, 1.8), WALNUT),
    part((0.03, 0.97), (0.03, 0.3), (0.0, 0.08), WALNUT),
    part((0.03, 0.97), (0.03, 0.29), (0.48, 0.51), WALNUT),
    part((0.03, 0.97), (0.03, 0.29), (0.91, 0.94), WALNUT),
    part((0.03, 0.97), (0.03, 0.29), (1.34, 1.37), WALNUT),
    part((0.03, 0.97), (0.03, 0.3), (1.77, 1.8), WALNUT),
    part((0.06, 0.4), (0.05, 0.25), (0.51, 0.8), [142, 52, 46]),
    part((0.4, 0.7), (0.05, 0.22), (0.51, 0.76), [44, 78, 112]),
    part((0.3, 0.8), (0.05, 0.24), (0.94, 1.2), [58, 104, 82]),
    part((0.8, 0.95), (0.05, 0.2), (0.94, 1.24), [206, 166, 72]),
    part((0.06, 0.34), (0.05, 0.23), (1.37, 1.63), [222, 214, 196]),
    part((0.55, 0.85), (0.05, 0.28), (0.08, 0.36), [120, 92, 66]),
];

/// Which storey of a home a room is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Story {
    /// The only one.
    All,
    /// The one with the front door, with others over it.
    Ground,
    /// One over that.
    Upper,
}

impl Story {
    /// What stands there, the first the farthest from the door.
    fn pieces(self) -> impl Iterator<Item = &'static Piece> {
        let numbers: &[usize] = match self {
            Self::All => &[0, 2, 6, 1, 3, 4, 5],
            Self::Ground => &[2, 3, 4, 5],
            Self::Upper => &[0, 6, 1, 5],
        };
        numbers.iter().filter_map(|number| PIECES.get(*number))
    }
}

/// What a home has, the first the farthest from its door.
const PIECES: [Piece; 7] = [
    Piece {
        size_m: (1.5, 2.0),
        off_wall_m: 0.02,
        parts: &BED,
        model: (Prop::Bed, BLANKET),
    },
    Piece {
        size_m: (1.6, 0.6),
        off_wall_m: 0.02,
        parts: &WARDROBE,
        model: (Prop::Wardrobe, WALNUT),
    },
    Piece {
        size_m: (2.4, 0.6),
        off_wall_m: 0.02,
        parts: &KITCHEN,
        model: (Prop::Kitchen, CUPBOARD),
    },
    Piece {
        size_m: (1.4, 0.8),
        off_wall_m: 1.0,
        parts: &TABLE,
        model: (Prop::DiningTable, PINE),
    },
    Piece {
        size_m: (1.9, 0.85),
        off_wall_m: 0.05,
        parts: &COUCH,
        model: (Prop::Couch, SOFA),
    },
    Piece {
        size_m: (1.0, 0.3),
        off_wall_m: 0.02,
        parts: &BOOKCASE,
        model: (Prop::Bookcase, WALNUT),
    },
    Piece {
        size_m: (2.3, 1.9),
        off_wall_m: 0.0,
        parts: &BATHROOM,
        model: (Prop::Bathroom, PLASTER),
    },
];
/// How far from the middle of the door the nearest point of anything is, in
/// metres, so that nobody walks into it as they come in.
const CLEAR_OF_DOOR_M: f64 = 1.8;
/// The least room between one thing and another, and from a thing to a wall it
/// does not stand against, in metres.
const APART_M: f64 = 0.7;
/// How near a wall a corner may be, in metres.
const CLEAR_OF_WALL_M: f64 = 0.01;
/// The least length of wall with a place for something, in metres.
const LEAST_WALL_M: f64 = 1.8;
/// How many places along a wall are tried.
const PLACES: usize = 5;

/// Where a piece stands: its corners, counter-clockwise from above.
pub(crate) type Standing = [Plan; 4];

fn apart(a: Plan, b: Plan) -> f64 {
    hypot(a.0 - b.0, a.1 - b.1)
}

/// The middle of a piece and how far its corners are from it.
fn round(corners: &Standing) -> (Plan, f64) {
    let middle = (
        f64::midpoint(corners[0].0, corners[2].0),
        f64::midpoint(corners[0].1, corners[2].1),
    );
    (middle, apart(middle, corners[0]))
}

/// Whether two pieces of floor with four corners each touch: there is no side of either with all
/// of the other beyond it.
pub(crate) fn touch(a: &Standing, b: &Standing) -> bool {
    let is_beyond = |of: &Standing, other: &Standing| {
        (0..of.len()).any(|side| {
            let (from, to) = (of[side], of[(side + 1) % of.len()]);
            let out = (to.1 - from.1, from.0 - to.0);
            let over = |at: &Plan| (at.0 - from.0) * out.0 + (at.1 - from.1) * out.1;
            // The corners of either may run either way round.
            let own = over(&of[(side + 2) % of.len()]);
            other.iter().all(|at| over(at) * own <= 0.0)
        })
    };
    !is_beyond(a, b) && !is_beyond(b, a)
}

/// Where the pieces stand in a room whose walls' insides are `thick_m` in
/// from `corners`, which run counter-clockwise, with the middle of its door at
/// `door` and nothing on what is `taken`.
fn places(
    (corners, door, taken): (&[Plan], Plan, &[Standing]),
    story: Story,
    thick_m: f64,
) -> Vec<(&'static Piece, Standing)> {
    let mut walls: Vec<(Plan, Plan, f64)> = corners
        .iter()
        .zip(corners.iter().cycle().skip(1))
        .filter_map(|(from, to)| {
            let length_m = apart(*from, *to);
            let along = ((to.0 - from.0) / length_m, (to.1 - from.1) / length_m);
            (length_m >= LEAST_WALL_M).then_some((*from, along, length_m))
        })
        .collect();
    let middle = |(from, along, length_m): &(Plan, Plan, f64)| {
        let half = length_m / 2.0;
        (from.0 + along.0 * half, from.1 + along.1 * half)
    };
    walls.sort_by(|a, b| apart(middle(b), door).total_cmp(&apart(middle(a), door)));
    let mut stand: Vec<(&'static Piece, Standing)> = Vec::new();
    for piece in story.pieces() {
        let (wide, deep) = piece.size_m;
        let back = thick_m + piece.off_wall_m;
        let found = walls.iter().find_map(|(from, along, length_m)| {
            let inward = (-along.1, along.0);
            let least = thick_m + wide / 2.0 + CLEAR_OF_WALL_M;
            let room = length_m - 2.0 * least;
            if room < 0.0 {
                return None;
            }
            (0..PLACES).find_map(|place| {
                let at = least + room * place as f64 / (PLACES - 1) as f64;
                let corner = |aside: f64, out: f64| {
                    (
                        from.0 + along.0 * (at + aside) + inward.0 * out,
                        from.1 + along.1 * (at + aside) + inward.1 * out,
                    )
                };
                let half = wide / 2.0;
                let corners_of = [
                    corner(-half, back),
                    corner(half, back),
                    corner(half, back + deep),
                    corner(-half, back + deep),
                ];
                let (middle, reach) = round(&corners_of);
                // There is room to walk past the front of it.
                let front = [
                    corner(-half, back + deep + APART_M),
                    corner(half, back + deep + APART_M),
                ];
                let fits = corners_of
                    .iter()
                    .chain(&front)
                    .all(|corner| holds_point(corners, *corner));
                let clear = apart(middle, door) > CLEAR_OF_DOOR_M + reach
                    && !taken.iter().any(|taken| touch(taken, &corners_of))
                    && stand.iter().all(|(_, other)| {
                        let (there, far) = round(other);
                        apart(middle, there) > reach + far + APART_M / 2.0
                    });
                (fits && clear).then_some(corners_of)
            })
        });
        stand.extend(found.map(|corners| (piece, corners)));
    }
    stand
}

/// The same by what each piece is, with how wide and how deep it is, in metres.
pub(crate) fn standing(
    room: (&[Plan], Plan, &[Standing]),
    story: Story,
    thick_m: f64,
) -> impl Iterator<Item = (Prop, Plan, Standing)> {
    let stand = places(room, story, thick_m).into_iter();
    stand.map(|(piece, corners)| (piece.model.0, piece.size_m, corners))
}

/// What a room is drawn with for whoever sees it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Seen<'a> {
    /// The holes in the insides of the walls, each with a place on its wall and one metre along
    /// that.
    pub(crate) holes: &'a [(Plan, Plan, Hole)],
    /// Whether there are rugs and pictures.
    pub(crate) is_finished: bool,
}

/// Adds the furniture of a room of a home to its building's mesh. The room has these corners, the
/// place people come in by, and floor that is taken. Its floor is `floor_m` above the building's
/// base. It is drawn with models where it is `seen`, and is boxes to what is stopped by it.
pub(crate) fn furnish(
    mesh: &mut BuiltMesh,
    site: &Site,
    room: (&[Plan], Plan, &[Standing]),
    story: Story,
    (floor_m, thick_m): (f64, f64),
    seen: Option<Seen<'_>>,
) {
    let stand = places(room, story, thick_m);
    let all: Vec<Standing> = stand.iter().map(|(_, corners)| *corners).collect();
    for (piece, [back_at, end, _, front]) in stand {
        let (wide, deep) = piece.size_m;
        let along = ((end.0 - back_at.0) / wide, (end.1 - back_at.1) / wide);
        let into = ((front.0 - back_at.0) / deep, (front.1 - back_at.1) / deep);
        if let Some(seen) = seen {
            let (model, color) = piece.model;
            // From the middle of its foot to the right of whoever stands before it is the way
            // along the wall, and the way back is the way to the wall.
            let place = |[right, up, back]: [f32; 3]| {
                let across = f64::from(right) + wide * 0.5;
                let out = deep * 0.5 - f64::from(back);
                site.world(
                    back_at.0 + along.0 * across + into.0 * out,
                    back_at.1 + along.1 * across + into.1 * out,
                    floor_m + f64::from(up),
                )
            };
            mesh.model(&model.solid(linear(color, 1.0)), &place);
            let placed = |out_m: f64| Placed {
                foot: (back_at.0 + into.0 * out_m, back_at.1 + into.1 * out_m),
                along,
                into,
            };
            if seen.is_finished && model == Prop::Couch {
                let (corners, _, taken) = room;
                add_rug(mesh, site, &placed(0.0), (wide, deep, floor_m), |(x, y)| {
                    let at = (
                        back_at.0 + along.0 * x + into.0 * y,
                        back_at.1 + along.1 * x + into.1 * y,
                    );
                    let is_in = |other: &Standing| holds_point(other, at);
                    holds_point(corners, at) && !taken.iter().chain(&all).any(is_in)
                });
            }
            if seen.is_finished && matches!(model, Prop::Couch | Prop::Bed) {
                let on_wall = placed(-piece.off_wall_m);
                add_picture(mesh, site, &on_wall, (wide, floor_m), seen.holes);
            }
            continue;
        }
        for part in piece.parts {
            let color = linear(part.color, 1.0);
            let (low, high) = (floor_m + part.up_m.0, floor_m + part.up_m.1);
            let foot = [
                (part.across_m.0, part.out_m.0),
                (part.across_m.1, part.out_m.0),
                (part.across_m.1, part.out_m.1),
                (part.across_m.0, part.out_m.1),
            ];
            let at = |index: usize, up: f64| {
                let (across, out) = foot[index % foot.len()];
                site.world(
                    back_at.0 + along.0 * across + into.0 * out,
                    back_at.1 + along.1 * across + into.1 * out,
                    up,
                )
            };
            for side in 0..foot.len() {
                mesh.quad(
                    [
                        at(side, low),
                        at(side + 1, low),
                        at(side + 1, high),
                        at(side, high),
                    ],
                    color,
                );
            }
            mesh.quad([at(0, high), at(1, high), at(2, high), at(3, high)], color);
            // Some hang over the floor and are seen from below.
            if part.up_m.0 > 1.0 {
                mesh.quad([at(3, low), at(2, low), at(1, low), at(0, low)], color);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_part_is_within_its_piece_and_has_a_size() {
        for piece in &PIECES {
            for part in piece.parts {
                for ((from, to), most) in [
                    (part.across_m, piece.size_m.0),
                    (part.out_m, piece.size_m.1),
                    (part.up_m, 2.2),
                ] {
                    assert!(from >= 0.0 && from < to && to <= most, "{from} to {to}");
                }
            }
        }
    }

    #[test]
    fn a_piece_looks_as_large_as_it_is_to_walk_into() {
        for piece in &PIECES {
            let size = piece.model.0.size_m();
            let high_m = piece.parts.iter().map(|part| part.up_m.1);
            let high_m = high_m.fold(0.0, f64::max);
            let (wide, deep) = piece.size_m;
            for (is, says) in [(size.x, wide), (size.y, high_m), (size.z, deep)] {
                assert!(
                    (f64::from(is) - says).abs() < 0.1,
                    "{:?}: {is} for {says}",
                    piece.model
                );
            }
        }
    }

    #[test]
    fn a_room_is_seen_with_models_and_walked_into_as_boxes() {
        let site = Site::at(crate::tile::GeoPoint::new(-118.4986, 34.0086), 12.0);
        let room = [(0.0, 0.0), (12.0, 0.0), (12.0, 9.0), (0.0, 9.0)];
        let furnished = |sees: Option<Seen<'_>>| {
            let mut mesh = BuiltMesh::new(&crate::lights::tests::street());
            let room: (&[Plan], Plan, &[Standing]) = (&room, (4.0, 0.0), &[]);
            furnish(&mut mesh, &site, room, Story::All, (0.2, 0.12), sees);
            let (mut low, mut high) = ([f64::MAX; 3], [f64::MIN; 3]);
            let origin = site.world(0.0, 0.0, 0.0);
            let ways = [(1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0)];
            for position in &mesh.positions {
                let at = mesh.center + ow_math::Vec3::from_array(*position).as_dvec3() - origin;
                for (axis, (east, north, up)) in ways.into_iter().enumerate() {
                    let along = at.dot(site.world(east, north, up) - origin);
                    low[axis] = low[axis].min(along);
                    high[axis] = high[axis].max(along);
                }
            }
            (mesh.triangle_count(), low, high)
        };
        let (boxes, seen) = (
            furnished(None),
            furnished(Some(Seen {
                holes: &[],
                is_finished: false,
            })),
        );
        assert!(
            boxes.0 < 700 && seen.0 > 5_000,
            "{} and {}",
            boxes.0,
            seen.0
        );
        for axis in 0..3 {
            assert!(
                (boxes.1[axis] - seen.1[axis]).abs() < 1.0,
                "{boxes:?} {seen:?}"
            );
            assert!(
                (boxes.2[axis] - seen.2[axis]).abs() < 1.0,
                "{boxes:?} {seen:?}"
            );
        }
    }

    #[test]
    fn a_house_is_furnished_and_the_way_in_is_clear() {
        let room = [(0.0, 0.0), (12.0, 0.0), (12.0, 9.0), (0.0, 9.0)];
        let door = (4.0, 0.0);
        let stand = places((&room, door, &[]), Story::All, 0.12);
        assert_eq!(stand.len(), PIECES.len());
        for (_, corners) in &stand {
            assert!(corners.iter().all(|corner| holds_point(&room, *corner)));
            assert!(
                corners
                    .iter()
                    .all(|corner| apart(*corner, door) > CLEAR_OF_DOOR_M)
            );
        }
        // An L-shaped one keeps to its own rooms, and a cupboard stays empty.
        let bent = [
            (0.0, 0.0),
            (10.0, 0.0),
            (10.0, 4.0),
            (4.0, 4.0),
            (4.0, 10.0),
            (0.0, 10.0),
        ];
        let stand = places((&bent, (8.0, 0.0), &[]), Story::All, 0.12);
        assert!(!stand.is_empty());
        for (_, corners) in &stand {
            assert!(corners.iter().all(|corner| holds_point(&bent, *corner)));
        }
        let cupboard = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)];
        assert!(places((&cupboard, (1.0, 0.0), &[]), Story::All, 0.12).is_empty());
    }
}
