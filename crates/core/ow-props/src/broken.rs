//! What pieces look like that have come off something larger.

use crate::solid::{Color, Solid, shade};
use ow_math::{SeededRng, Vec3};
use std::f32::consts::TAU;

/// How many looks there are of a broken piece of each kind and form.
pub const BROKEN_LOOKS: u8 = 5;

/// What a broken piece is of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Broken {
    /// Concrete or stone, painted on two sides and grey where it broke.
    Concrete,
    /// Brick, with its courses where it broke.
    Brick,
    /// Sawn timber, splintered at its ends.
    Timber,
    /// Window glass, in shards.
    Glass,
    /// Sheet, tube or casing of metal, bent.
    Metal,
    /// A length of a tree's trunk with its bark on, or of a pole or a pile.
    Trunk,
    /// What is left of a tree's crown.
    Leaves,
    /// What is left of the crown of a palm.
    Fronds,
    /// Plastic, cracked.
    Plastic,
}

/// How a piece is shaped, whatever it is of: by how its three sides compare.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Form {
    /// About as long each way.
    Lump,
    /// Thin one way.
    Board,
    /// Long one way.
    Bar,
}

/// How many times as long as the next a side is for the piece to be a bar, and how many times
/// as wide as thick it is to be a board.
const LONG_TIMES: f32 = 2.6;
const THIN_TIMES: f32 = 2.2;

impl Broken {
    /// Every kind of broken piece, in the order of their numbers. New ones go at the end.
    pub const ALL: &'static [Self] = &[
        Self::Concrete,
        Self::Brick,
        Self::Timber,
        Self::Glass,
        Self::Metal,
        Self::Trunk,
        Self::Leaves,
        Self::Fronds,
        Self::Plastic,
    ];

    /// Its number, which goes over the wire.
    pub fn number(self) -> u8 {
        self as u8
    }

    /// The kind of piece with this number.
    pub fn from_number(number: u8) -> Option<Self> {
        Self::ALL.get(usize::from(number)).copied()
    }

    /// Builds a piece `size` metres large in the colour of what it came off, one unit each way
    /// for an instance to stretch. Pieces of one kind with sides in the same order and of the
    /// same form share a shape; `look` picks one of [`BROKEN_LOOKS`].
    pub fn solid(self, size: Vec3, look: u8, color: Color) -> Solid {
        let (order, form) = lie(size);
        let seed = u64::from(look % BROKEN_LOOKS) * 977 + u64::from(self.number()) * 7919 + 13;
        let mut rng = SeededRng::new(seed);
        let mut solid = Solid::new();
        match (self, form) {
            (Self::Leaves, _) => leaves(&mut solid, &mut rng, color),
            (Self::Fronds, _) => fronds(&mut solid, &mut rng, color),
            (Self::Trunk, _) => trunk(&mut solid, &mut rng, color),
            (Self::Glass, _) => shard(&mut solid, &mut rng, color),
            (Self::Timber, _) => timber(&mut solid, &mut rng, color),
            (Self::Metal, Form::Bar) => bent_bar(&mut solid, &mut rng, color),
            (Self::Metal | Self::Plastic, Form::Board) => bent_sheet(&mut solid, &mut rng, color),
            (Self::Metal, _) => dented(&mut solid, &mut rng, color),
            (Self::Concrete, _) => chunk(&mut solid, &mut rng, (color, CONCRETE_INSIDE, 0)),
            (Self::Brick, _) => chunk(&mut solid, &mut rng, (color, BRICK_INSIDE, 4)),
            (Self::Plastic, _) => chunk(&mut solid, &mut rng, (color, shade(color, 0.7), 0)),
        }
        // A ball of leaves is as wide each way, and lies as the tree stood.
        if !matches!(self, Self::Leaves | Self::Fronds) {
            solid = lay(solid, order);
        }
        solid.to_unit()
    }

    /// What tells one shape of broken pieces from another, without their colour: pieces for
    /// which this is the same have the same [`Broken::solid`].
    pub fn shape_key(self, size: Vec3, look: u8) -> [u8; 4] {
        let (order, form) = lie(size);
        let [thin, _, long] = order;
        [
            self.number(),
            look % BROKEN_LOOKS,
            thin * 3 + long,
            form as u8,
        ]
    }
}

/// Concrete and brick where nobody painted them.
const CONCRETE_INSIDE: Color = [0.36, 0.35, 0.33, 1.0];
const BRICK_INSIDE: Color = [0.36, 0.12, 0.07, 1.0];
const MORTAR: Color = [0.45, 0.43, 0.39, 1.0];
/// Wood where it is freshly broken.
const FRESH_WOOD: Color = [0.68, 0.48, 0.26, 1.0];

/// Which axes of a piece are its thinnest, its middling and its longest, and its form.
fn lie(size: Vec3) -> ([u8; 3], Form) {
    let sides = size.to_array().map(|side| side.abs().max(1e-6));
    let mut order = [0_u8, 1, 2];
    let of = |axis: u8| sides.get(usize::from(axis)).copied().unwrap_or(1e-6);
    order.sort_by(|a, b| of(*a).total_cmp(&of(*b)));
    let [thin, middling, long] = order.map(of);
    let form = if long > middling * LONG_TIMES && middling < thin * LONG_TIMES {
        Form::Bar
    } else if middling > thin * THIN_TIMES {
        Form::Board
    } else {
        Form::Lump
    };
    (order, form)
}

/// Lays a piece made with its thinnest side along Z and its longest along Y as `order` has
/// them.
fn lay(mut solid: Solid, [thin, middling, long]: [u8; 3]) -> Solid {
    let moved = |[x, y, z]: [f32; 3]| {
        let mut to = [0.0; 3];
        for (axis, value) in [(middling, x), (long, y), (thin, z)] {
            if let Some(place) = to.get_mut(usize::from(axis)) {
                *place = value;
            }
        }
        to
    };
    for place in solid.positions.iter_mut().chain(&mut solid.normals) {
        *place = moved(*place);
    }
    // Two axes that change places make a mirror image, whose faces go the other way round.
    let is_mirrored = !matches!((middling, long, thin), (0, 1, 2) | (1, 2, 0) | (2, 0, 1));
    if is_mirrored {
        for corners in solid.indices.as_chunks_mut::<3>().0 {
            corners.swap(1, 2);
        }
    }
    solid
}

/// A number from `low` to `high`.
fn any(rng: &mut SeededRng, low: f64, high: f64) -> f32 {
    rng.range(low, high) as f32
}

/// A lump that broke along uneven faces: whole on its two flat sides, which have the paint,
/// and raw round its rim, in so many courses of brick.
fn chunk(it: &mut Solid, rng: &mut SeededRng, (paint, inside, courses): (Color, Color, u8)) {
    const CORNERS: u8 = 9;
    // Each corner is out near the edge of the box, so that the piece fills what it is taken to
    // fill when it falls.
    let outline: Vec<(f32, f32)> = (0..CORNERS)
        .map(|corner| {
            let turn = (f32::from(corner) + any(rng, -0.25, 0.25)) / f32::from(CORNERS) * TAU;
            let (sin, cos) = turn.sin_cos();
            let square = 0.5 / cos.abs().max(sin.abs());
            let out = square * any(rng, 0.72, 1.0);
            (cos * out, sin * out)
        })
        .collect();
    let mut ring = |z: f32, less: (f64, f64)| -> Vec<Vec3> {
        let place = |(x, y): &(f32, f32)| {
            let share = any(rng, less.0, less.1);
            Vec3::new(x * share, y * share, z)
        };
        outline.iter().map(place).collect()
    };
    let rings = [
        ring(-0.5, (0.84, 0.97)),
        ring(-0.18, (0.94, 1.02)),
        ring(0.16, (0.92, 1.04)),
        ring(0.5, (0.8, 0.96)),
    ];
    for (band, pair) in rings.windows(2).enumerate() {
        let [low, high] = pair else { continue };
        for side in 0..low.len() {
            let next = (side + 1) % low.len();
            let pick =
                |ring: &[Vec3], corner: usize| ring.get(corner).copied().unwrap_or(Vec3::ZERO);
            let [a, b, c, d] = [
                pick(low, side),
                pick(low, next),
                pick(high, next),
                pick(high, side),
            ];
            let tone = 0.75 + 0.09 * ((side * 5 + band * 3) % 6) as f32;
            let mut tint = shade(inside, tone);
            if courses > 0 {
                let up = ((a.y + c.y) * 0.5 + 0.5) * f32::from(courses) * 2.0;
                if up.rem_euclid(2.0) < 0.5 {
                    tint = shade(MORTAR, tone);
                }
            }
            it.face(&[a, b, c], tint);
            it.face(&[a, c, d], shade(tint, 0.9));
        }
    }
    let [back, .., front] = &rings;
    fan(it, front, Vec3::Z * 0.5, false, paint);
    fan(it, back, Vec3::Z * -0.5, true, shade(paint, 0.85));
}

/// Faces from a middle to a ring of corners, anticlockwise unless `is_back`.
fn fan(it: &mut Solid, ring: &[Vec3], middle: Vec3, is_back: bool, color: Color) {
    for (index, a) in ring.iter().enumerate() {
        let Some(b) = ring.get((index + 1) % ring.len()) else {
            continue;
        };
        if is_back {
            it.face(&[middle, *b, *a], color);
        } else {
            it.face(&[middle, *a, *b], color);
        }
    }
}

/// A board or a beam with its sides sawn straight and its two ends splintered.
fn timber(it: &mut Solid, rng: &mut SeededRng, color: Color) {
    const TEETH: u8 = 8;
    let splinter = |rng: &mut SeededRng, tooth: u8| {
        let deep = if tooth.is_multiple_of(2) {
            any(rng, 0.0, 0.05)
        } else {
            any(rng, 0.07, 0.17)
        };
        0.5 - deep
    };
    let ends: Vec<(f32, f32, f32)> = (0..=TEETH)
        .map(|tooth| {
            let x = f32::from(tooth) / f32::from(TEETH) - 0.5;
            (x, splinter(rng, tooth + 1), -splinter(rng, tooth))
        })
        .collect();
    let half = 0.5;
    for (number, pair) in ends.windows(2).enumerate() {
        let [(x, up, down), (x_next, up_next, down_next)] = pair else {
            continue;
        };
        // The grain runs along it, light and dark; what broke is fresh.
        let grain = shade(color, 0.82 + 0.1 * ((number * 3 + 1) % 4) as f32);
        for z in [-half, half] {
            // Halfway to the splinters the board is whole.
            let (top, foot) = (0.3, -0.3);
            let mut strip = |low: (f32, f32), high: (f32, f32), tint: Color| {
                let corners = [
                    Vec3::new(*x, low.0, z),
                    Vec3::new(*x_next, low.1, z),
                    Vec3::new(*x_next, high.1, z),
                    Vec3::new(*x, high.0, z),
                ];
                let [a, b, c, d] = corners;
                if z > 0.0 {
                    it.face(&[a, b, c, d], tint);
                } else {
                    it.face(&[d, c, b, a], tint);
                }
            };
            strip((foot, foot), (top, top), grain);
            strip((top, top), (*up, *up_next), shade(grain, 1.1));
            strip((*down, *down_next), (foot, foot), shade(grain, 1.1));
        }
        let fresh = shade(FRESH_WOOD, 0.85 + 0.12 * (number % 3) as f32);
        it.face(
            &[
                Vec3::new(*x, *up, half),
                Vec3::new(*x_next, *up_next, half),
                Vec3::new(*x_next, *up_next, -half),
                Vec3::new(*x, *up, -half),
            ],
            fresh,
        );
        it.face(
            &[
                Vec3::new(*x, *down, -half),
                Vec3::new(*x_next, *down_next, -half),
                Vec3::new(*x_next, *down_next, half),
                Vec3::new(*x, *down, half),
            ],
            fresh,
        );
    }
    let sawn = shade(color, 0.7);
    if let [(left, up, down), .., (right, up_far, down_far)] = ends.as_slice() {
        let side = |x: f32, up: f32, down: f32| {
            [
                Vec3::new(x, down, half),
                Vec3::new(x, down, -half),
                Vec3::new(x, up, -half),
                Vec3::new(x, up, half),
            ]
        };
        it.face(&side(*right, *up_far, *down_far), sawn);
        let [a, b, c, d] = side(*left, *up, *down);
        it.face(&[d, c, b, a], sawn);
    }
}

/// A shard with three to five sharp corners.
fn shard(it: &mut Solid, rng: &mut SeededRng, color: Color) {
    let corners = 3 + (any(rng, 0.0, 2.99) as u8);
    let outline: Vec<(f32, f32)> = (0..corners)
        .map(|corner| {
            let turn = (f32::from(corner) + any(rng, -0.22, 0.22)) / f32::from(corners) * TAU;
            let (sin, cos) = turn.sin_cos();
            let out = any(rng, 0.34, 0.6);
            (cos * out, sin * out)
        })
        .collect();
    // The edge of glass is green and catches the light.
    let edge = [
        color[0] * 0.7,
        (color[1] * 1.25).min(1.0),
        color[2] * 0.95,
        color[3],
    ];
    it.plate(Vec3::ZERO, &outline, 1.0, (color, edge));
}

/// A sheet folded and buckled, with torn corners.
fn bent_sheet(it: &mut Solid, rng: &mut SeededRng, color: Color) {
    const ACROSS: usize = 5;
    const UP: usize = 6;
    let (tilt, swing, phase) = (any(rng, 0.6, 1.4), any(rng, 2.0, 5.0), any(rng, 0.0, 6.0));
    let mut place = |across: usize, up: usize| {
        let (x, y) = (
            across as f32 / ACROSS as f32 - 0.5,
            up as f32 / UP as f32 - 0.5,
        );
        let fold = ((y * swing + x * tilt + phase).sin() * 0.3).clamp(-0.36, 0.36);
        let is_rim = across == 0 || across == ACROSS || up == 0 || up == UP;
        let torn = if is_rim { any(rng, 0.82, 1.0) } else { 1.0 };
        let shaken = any(rng, -0.05, 0.05);
        Vec3::new(x * torn, y * torn, fold + shaken)
    };
    let mut sheet = [[Vec3::ZERO; ACROSS + 1]; UP + 1];
    for (up, row) in sheet.iter_mut().enumerate() {
        for (across, corner) in row.iter_mut().enumerate() {
            *corner = place(across, up);
        }
    }
    let thick = Vec3::Z * 0.09;
    let pick = |across: usize, up: usize| {
        let row = sheet.get(up);
        row.and_then(|row| row.get(across))
            .copied()
            .unwrap_or(Vec3::ZERO)
    };
    let bare = shade(color, 0.6);
    for up in 0..UP {
        for across in 0..ACROSS {
            let [a, b, c, d] = [
                pick(across, up),
                pick(across + 1, up),
                pick(across + 1, up + 1),
                pick(across, up + 1),
            ];
            it.face(&[a + thick, b + thick, c + thick], color);
            it.face(&[a + thick, c + thick, d + thick], color);
            it.face(&[c - thick, b - thick, a - thick], bare);
            it.face(&[d - thick, c - thick, a - thick], bare);
        }
    }
    // Round the rim, anticlockwise as seen from the front.
    let rim = (0..ACROSS)
        .map(|across| (pick(across, 0), pick(across + 1, 0)))
        .chain((0..UP).map(|up| (pick(ACROSS, up), pick(ACROSS, up + 1))))
        .chain((0..ACROSS).map(|across| (pick(across + 1, UP), pick(across, UP))))
        .chain((0..UP).map(|up| (pick(0, up + 1), pick(0, up))));
    for (a, b) in rim {
        it.face(&[a - thick, b - thick, b + thick, a + thick], bare);
    }
}

/// A tube or a post that has buckled, open where it tore.
fn bent_bar(it: &mut Solid, rng: &mut SeededRng, color: Color) {
    let kink = any(rng, -0.12, 0.2);
    let lean = (any(rng, -0.12, 0.12), any(rng, -0.14, 0.14));
    let path = [
        Vec3::new(-lean.0, -0.5, -lean.1),
        Vec3::new(0.0, kink - 0.12, 0.05),
        Vec3::new(0.06, kink, 0.0),
        Vec3::new(0.0, kink + 0.12, -0.05),
        Vec3::new(lean.0, 0.5, lean.1),
    ];
    // Its corners lie on levels, so that a long one that is stretched stays as thick; and it is
    // thick enough to fill most of the box it falls as.
    const SIDES: usize = 8;
    let rings = path.map(|middle| {
        let corner = |side: usize| {
            let (sin, cos) = (side as f32 / SIDES as f32 * TAU).sin_cos();
            middle + Vec3::new(sin * 0.36, 0.0, cos * 0.36)
        };
        std::array::from_fn::<Vec3, SIDES, _>(corner)
    });
    for pair in rings.windows(2) {
        let [low, high] = pair else { continue };
        let next = |ring: &[Vec3; SIDES], side: usize| {
            ring.get((side + 1) % SIDES).copied().unwrap_or(Vec3::ZERO)
        };
        for (side, (a, d)) in low.iter().zip(high).enumerate() {
            let (b, c) = (next(low, side), next(high, side));
            it.face(&[*a, b, c], color);
            it.face(&[*a, c, *d], color);
        }
    }
    let [foot, .., top] = &rings;
    let [first, .., last] = path;
    let dark = shade(color, 0.25);
    fan(it, foot, first + Vec3::Y * 0.02, true, dark);
    fan(it, top, last - Vec3::Y * 0.02, false, dark);
}

/// A casing with its sides knocked in.
fn dented(it: &mut Solid, rng: &mut SeededRng, color: Color) {
    const CELLS: u8 = 3;
    let salt = rng.next_u64();
    let knocked = |at: Vec3| {
        let step = |along: f32| ((along + 0.5) * f32::from(CELLS)).round() as u64;
        let number = step(at.x) << 8 | step(at.y) << 4 | step(at.z);
        let mut own = SeededRng::new(salt ^ number.wrapping_mul(0x9e37_79b9));
        let in_by = any(&mut own, 0.0, 0.2);
        at * (1.0 - in_by)
    };
    let axes = [
        (Vec3::X, Vec3::Y, Vec3::Z),
        (Vec3::Y, Vec3::Z, Vec3::X),
        (Vec3::Z, Vec3::X, Vec3::Y),
    ];
    for (out, u, v) in axes {
        for side in [-0.5_f32, 0.5] {
            for a in 0..CELLS {
                for b in 0..CELLS {
                    let corner = |a: u8, b: u8| {
                        let along = |step: u8| f32::from(step) / f32::from(CELLS) - 0.5;
                        knocked(out * side + u * along(a) + v * along(b))
                    };
                    let [p, q, r, s] = [
                        corner(a, b),
                        corner(a + 1, b),
                        corner(a + 1, b + 1),
                        corner(a, b + 1),
                    ];
                    let scraped = (u32::from(a) * 7 + u32::from(b) * 5) % 9 == 0;
                    let tint = if scraped { shade(color, 0.55) } else { color };
                    if side > 0.0 {
                        it.face(&[p, q, r], tint);
                        it.face(&[p, r, s], tint);
                    } else {
                        it.face(&[r, q, p], tint);
                        it.face(&[s, r, p], tint);
                    }
                }
            }
        }
    }
}

/// A length of trunk: bark with furrows, and pale rings where it broke.
fn trunk(it: &mut Solid, rng: &mut SeededRng, color: Color) {
    const SIDES: usize = 12;
    let furrows: Vec<f32> = (0..SIDES)
        .map(|side| {
            if side % 2 == 0 {
                any(rng, 0.94, 1.0)
            } else {
                any(rng, 0.8, 0.9)
            }
        })
        .collect();
    let mut ring = |up: f32, uneven: f64| -> Vec<Vec3> {
        (furrows.iter().enumerate())
            .map(|(side, out)| {
                let (sin, cos) = (side as f32 / SIDES as f32 * TAU).sin_cos();
                let high = up - up.signum() * any(rng, 0.0, uneven + 1e-6);
                Vec3::new(sin * out * 0.5, high, cos * out * 0.5)
            })
            .collect()
    };
    let rings = [
        ring(-0.5, 0.07),
        ring(-0.2, 0.02),
        ring(0.2, 0.02),
        ring(0.5, 0.07),
    ];
    for pair in rings.windows(2) {
        let [low, high] = pair else { continue };
        for side in 0..SIDES {
            let next = (side + 1) % SIDES;
            let pick =
                |ring: &[Vec3], corner: usize| ring.get(corner).copied().unwrap_or(Vec3::ZERO);
            let tint = shade(color, if side % 2 == 0 { 0.72 } else { 1.05 });
            let [a, b, c, d] = [
                pick(low, side),
                pick(low, next),
                pick(high, next),
                pick(high, side),
            ];
            it.face(&[a, b, c], tint);
            it.face(&[a, c, d], tint);
        }
    }
    let [low, .., high] = &rings;
    {
        for (ring, up, is_back) in [(high, 1.0_f32, false), (low, -1.0, true)] {
            // Heartwood in the middle of the sapwood.
            let middle = Vec3::Y * (up * 0.47);
            let inner: Vec<Vec3> = ring.iter().map(|at| middle.lerp(*at, 0.55)).collect();
            fan(it, &inner, middle, is_back, shade(FRESH_WOOD, 0.75));
            for (index, (a, d)) in ring.iter().zip(&inner).enumerate() {
                let next = (index + 1) % SIDES;
                let (Some(b), Some(c)) = (ring.get(next), inner.get(next)) else {
                    continue;
                };
                if is_back {
                    it.face(&[*d, *c, *a], FRESH_WOOD);
                    it.face(&[*c, *b, *a], FRESH_WOOD);
                } else {
                    it.face(&[*a, *c, *d], FRESH_WOOD);
                    it.face(&[*a, *b, *c], FRESH_WOOD);
                }
            }
        }
    }
}

/// A leaf or a sprig, seen from both sides.
fn leaf(it: &mut Solid, from: Vec3, tip: Vec3, wide: Vec3, color: Color) {
    let middle = from.lerp(tip, 0.45);
    let corners = [from, middle + wide, tip, middle - wide];
    it.face(&corners, color);
    let [a, b, c, d] = corners;
    it.face(&[d, c, b, a], shade(color, 0.7));
}

/// A way in any direction, one unit long.
fn any_way(rng: &mut SeededRng) -> Vec3 {
    let up = any(rng, -1.0, 1.0);
    let (sin, cos) = any(rng, 0.0, f64::from(TAU)).sin_cos();
    let out = (1.0 - up * up).max(0.0).sqrt();
    Vec3::new(out * sin, up, out * cos)
}

/// The crown of a tree on the ground: branches with leaves in tufts.
fn leaves(it: &mut Solid, rng: &mut SeededRng, color: Color) {
    let bark = [0.16, 0.11, 0.07, 1.0];
    for _ in 0..26 {
        let way = any_way(rng);
        let end = way * any(rng, 0.16, 0.36);
        it.bar(Vec3::ZERO, end, 0.009, 4, bark);
        let tone = any(rng, 0.7, 1.2);
        for _ in 0..14 {
            let out = (way * 0.8 + any_way(rng)).normalize_or(way);
            let from = end + any_way(rng) * any(rng, 0.0, 0.1);
            let tip = from + out * any(rng, 0.09, 0.16);
            let wide = out.cross(any_way(rng)).normalize_or(Vec3::X) * 0.042;
            leaf(
                it,
                from,
                tip,
                wide,
                shade(color, tone * any(rng, 0.85, 1.15)),
            );
        }
    }
}

/// The crown of a palm: fronds that arch out of one place, with the dead ones hanging.
fn fronds(it: &mut Solid, rng: &mut SeededRng, color: Color) {
    const FRONDS: u8 = 16;
    let heart = Vec3::new(0.0, -0.1, 0.0);
    it.ball(heart, Vec3::new(0.1, 0.2, 0.1), 8, &|_| {
        [0.2, 0.13, 0.07, 1.0]
    });
    for frond in 0..FRONDS {
        let turn = (f32::from(frond) + any(rng, -0.3, 0.3)) / f32::from(FRONDS) * TAU;
        let (sin, cos) = turn.sin_cos();
        let out = Vec3::new(sin, 0.0, cos);
        let is_dead = frond % 5 == 4;
        let rise = if is_dead { 0.12 } else { any(rng, 0.2, 0.85) };
        let reach = if is_dead { 0.3 } else { 0.46 };
        let tint = if is_dead {
            [0.3, 0.2, 0.09, 1.0]
        } else {
            shade(color, any(rng, 0.8, 1.2))
        };
        // It rises from the heart and bends down under its own weight.
        let place = |share: f32| {
            heart + out * (reach * share) + Vec3::Y * (rise * share - 0.62 * share * share)
        };
        let path: Vec<Vec3> = (0..=5_u8)
            .map(|step| place(f32::from(step) / 5.0))
            .collect();
        it.pipe(&path, 0.004, 3, shade(tint, 0.7));
        let aside = out.cross(Vec3::Y);
        for blade in 1..=9_u8 {
            let share = f32::from(blade) / 9.0;
            let from = place(share);
            let long = 0.13 * (1.0 - share * share * 0.6);
            for side in [-1.0_f32, 1.0] {
                let tip =
                    from + aside * (side * long) + out * (long * 0.45) - Vec3::Y * (long * 0.35);
                leaf(it, from, tip, out * 0.017, tint);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    const GREY: Color = [0.5, 0.45, 0.4, 1.0];

    fn sizes() -> Vec<Vec3> {
        vec![
            Vec3::new(0.5, 0.4, 0.45),
            Vec3::new(1.2, 0.7, 0.1),
            Vec3::new(0.1, 0.7, 1.2),
            Vec3::new(0.9, 0.08, 1.3),
            Vec3::new(0.1, 3.0, 0.1),
            Vec3::new(2.0, 0.1, 0.12),
            Vec3::new(0.1, 0.12, 2.0),
        ]
    }

    #[test]
    fn every_broken_piece_is_whole_and_fills_its_box() {
        for kind in Broken::ALL {
            for size in sizes() {
                for look in 0..BROKEN_LOOKS {
                    let solid = kind.solid(size, look, GREY);
                    let what = format!("{kind:?} {look} of {size:?}");
                    assert!((8..=2_000).contains(&solid.triangle_count()), "{what}");
                    if !matches!(kind, Broken::Leaves | Broken::Fronds) {
                        crate::solid::tests::assert_faces_out(&solid, &what);
                        // It lies on the ground as the box it falls as does.
                        assert!(solid.volume_m3() > 0.15, "{what}: {}", solid.volume_m3());
                    }
                    let (low, high) = solid.bounds();
                    assert!((high - low - Vec3::ONE).length() < 1e-3, "{what}");
                }
            }
        }
    }

    #[test]
    fn pieces_with_one_key_share_a_shape() {
        let mut shapes: BTreeMap<[u8; 4], Solid> = BTreeMap::new();
        for kind in Broken::ALL {
            for size in sizes()
                .into_iter()
                .chain(sizes().into_iter().map(|size| size * 0.7))
            {
                for look in 0..BROKEN_LOOKS + 2 {
                    let solid = kind.solid(size, look, GREY);
                    let key = kind.shape_key(size, look);
                    let first = shapes.entry(key).or_insert_with(|| solid.clone());
                    assert_eq!(*first, solid, "{kind:?} {look} {size:?}");
                }
            }
            assert_eq!(Broken::from_number(kind.number()), Some(*kind));
        }
        assert_eq!(Broken::from_number(99), None);
    }

    #[test]
    fn two_looks_differ() {
        let of = |look| Broken::Concrete.solid(Vec3::ONE, look, GREY);
        assert_ne!(of(0), of(1));
        assert_eq!(of(0), of(BROKEN_LOOKS));
    }
}
