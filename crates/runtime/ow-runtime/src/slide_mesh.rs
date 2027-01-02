//! What a landslide leaves: stones, and the earth in a heap.

use crate::primitives::shade;
use ow_math::{SeededRng, Vec3};
use ow_port_render::MeshData;

/// How many quads a face of a stone has along each edge: an even number, for the
/// middle of a face to be a corner.
const FACE: u32 = 4;
/// How far a stone's corners are drawn in towards a ball, from 0, a box, to 1.
const ROUNDED: f32 = 0.72;
/// How far a corner may be knocked in, as a share of the way to the middle.
const KNOCKED: f32 = 0.2;
/// How many quads a heap has for each metre along its width and its depth, and
/// the fewest and the most there are along each.
const HEAP_PER_M: f32 = 1.4;
const HEAP: ((u32, u32), (u32, u32)) = ((8, 18), (6, 10));
/// How far the lumps of a heap stand out, as a share of its height.
const LUMPS: f32 = 0.16;
/// How much less far its toe reaches at the sides, as a share of its depth.
const TONGUE: f32 = 0.6;
/// How dark the damp hollows of a heap are, as a share of its colour.
const DAMP: f32 = 0.72;

/// Adds one flat triangle, so that every face shows its edges, with a colour
/// for each corner.
fn facet(mesh: &mut MeshData, corners: [Vec3; 3], colors: [[f32; 4]; 3]) {
    let [a, b, c] = corners;
    let normal = (b - a).cross(c - a).normalize_or(Vec3::Y);
    let first = mesh.positions.len() as u32;
    for (at, color) in corners.into_iter().zip(colors) {
        mesh.positions.push([at.x, at.y, at.z]);
        mesh.normals.push([normal.x, normal.y, normal.z]);
        mesh.colors.push(color);
    }
    mesh.indices.extend([first, first + 1, first + 2]);
}

/// How far a corner of the box `at` is knocked in, from 0 to 1.
fn knock(at: Vec3, seed: u64) -> f32 {
    let step = |along: f32| ((along + 1.0) * FACE as f32).round() as u64;
    let number = step(at.x) << 16 | step(at.y) << 8 | step(at.z);
    SeededRng::new(seed ^ number << 24).next_f64() as f32
}

/// Adds a stone `size` metres large whose lowest point is at `floor`.
pub(crate) fn push_stone(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    let middle = Vec3::new(0.0, floor + size.y * 0.5, 0.0);
    let faces = [
        (Vec3::X, Vec3::Y, Vec3::Z),
        (-Vec3::X, Vec3::Z, Vec3::Y),
        (Vec3::Y, Vec3::Z, Vec3::X),
        (-Vec3::Y, Vec3::X, Vec3::Z),
        (Vec3::Z, Vec3::X, Vec3::Y),
        (-Vec3::Z, Vec3::Y, Vec3::X),
    ];
    let seed = u64::from(size.x.to_bits()) << 32 | u64::from(size.z.to_bits());
    let mut rng = SeededRng::new(seed);
    for (out, u, v) in faces {
        let at = |row: u32, column: u32| {
            let along = |step: u32| step as f32 / FACE as f32 * 2.0 - 1.0;
            let on_box = out + u * along(column) + v * along(row);
            let on_ball = on_box.normalize_or(out);
            let drawn = on_box + (on_ball - on_box) * ROUNDED;
            // Corners of neighbouring faces are the same place and are knocked
            // in alike. The middle of every face still reaches the size.
            let is_middle = row * 2 == FACE && column * 2 == FACE;
            let drawn = if is_middle {
                drawn
            } else {
                drawn * (1.0 - KNOCKED * knock(on_box, seed))
            };
            middle + Vec3::new(drawn.x * size.x, drawn.y * size.y, drawn.z * size.z) * 0.5
        };
        for row in 0..FACE {
            for column in 0..FACE {
                let dyed = shade(color, rng.range(0.88, 1.08) as f32);
                let (a, b) = (at(row, column), at(row, column + 1));
                let (c, d) = (at(row + 1, column), at(row + 1, column + 1));
                facet(mesh, [a, b, d], [dyed; 3]);
                facet(mesh, [a, d, c], [dyed; 3]);
            }
        }
    }
}

/// How high a heap is at a place, as shares: `across` from -1 to 1 along its
/// width and `back` from -1 at its toe to 1.
fn heap_height(across: f32, back: f32) -> f32 {
    let side = (1.0 - across * across).max(0.0).sqrt();
    // It climbs from the toe to its crest and falls a little behind it.
    let along = if back < 0.35 {
        ((back + 1.0) / 1.35).powf(1.2)
    } else {
        1.0 - (back - 0.35) * 0.5
    };
    side.powf(0.8) * along
}

/// The rings of a hole from its outer edge to its middle: how far out each is and how high,
/// as shares of its radius and of its rim, and how much light reaches it.
const BOWL: [(f32, f32, f32); 5] = [
    (1.0, 0.0, 1.0),
    (0.86, 1.0, 1.0),
    (0.72, 0.55, 0.42),
    (0.42, 0.4, 0.2),
    (0.0, 0.4, 0.14),
];
/// How many sides a hole has, and how uneven its edge is, as a share of its radius.
const HOLE_SIDES: u32 = 18;
const HOLE_UNEVEN: f64 = 0.09;

/// Adds a hole in the ground with a rim round it, `size` metres large. It lies on the
/// ground: what looks deep about it is how little light there is at its bottom.
pub(crate) fn push_hole(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    let mut rng = SeededRng::new(0x68_6f6c65);
    let uneven: Vec<f32> = (0..HOLE_SIDES)
        .map(|_| 1.0 - (rng.next_f64() * HOLE_UNEVEN) as f32)
        .collect();
    let at = |(out, up, _): (f32, f32, f32), side: u32| {
        let turn = side as f32 / HOLE_SIDES as f32 * std::f32::consts::TAU;
        let reach = out
            * uneven
                .get((side % HOLE_SIDES) as usize)
                .copied()
                .unwrap_or(1.0);
        Vec3::new(
            turn.sin() * reach * size.x * 0.5,
            floor + up * size.y,
            turn.cos() * reach * size.z * 0.5,
        )
    };
    for pair in BOWL.windows(2) {
        let [outer, inner] = pair else { continue };
        let (lit, dark) = (shade(color, outer.2), shade(color, inner.2));
        for side in 0..HOLE_SIDES {
            let (a, b) = (at(*outer, side), at(*outer, side + 1));
            let (c, d) = (at(*inner, side), at(*inner, side + 1));
            facet(mesh, [a, b, d], [lit, lit, dark]);
            if inner.0 > 0.0 {
                facet(mesh, [a, d, c], [lit, dark, dark]);
            }
        }
    }
}

/// How far over a hole lies what shows in it, and how far the edges of rock stand out more, as
/// shares of its rim, and how much more light both get than the earth there.
const FLOOR_OVER: f32 = 0.1;
const ROCK_JUTS: f32 = 0.35;
const FLOOR_LIT: (f32, f32) = (1.1, 2.0);
/// How far from the middle of a floor of rock its faces meet, as shares of its radius, and how
/// much darker some of it is than the rest.
const ROCK_ASIDE: (f32, f32) = (0.22, -0.3);
const ROCK_DULL: f32 = 0.35;
/// The rings of the floor of a hole, as shares of how far across it is.
const FLOOR: [f32; 4] = [1.0, 0.94, 0.55, 0.0];

/// How high a hole is and how much light reaches it at a place, as shares; see [`BOWL`].
fn bowl_at(out: f32) -> (f32, f32) {
    for pair in BOWL.windows(2) {
        let [outer, inner] = pair else { continue };
        if out >= inner.0 {
            let along = ((outer.0 - out) / (outer.0 - inner.0)).clamp(0.0, 1.0);
            let of = |from: f32, to: f32| from + (to - from) * along;
            return (of(outer.1, inner.1), of(outer.2, inner.2));
        }
    }
    (0.0, 1.0)
}

/// Adds another soil, or rock, that shows lower down in a hole: `size.x` is how far across the
/// hole is, `size.y` how high its rim stands and `size.z` how far across this is, in metres.
pub(crate) fn push_hole_floor(
    mesh: &mut MeshData,
    size: Vec3,
    (floor, is_rock): (f32, bool),
    color: [f32; 4],
) {
    let share = (size.z / size.x.max(1e-3)).clamp(0.0, 1.0);
    let mut rng = SeededRng::new(0x66_6c6f_6f72);
    let (juts, lit, dull) = if is_rock {
        (ROCK_JUTS, FLOOR_LIT.1, ROCK_DULL)
    } else {
        (0.0, FLOOR_LIT.0, 0.0)
    };
    let rings: Vec<Vec<(Vec3, [f32; 4])>> = FLOOR
        .into_iter()
        .enumerate()
        .map(|(ring, out)| {
            let middle = rng.next_f64() as f32;
            // The point that all its faces meet at is not in the middle of rock.
            let aside = if is_rock && out <= 0.0 {
                (ROCK_ASIDE.0 * share, ROCK_ASIDE.1 * share)
            } else {
                (0.0, 0.0)
            };
            (0..HOLE_SIDES)
                .map(|side| {
                    let turn = side as f32 / HOLE_SIDES as f32 * std::f32::consts::TAU;
                    let uneven = 1.0 - (rng.next_f64() * HOLE_UNEVEN * 2.0) as f32;
                    let reach = match ring {
                        0 | 1 => out * share * uneven,
                        // Rock breaks along lines of its own.
                        2 if is_rock => out * share * rng.range(0.5, 1.35) as f32,
                        _ => out * share,
                    };
                    let (up, light) = bowl_at(reach);
                    let jut = if out > 0.0 {
                        rng.next_f64() as f32
                    } else {
                        middle
                    };
                    // Its edge goes into the earth round it.
                    let up = if ring == 0 {
                        0.0
                    } else {
                        up + FLOOR_OVER + jut * juts
                    };
                    let at = Vec3::new(
                        (turn.sin() * reach + aside.0) * size.x * 0.5,
                        floor + up * size.y,
                        (turn.cos() * reach + aside.1) * size.x * 0.5,
                    );
                    let light = light * lit * (1.0 - jut * dull);
                    (at, shade(color, light.min(1.0)))
                })
                .collect()
        })
        .collect();
    for pair in rings.windows(2) {
        let [outer, inner] = pair else { continue };
        let along = outer.iter().zip(outer.iter().cycle().skip(1));
        let above = inner.iter().zip(inner.iter().cycle().skip(1));
        for ((a, b), (c, d)) in along.zip(above) {
            facet(mesh, [a.0, b.0, d.0], [a.1, b.1, d.1]);
            if c.0 != d.0 {
                facet(mesh, [a.0, d.0, c.0], [a.1, d.1, c.1]);
            }
        }
    }
}

/// The rings of a round pile from its foot to its top: how far out each is and how high,
/// as shares of its radius and its height. Loose sand keeps one slope, and only the top is
/// blunt.
const PILE: [(f32, f32); 5] = [
    (1.0, 0.0),
    (0.7, 0.33),
    (0.4, 0.66),
    (0.17, 0.92),
    (0.0, 1.0),
];
/// How many sides it has, and how far its rings are from round, as a share.
const PILE_SIDES: u32 = 14;
const PILE_UNEVEN: f64 = 0.16;

/// Adds a round pile of what somebody has dug, `size` metres large.
fn push_pile(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    let mut rng = SeededRng::new(0x7069_6c65);
    let rings: Vec<Vec<(Vec3, [f32; 4])>> = PILE
        .into_iter()
        .map(|(out, up)| {
            (0..PILE_SIDES)
                .map(|side| {
                    let turn = side as f32 / PILE_SIDES as f32 * std::f32::consts::TAU;
                    let uneven = rng.next_f64();
                    let reach = out * (1.0 - (uneven * PILE_UNEVEN) as f32) * 0.5;
                    let at = Vec3::new(
                        turn.sin() * reach * size.x,
                        floor + up * size.y,
                        turn.cos() * reach * size.z,
                    );
                    (at, shade(color, 1.0 - (1.0 - DAMP) * uneven as f32))
                })
                .collect()
        })
        .collect();
    for pair in rings.windows(2) {
        let [outer, inner] = pair else { continue };
        let along = outer.iter().zip(outer.iter().cycle().skip(1));
        let above = inner.iter().zip(inner.iter().cycle().skip(1));
        for ((a, b), (c, d)) in along.zip(above) {
            facet(mesh, [a.0, b.0, d.0], [a.1, b.1, d.1]);
            // The last ring is a point.
            if c.0 != d.0 {
                facet(mesh, [a.0, d.0, c.0], [a.1, d.1, c.1]);
            }
        }
    }
}

/// Into how many pieces the edge of mud is cut, and the rings it is made of from the middle
/// out: how far out each is, as a share, and how high.
const MUD_ROUND: usize = 56;
const MUD_RINGS: [(f32, f32); 5] = [
    (0.3, 0.97),
    (0.6, 0.86),
    (0.82, 0.68),
    (0.94, 0.42),
    (1.0, 0.0),
];
/// How far its edge goes in and out, as a share of its size.
const MUD_LOBES: f32 = 0.2;

/// How far out the edge of mud is in a direction, as a share of the farthest: in tongues.
pub(crate) fn mud_edge(turn_rad: f32) -> f32 {
    let waves = 0.5 * (3.0 * turn_rad + 0.6).sin()
        + 0.3 * (7.0 * turn_rad + 2.1).sin()
        + 0.2 * (13.0 * turn_rad + 4.0).sin();
    1.0 - MUD_LOBES * (0.5 - 0.5 * waves)
}

/// Adds mud that has run out, `size` metres large.
pub(crate) fn push_mud(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    // The same for any size, so that it does not flicker as it grows.
    let mut rng = SeededRng::new(77);
    let middle = (Vec3::new(0.0, floor + size.y, 0.0), shade(color, 1.0));
    let rings: Vec<Vec<_>> = MUD_RINGS
        .into_iter()
        .map(|(out, high)| {
            let ring = (0..MUD_ROUND).map(|step| {
                let turn_rad = step as f32 / MUD_ROUND as f32 * std::f32::consts::TAU;
                let far = out * mud_edge(turn_rad);
                let (sin, cos) = turn_rad.sin_cos();
                let lump = if high > 0.0 {
                    rng.range(-0.06, 0.03) as f32
                } else {
                    0.0
                };
                let at = Vec3::new(
                    sin * far * size.x * 0.5,
                    floor + (high + lump) * size.y,
                    -cos * far * size.z * 0.5,
                );
                (at, shade(color, rng.range(0.82, 1.05) as f32))
            });
            ring.collect()
        })
        .collect();
    for step in 0..MUD_ROUND {
        let next = (step + 1) % MUD_ROUND;
        if let Some(first) = rings.first() {
            let (a, b) = (first[step], first[next]);
            facet(mesh, [middle.0, b.0, a.0], [middle.1, b.1, a.1]);
        }
        for pair in rings.windows(2) {
            let (a, b) = (pair[0][step], pair[0][next]);
            let (c, d) = (pair[1][step], pair[1][next]);
            facet(mesh, [a.0, d.0, c.0], [a.1, d.1, c.1]);
            facet(mesh, [a.0, b.0, d.0], [a.1, b.1, d.1]);
        }
    }
}

/// Adds a heap of earth `size` metres large, highest towards +Z.
pub(crate) fn push_heap(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    if size.x == size.z {
        push_pile(mesh, size, floor, color);
        return;
    }
    let quads = |long_m: f32, (least, most): (u32, u32)| {
        // An even number, for one row to run along the middle.
        ((long_m * HEAP_PER_M) as u32 / 2 * 2).clamp(least, most)
    };
    let (wide, deep) = (quads(size.x, HEAP.0), quads(size.z, HEAP.1));
    let mut rng = SeededRng::new(u64::from(size.x.to_bits()));
    let mut places = Vec::new();
    for row in 0..=deep {
        for column in 0..=wide {
            let across = column as f32 / wide as f32 * 2.0 - 1.0;
            let back = row as f32 / deep as f32 * 2.0 - 1.0;
            // Its toe is a tongue, farthest out in the middle.
            let toe = 1.0 - (1.0 - back) * (1.0 - TONGUE * across * across);
            let is_edge = row == 0 || row == deep || column == 0 || column == wide;
            let high = heap_height(across, back);
            let lump = if is_edge {
                0.0
            } else {
                rng.range(-1.0, 1.0) as f32 * LUMPS * high
            };
            // The crest itself is as high as is said, and nothing higher.
            let up = (high * (1.0 - LUMPS) + lump).clamp(0.0, 1.0);
            let up = if row == deep * 7 / 10 && column == wide / 2 {
                1.0
            } else {
                up
            };
            let at = Vec3::new(
                across * size.x * 0.5,
                floor + up * size.y,
                toe * size.z * 0.5,
            );
            places.push((
                at,
                shade(
                    color,
                    1.0 - (1.0 - DAMP) * (0.5 - lump / (2.0 * LUMPS)).clamp(0.0, 1.0),
                ),
            ));
        }
    }
    let at = |row: u32, column: u32| places.get((row * (wide + 1) + column) as usize).copied();
    for row in 0..deep {
        for column in 0..wide {
            let corners = (
                at(row, column),
                at(row, column + 1),
                at(row + 1, column),
                at(row + 1, column + 1),
            );
            let (Some(a), Some(b), Some(c), Some(d)) = corners else {
                continue;
            };
            facet(mesh, [a.0, c.0, d.0], [a.1, c.1, d.1]);
            facet(mesh, [a.0, d.0, b.0], [a.1, d.1, b.1]);
        }
    }
}
