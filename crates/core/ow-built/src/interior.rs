//! What stands in the rooms of a house somebody lives in.
//!
//! The map knows nothing of it, so it is ours: a bed, a wardrobe, a kitchen
//! counter and a table, each with its back to a wall with room for it, the
//! same for everybody who holds the same tile. They are solid.

use crate::mesh::{BuiltMesh, Site, linear};
use ow_math::polygon::holds_point;

/// A place in metres east and north of a building's first corner.
type Plan = (f64, f64);

/// A piece of furniture.
struct Piece {
    /// Along the wall, out from it, and up, in metres.
    size_m: (f64, f64, f64),
    /// How far its back is from the inside of the wall, in metres.
    off_wall_m: f64,
    /// Its colour, as sRGB.
    color: [u8; 3],
}

/// What a home has, the first the farthest from its door.
const PIECES: [Piece; 4] = [
    // A bed, its head to the wall.
    Piece {
        size_m: (1.5, 2.0, 0.5),
        off_wall_m: 0.02,
        color: [150, 172, 190],
    },
    // A wardrobe.
    Piece {
        size_m: (1.6, 0.6, 2.0),
        off_wall_m: 0.02,
        color: [118, 84, 56],
    },
    // A kitchen counter.
    Piece {
        size_m: (2.4, 0.6, 0.9),
        off_wall_m: 0.02,
        color: [214, 210, 200],
    },
    // A table.
    Piece {
        size_m: (1.4, 0.8, 0.75),
        off_wall_m: 1.0,
        color: [166, 120, 74],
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
type Standing = [Plan; 4];

fn apart(a: Plan, b: Plan) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// The middle of a piece and how far its corners are from it.
fn round(corners: &Standing) -> (Plan, f64) {
    let middle = (
        f64::midpoint(corners[0].0, corners[2].0),
        f64::midpoint(corners[0].1, corners[2].1),
    );
    (middle, apart(middle, corners[0]))
}

/// Where the pieces stand in a room whose walls' insides are `thick_m` in
/// from `corners`, which run counter-clockwise, with the middle of its door at
/// `door`.
fn places(corners: &[Plan], door: Plan, thick_m: f64) -> Vec<(&'static Piece, Standing)> {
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
    for piece in &PIECES {
        let (wide, deep, _) = piece.size_m;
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

/// Adds the furniture of a home to its building's mesh. Its floor is
/// `floor_m` above the building's base.
pub(crate) fn furnish(
    mesh: &mut BuiltMesh,
    site: &Site,
    corners: &[Plan],
    door: Plan,
    (floor_m, thick_m): (f64, f64),
) {
    for (piece, foot) in places(corners, door, thick_m) {
        let color = linear(piece.color, 1.0);
        let top_m = floor_m + piece.size_m.2;
        let at = |index: usize, up: f64| {
            let (east, north) = foot[index % foot.len()];
            site.world(east, north, up)
        };
        for side in 0..foot.len() {
            mesh.quad(
                [
                    at(side, floor_m),
                    at(side + 1, floor_m),
                    at(side + 1, top_m),
                    at(side, top_m),
                ],
                color,
            );
        }
        mesh.quad(
            [at(0, top_m), at(1, top_m), at(2, top_m), at(3, top_m)],
            color,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_house_is_furnished_and_the_way_in_is_clear() {
        let room = [(0.0, 0.0), (12.0, 0.0), (12.0, 9.0), (0.0, 9.0)];
        let door = (4.0, 0.0);
        let stand = places(&room, door, 0.12);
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
        let stand = places(&bent, (8.0, 0.0), 0.12);
        assert!(!stand.is_empty());
        for (_, corners) in &stand {
            assert!(corners.iter().all(|corner| holds_point(&bent, *corner)));
        }
        let cupboard = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)];
        assert!(places(&cupboard, (1.0, 0.0), 0.12).is_empty());
    }
}
