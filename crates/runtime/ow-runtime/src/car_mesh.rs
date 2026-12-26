//! The look of a car: a body with rounded edges, glass between its posts,
//! wheels in their arches, lamps, and what else a car has on its outside.

use crate::primitives::{push_box, push_wheel, shade};
use ow_math::Vec3;
use ow_port_render::MeshData;

pub(crate) const GLASS: [f32; 4] = [0.05, 0.07, 0.09, 1.0];
const DARK: [f32; 4] = [0.035, 0.035, 0.04, 1.0];
const RIM: [f32; 4] = [0.42, 0.43, 0.45, 1.0];
pub(crate) const LAMP: [f32; 4] = [0.95, 0.93, 0.8, 1.0];
pub(crate) const TAIL: [f32; 4] = [0.6, 0.03, 0.03, 1.0];
const PLATE: [f32; 4] = [0.85, 0.85, 0.82, 1.0];

/// How far the corners of the body are cut off, as a share of its width.
const BEVEL: f32 = 0.07;
/// How thick a post between two windows is, in metres.
const POST_M: f32 = 0.055;
/// How much larger than its wheel an arch is.
const ARCH: f32 = 1.17;
/// The gap between two doors, in metres.
const GAP_M: f32 = 0.015;

/// The kinds of car, told from one another by their size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Body {
    /// With a boot behind the cabin.
    Saloon,
    /// Short, with a door at the back.
    Hatchback,
    /// High, with a long cabin.
    Estate,
    /// With an open bed behind a short cabin.
    Pickup,
    /// Electric: smooth, with a short nose, a long cabin and no grille.
    Electric,
}

/// How much taller than its rules say an electric car is drawn.
const ELECTRIC_TALLER: f32 = 1.1;

/// A number from the shares of red, green and blue in a paint, which says what
/// kind of car wears it. The shares stay the same when it is dented and sooty.
fn paint_number([r, g, b, _]: [f32; 4]) -> u32 {
    const STEPS: f32 = 64.0;
    let sum = (r + g + b).max(1e-3);
    ((r / sum * STEPS).round() as u32 * 31 + (g / sum * STEPS).round() as u32 * 17) % KINDS
}

/// How many numbers there are.
const KINDS: u32 = 7;
/// The number of the electric cars.
const ELECTRIC: u32 = 4;

/// Whether a car that was made in `color` is electric.
pub(crate) fn is_electric(color: [f32; 4]) -> bool {
    paint_number(color) == ELECTRIC
}

/// Whether a car drawn with `size` in metres is an electric one.
pub(crate) fn looks_electric(size: Vec3) -> bool {
    Body::of(size) == Body::Electric
}

/// The width, height and length a car painted `color` is drawn with, when its
/// rules say it is `size`. Cars of different kinds are on the road, and they
/// all drive as the one the rules describe. The kind comes from the paint.
pub(crate) fn drawn_size(size: Vec3, color: [f32; 4]) -> Vec3 {
    let by = match paint_number(color) {
        0 | 3 => Vec3::new(1.0, 1.2, 1.04),
        1 => Vec3::new(1.0, 1.06, 0.93),
        5 => Vec3::new(1.02, 1.19, 1.12),
        ELECTRIC => Vec3::new(1.0, ELECTRIC_TALLER, 1.0),
        _ => Vec3::ONE,
    };
    Vec3::new(size.x * by.x, size.y * by.y, size.z * by.z)
}

/// A place along a car: how far back it is from the front, as a share of the
/// length, and the shares there of the half width and of the height.
type Station = (f32, f32, f32);

/// Where the cabin of a car is, in shares of the length from the front, along
/// the foot of its windows and along its roof.
struct Cabin {
    foot: (f32, f32),
    roof: (f32, f32),
    /// Where the posts between the side windows are, along the roof.
    posts: &'static [f32],
}

impl Body {
    fn of(size: Vec3) -> Self {
        if size.y < 1.5 {
            Self::Saloon
        } else if size.z < 4.25 {
            Self::Hatchback
        } else if size.z > 4.8 {
            Self::Pickup
        } else if size.y < 1.66 {
            Self::Electric
        } else {
            Self::Estate
        }
    }

    /// The top of the body from front to back.
    fn stations(self) -> &'static [Station] {
        match self {
            Self::Saloon => &[
                (0.0, 0.84, 0.40),
                (0.015, 0.93, 0.47),
                (0.09, 0.99, 0.53),
                (0.28, 1.0, 0.61),
                (0.70, 1.0, 0.65),
                (0.90, 0.98, 0.66),
                (0.985, 0.93, 0.62),
                (1.0, 0.86, 0.52),
            ],
            Self::Hatchback => &[
                (0.0, 0.84, 0.40),
                (0.02, 0.93, 0.48),
                (0.10, 0.99, 0.54),
                (0.24, 1.0, 0.60),
                (0.70, 1.0, 0.63),
                (0.97, 0.95, 0.63),
                (1.0, 0.88, 0.55),
            ],
            Self::Estate => &[
                (0.0, 0.88, 0.42),
                (0.015, 0.95, 0.52),
                (0.08, 1.0, 0.57),
                (0.25, 1.0, 0.61),
                (0.70, 1.0, 0.63),
                (0.98, 0.97, 0.63),
                (1.0, 0.92, 0.55),
            ],
            Self::Pickup => &[
                (0.0, 0.90, 0.44),
                (0.012, 0.96, 0.54),
                (0.06, 1.0, 0.58),
                (0.24, 1.0, 0.61),
                (0.70, 1.0, 0.62),
                (0.988, 0.99, 0.62),
                (1.0, 0.95, 0.56),
            ],
            Self::Electric => &[
                (0.0, 0.82, 0.38),
                (0.015, 0.91, 0.47),
                (0.08, 0.98, 0.55),
                (0.20, 1.0, 0.61),
                (0.70, 1.0, 0.64),
                (0.95, 0.96, 0.65),
                (1.0, 0.88, 0.57),
            ],
        }
    }

    fn cabin(self) -> Cabin {
        match self {
            Self::Saloon => Cabin {
                foot: (0.27, 0.87),
                roof: (0.43, 0.72),
                posts: &[0.42],
            },
            Self::Hatchback => Cabin {
                foot: (0.23, 0.97),
                roof: (0.40, 0.88),
                posts: &[0.36, 0.74],
            },
            Self::Estate => Cabin {
                foot: (0.24, 0.985),
                roof: (0.39, 0.93),
                posts: &[0.33, 0.68],
            },
            Self::Pickup => Cabin {
                foot: (0.23, 0.58),
                roof: (0.36, 0.56),
                posts: &[0.5],
            },
            Self::Electric => Cabin {
                foot: (0.19, 0.96),
                roof: (0.41, 0.70),
                posts: &[0.36, 0.76],
            },
        }
    }
}

/// Adds a flat face of four corners, counter-clockwise from where it is seen.
pub(crate) fn push_face(mesh: &mut MeshData, corners: [Vec3; 4], color: [f32; 4]) {
    let [a, b, c, d] = corners;
    let normal = (c - a).cross(d - b).normalize_or(Vec3::ZERO);
    if normal == Vec3::ZERO {
        return;
    }
    let base = mesh.positions.len() as u32;
    for corner in corners {
        mesh.positions.push([corner.x, corner.y, corner.z]);
        mesh.normals.push([normal.x, normal.y, normal.z]);
        mesh.colors.push(color);
    }
    for triangle in [[a, b, c], [a, c, d]].iter().zip([[0, 1, 2], [0, 2, 3]]) {
        let ([p, q, r], places) = triangle;
        // A face with two corners in one place is one triangle.
        if (*q - *p).cross(*r - *p).dot(normal) > 1e-9 {
            mesh.indices.extend(places.map(|place: u32| base + place));
        }
    }
}

/// Adds a straight post of a few centimetres between two places.
pub(crate) fn push_post(mesh: &mut MeshData, from: Vec3, to: Vec3, color: [f32; 4]) {
    let way = (to - from).normalize_or(Vec3::ZERO);
    let side = if way.x.abs() > 0.7 { Vec3::Z } else { Vec3::X };
    let across = way.cross(side).normalize_or(Vec3::ZERO) * (POST_M * 0.5);
    let over = across.cross(way).normalize_or(Vec3::ZERO) * (POST_M * 0.5);
    let ring = |end: Vec3| {
        [
            end + across + over,
            end - across + over,
            end - across - over,
            end + across - over,
        ]
    };
    let (low, high) = (ring(from), ring(to));
    for index in 0..4 {
        let next = (index + 1) % 4;
        push_face(
            mesh,
            [low[index], high[index], high[next], low[next]],
            color,
        );
    }
}

/// Adds a disc of so many sides on the side of a car, such as a wheel arch,
/// with nothing of it lower than `lowest`.
fn push_disc(
    mesh: &mut MeshData,
    sides: u32,
    middle: Vec3,
    radius: f32,
    lowest: f32,
    outward: f32,
    color: [f32; 4],
) {
    let rim = |step: u32| {
        let angle = step as f32 / sides as f32 * std::f32::consts::TAU;
        Vec3::new(
            middle.x,
            (middle.y + angle.cos() * radius).max(lowest),
            middle.z + angle.sin() * radius,
        )
    };
    for step in 0..sides {
        let (a, b) = (rim(step), rim(step + 1));
        if (b - middle).cross(a - middle).length() < 1e-6 {
            continue;
        }
        let base = mesh.positions.len() as u32;
        let corners = if outward > 0.0 {
            [middle, a, b]
        } else {
            [middle, b, a]
        };
        for corner in corners {
            mesh.positions.push([corner.x, corner.y, corner.z]);
            mesh.normals.push([outward, 0.0, 0.0]);
            mesh.colors.push(color);
        }
        mesh.indices.extend([base, base + 1, base + 2]);
    }
}

/// Adds a car so many metres wide, high and long that stands on `floor`,
/// facing -Z, painted `color`.
pub(crate) fn push_car(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4], drop: f32) {
    let (w, h, l) = (size.x, size.y, size.z);
    let body = Body::of(size);
    let radius = (size.z.min(4.6) * 0.073).min(drop);
    let low = floor + radius * 0.55;
    let half = w * 0.5;
    let bevel = w * BEVEL;
    let at_z = |share: f32| (share - 0.5) * l;

    // The body: a tube of eight sides, from one station to the next.
    let ring = |station: &Station| -> [Vec3; 8] {
        let (along, wide, high) = *station;
        let (x, z) = (half * wide, at_z(along));
        let top = floor + h * high;
        // The ends curve up from below.
        let end = (0.5 - (along - 0.5).abs()).min(0.06) / 0.06;
        let foot = low + (1.0 - end) * radius * 0.45;
        [
            Vec3::new(x, foot + bevel * 0.6, z),
            Vec3::new(x * 1.0, top - bevel, z),
            Vec3::new(x - bevel * 0.8, top, z),
            Vec3::new(-(x - bevel * 0.8), top, z),
            Vec3::new(-x, top - bevel, z),
            Vec3::new(-x, foot + bevel * 0.6, z),
            Vec3::new(-(x - bevel), foot, z),
            Vec3::new(x - bevel, foot, z),
        ]
    };
    let stations = body.stations();
    let rings: Vec<[Vec3; 8]> = stations.iter().map(ring).collect();
    for pair in rings.windows(2) {
        let [front, back] = pair else { continue };
        for side in 0..8 {
            let next = (side + 1) % 8;
            // The sill and the floor are not painted.
            let paint = if side >= 5 { DARK } else { color };
            push_face(
                mesh,
                [front[side], front[next], back[next], back[side]],
                paint,
            );
        }
    }
    let paint = shade(color, 0.92);
    for (ends, is_front) in [(rings.first(), true), (rings.last(), false)] {
        let Some(r) = ends else { continue };
        for four in [[0, 1, 4, 5], [1, 2, 3, 4], [0, 5, 6, 7]] {
            let mut corners = four.map(|index: usize| r[index]);
            if is_front {
                corners.reverse();
            }
            push_face(mesh, corners, paint);
        }
    }

    // The height of the top of the body at a place along it.
    let top_at = |share: f32| {
        let mut top = stations.last().map_or(0.6, |station| station.2);
        for pair in stations.windows(2) {
            if let [a, b] = pair
                && (a.0..=b.0).contains(&share)
            {
                top = a.2 + (b.2 - a.2) * (share - a.0) / (b.0 - a.0).max(1e-6);
            }
        }
        floor + h * top
    };
    add_cabin(mesh, &body.cabin(), size, floor, color, &top_at, &at_z);

    // The wheels, in their arches.
    let (front_axle, rear_axle) = (0.19, if body == Body::Pickup { 0.76 } else { 0.79 });
    for side in [-1.0_f32, 1.0] {
        for axle in [front_axle, rear_axle] {
            let middle = Vec3::new(side * (half + 0.003), floor + radius, at_z(axle));
            push_disc(mesh, 14, middle, radius * ARCH, low, side, DARK);
            let hub = Vec3::new(side * (half - 0.095), floor + radius, at_z(axle));
            push_wheel(mesh, hub, radius, 0.21, DARK);
            let face = Vec3::new(side * (half + 0.013), hub.y, hub.z);
            push_disc(mesh, 12, face, radius * 0.62, floor, side, RIM);
            for spoke in 0..5 {
                let angle = spoke as f32 / 5.0 * std::f32::consts::TAU;
                let middle = Vec3::new(
                    side * (half + 0.016),
                    hub.y + angle.cos() * radius * 0.4,
                    hub.z + angle.sin() * radius * 0.4,
                );
                push_disc(mesh, 5, middle, radius * 0.13, floor, side, DARK);
            }
        }
        // The gaps round the doors, and their handles.
        let cabin = body.cabin();
        let (from, to) = (cabin.foot.0 + 0.05, cabin.roof.1 + 0.03);
        let doors: &[f32] = if body == Body::Pickup {
            &[0.0, 1.0]
        } else {
            &[0.0, 0.5, 1.0]
        };
        for (number, door) in doors.iter().enumerate() {
            let along = from + (to - from) * door;
            let sill = low + bevel;
            let shoulder = top_at(along) - bevel;
            push_box(
                mesh,
                Vec3::new(side * half, (sill + shoulder) * 0.5, at_z(along)),
                Vec3::new(0.012, shoulder - sill, GAP_M),
                DARK,
            );
            if number > 0 {
                push_box(
                    mesh,
                    Vec3::new(side * half, shoulder - 0.05, at_z(along) - 0.13),
                    Vec3::new(0.05, 0.025, 0.14),
                    shade(color, 0.7),
                );
            }
        }
        // A mirror.
        push_box(
            mesh,
            Vec3::new(
                side * (half + 0.06),
                top_at(cabin.foot.0) + 0.1,
                at_z(cabin.foot.0 + 0.07),
            ),
            Vec3::new(0.16, 0.11, 0.07),
            color,
        );
        // Lamps at the corners.
        let nose = floor + h * 0.36;
        push_box(
            mesh,
            Vec3::new(side * half * 0.68, nose, at_z(0.0) + 0.02),
            Vec3::new(w * 0.2, h * 0.075, 0.07),
            LAMP,
        );
        let tail = floor + h * if body == Body::Saloon { 0.47 } else { 0.52 };
        let high = if body == Body::Saloon { 0.085 } else { 0.14 };
        push_box(
            mesh,
            Vec3::new(side * half * 0.74, tail, at_z(1.0) - 0.02),
            Vec3::new(w * 0.16, h * high, 0.07),
            TAIL,
        );
    }
    // The grille, the bumpers and the plates.
    if body == Body::Electric {
        // Nothing to cool: a strip of light from lamp to lamp at either end.
        for (end, out, high, light) in [(0.0, 0.02, 0.36, LAMP), (1.0, -0.02, 0.52, TAIL)] {
            push_box(
                mesh,
                Vec3::new(0.0, floor + h * high, at_z(end) + out),
                Vec3::new(w * 0.6, h * 0.02, 0.06),
                light,
            );
        }
    } else {
        push_box(
            mesh,
            Vec3::new(0.0, floor + h * 0.33, at_z(0.0) + 0.01),
            Vec3::new(w * 0.42, h * 0.08, 0.05),
            DARK,
        );
    }
    for (end, out) in [(0.0, 1.0), (1.0, -1.0)] {
        push_box(
            mesh,
            Vec3::new(0.0, floor + h * 0.225, at_z(end) + out * 0.05),
            Vec3::new(w * 0.8, h * 0.07, 0.1),
            DARK,
        );
        push_box(
            mesh,
            Vec3::new(
                0.0,
                floor + h * if end > 0.5 { 0.38 } else { 0.225 },
                at_z(end) + out * 0.02,
            ),
            Vec3::new(0.3, 0.13, 0.06),
            PLATE,
        );
    }
    if body == Body::Pickup {
        // The bed is open: its floor is seen as a dark hollow.
        let (from, to) = (0.60, 0.975);
        push_box(
            mesh,
            Vec3::new(0.0, top_at(0.8) + 0.002, at_z((from + to) * 0.5)),
            Vec3::new(w * 0.8, 0.012, l * (to - from)),
            DARK,
        );
    }
}

/// Where the light bar of a police car of a size is, from its origin
/// `ground_drop` above the road: the middle of its left and its right half, and
/// how large each half is, in metres.
pub(crate) fn police_lights(size: Vec3, ground_drop: f32) -> ([Vec3; 2], Vec3) {
    let y = size.y + 0.05 - ground_drop;
    let half = Vec3::new(size.x * 0.28, 0.1, 0.26);
    (
        [-1.0, 1.0].map(|side| Vec3::new(side * size.x * 0.16, y, size.z * 0.02)),
        half,
    )
}

/// Adds a police car: a saloon painted `color` with pale doors, a guard on its
/// nose and a bar of lights on its roof.
pub(crate) fn push_police_car(
    mesh: &mut MeshData,
    size: Vec3,
    floor: f32,
    color: [f32; 4],
    drop: f32,
) {
    const DOORS: [f32; 4] = [0.86, 0.87, 0.88, 1.0];
    const LIGHTS: [[f32; 4]; 2] = [[0.45, 0.02, 0.02, 1.0], [0.02, 0.06, 0.45, 1.0]];
    push_car(mesh, size, floor, color, drop);
    let (w, h, l) = (size.x, size.y, size.z);
    for side in [-1.0, 1.0] {
        // The doors, a little outside the paint.
        push_box(
            mesh,
            Vec3::new(side * (w * 0.5 + 0.004), floor + h * 0.4, l * 0.02),
            Vec3::new(0.014, h * 0.3, l * 0.36),
            DOORS,
        );
        push_box(
            mesh,
            Vec3::new(side * w * 0.2, floor + h * 0.36, -l * 0.5 - 0.06),
            Vec3::new(0.05, h * 0.26, 0.06),
            DARK,
        );
    }
    let (halves, half) = police_lights(size, -floor);
    for (at, light) in halves.into_iter().zip(LIGHTS) {
        push_box(mesh, at, half, light);
    }
}

/// The glass, the posts and the roof over the body of a car.
fn add_cabin(
    mesh: &mut MeshData,
    cabin: &Cabin,
    size: Vec3,
    floor: f32,
    color: [f32; 4],
    top_at: &dyn Fn(f32) -> f32,
    at_z: &dyn Fn(f32) -> f32,
) {
    let half = size.x * 0.5;
    let roof_y = floor + size.y - ROOF_M;
    let (wide, narrow) = (half * 0.92, half * 0.74);
    let foot = |along: f32, side: f32| Vec3::new(side * wide, top_at(along) - 0.02, at_z(along));
    let roof = |along: f32, side: f32| Vec3::new(side * narrow, roof_y, at_z(along));
    let (a, b) = cabin.foot;
    let (c, d) = cabin.roof;
    // Windscreen, back window and the two sides.
    let faces = [
        [foot(a, 1.0), foot(a, -1.0), roof(c, -1.0), roof(c, 1.0)],
        [foot(b, -1.0), foot(b, 1.0), roof(d, 1.0), roof(d, -1.0)],
        [foot(b, 1.0), foot(a, 1.0), roof(c, 1.0), roof(d, 1.0)],
        [foot(a, -1.0), foot(b, -1.0), roof(d, -1.0), roof(c, -1.0)],
    ];
    for face in faces {
        push_face(mesh, face, GLASS);
    }
    // The roof, with its edge turned down a little.
    let edge = |along: f32, side: f32| roof(along, side) + Vec3::new(side * 0.03, 0.0, 0.0);
    let crown =
        |along: f32, side: f32| Vec3::new(side * (narrow - 0.08), roof_y + ROOF_M, at_z(along));
    let (front, back) = (c - 0.012, d + 0.012);
    let (rise, fall) = (c + 0.04, d - 0.03);
    push_face(
        mesh,
        [
            crown(rise, -1.0),
            crown(fall, -1.0),
            crown(fall, 1.0),
            crown(rise, 1.0),
        ],
        color,
    );
    push_face(
        mesh,
        [
            edge(front, 1.0),
            edge(front, -1.0),
            crown(rise, -1.0),
            crown(rise, 1.0),
        ],
        color,
    );
    push_face(
        mesh,
        [
            edge(back, -1.0),
            edge(back, 1.0),
            crown(fall, 1.0),
            crown(fall, -1.0),
        ],
        color,
    );
    push_face(
        mesh,
        [
            edge(back, 1.0),
            edge(front, 1.0),
            crown(rise, 1.0),
            crown(fall, 1.0),
        ],
        color,
    );
    push_face(
        mesh,
        [
            edge(front, -1.0),
            edge(back, -1.0),
            crown(fall, -1.0),
            crown(rise, -1.0),
        ],
        color,
    );
    for side in [-1.0, 1.0] {
        push_post(mesh, foot(a, side), roof(c, side), color);
        push_post(mesh, foot(b, side), roof(d, side), color);
        for post in cabin.posts {
            let along = c + (d - c) * post;
            let below = a + (b - a) * (0.18 + 0.64 * post);
            push_post(mesh, foot(below, side), roof(along, side), DARK);
        }
    }
}

/// How thick the roof is in the middle, in metres.
const ROOF_M: f32 = 0.05;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dented_car_stays_the_kind_it_is_and_every_kind_is_painted_once() {
        let size = Vec3::new(1.8, 1.45, 4.4);
        let mut kinds = Vec::new();
        for step in 0..60_u8 {
            let paint = [
                0.2 + f32::from(step) * 0.01,
                0.4,
                0.8 - f32::from(step) * 0.009,
                1.0,
            ];
            let kind = Body::of(drawn_size(size, paint));
            let sooty = paint.map(|channel| channel * 0.25);
            assert_eq!(Body::of(drawn_size(size, sooty)), kind);
            if !kinds.contains(&kind) {
                kinds.push(kind);
            }
        }
        assert_eq!(kinds.len(), 5, "{kinds:?}");
    }

    #[test]
    fn a_car_stays_within_its_size_but_for_its_mirrors() {
        for by in [
            Vec3::ONE,
            Vec3::new(1.0, 1.06, 0.93),
            Vec3::new(1.02, 1.19, 1.12),
            Vec3::new(1.0, ELECTRIC_TALLER, 1.0),
        ] {
            let size = Vec3::new(1.8 * by.x, 1.45 * by.y, 4.4 * by.z);
            let mut mesh = MeshData::default();
            push_car(&mut mesh, size, -0.52, [0.5, 0.1, 0.1, 1.0], 0.52);
            assert_eq!(mesh.validate(), Ok(()));
            let most = |axis: usize| {
                mesh.positions
                    .iter()
                    .map(|position| position[axis].abs())
                    .fold(0.0, f32::max)
            };
            assert!(most(0) < size.x * 0.5 + 0.16, "{}", most(0));
            assert!(most(2) < size.z * 0.5 + 0.05, "{}", most(2));
            assert!(mesh.triangle_count() < 900, "{}", mesh.triangle_count());
        }
    }
}
