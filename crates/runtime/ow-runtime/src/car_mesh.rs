//! The look of a car: a body with rounded edges, glass between its posts,
//! wheels in their arches, lamps, and what else a car has on its outside.

use crate::apart::Marks;
use crate::bike_mesh::tube;
use crate::car_carrier_mesh::push_car_carrier;
use crate::golf_cart_mesh::push_golf_cart;
use crate::primitives::{push_box, push_wheel_of, shade};
use crate::tow_truck_mesh::push_tow_truck;
use crate::trailer_mesh::push_trailer;
use crate::van_mesh::{push_box_truck, push_van};
use ow_math::Vec3;
use ow_port_render::MeshData;
use ow_vehicles::{CarKind, car_part};

mod cab;
mod cabin;
mod windows;
pub(crate) use cab::{driver_at, has_cab, push_cab};
pub(crate) use cabin::{DRIVER_M, driver_in, push_inside, take_panes};
pub(crate) use windows::{open_windows, push_pane};

pub(crate) const GLASS: [f32; 4] = [0.05, 0.07, 0.09, 1.0];
/// The top of a window, where the sky is seen in it.
const GLASS_HIGH: [f32; 4] = [0.15, 0.2, 0.25, 1.0];

/// The windows of buses, trucks and other working vehicles.
pub(crate) const CAB_GLASS: [f32; 4] = [0.05, 0.08, 0.1, 1.0];

/// Whether a colour is that of a vehicle's windows.
pub(crate) fn is_glass(color: [f32; 4]) -> bool {
    [GLASS, GLASS_HIGH, CAB_GLASS].contains(&color)
}

const DARK: [f32; 4] = [0.035, 0.035, 0.04, 1.0];
const RIM: [f32; 4] = [0.42, 0.43, 0.45, 1.0];
pub(crate) const LAMP: [f32; 4] = [0.95, 0.93, 0.8, 1.0];
pub(crate) const TAIL: [f32; 4] = [0.6, 0.03, 0.03, 1.0];
/// The lamps that blink, and those that shine when a car goes back.
const BLINKER: [f32; 4] = [0.8, 0.32, 0.03, 1.0];
const REVERSING: [f32; 4] = [0.7, 0.7, 0.7, 1.0];
/// How far out the parts of a lamp are from its end of the car, in metres.
const BEFORE_LAMP_M: f32 = 0.018;
const PLATE: [f32; 4] = [0.85, 0.85, 0.82, 1.0];

/// The side of a body from the sill to the middle of its top: how far out it is, as a
/// share of the half width there, and how high, as a share of the height there.
const SIDE: [(f32, f32); 6] = [
    (0.94, 0.0),
    (0.995, 0.25),
    (0.99, 0.68),
    (0.955, 0.88),
    (0.86, 0.985),
    (0.45, 1.0),
];
/// How high on the side the handles of the doors are, the same.
const HANDLE_UP: f32 = 0.78;
/// How thick a post between two windows is, in metres.
const POST_M: f32 = 0.055;
/// How much larger than its wheel an arch is.
const ARCH: f32 = 1.17;
/// The gap between two doors, in metres.
const GAP_M: f32 = 0.015;
/// How thick the end of the exhaust is, as a radius in metres.
const EXHAUST_M: f32 = 0.028;

/// Whether a car that was made in `color` is electric.
pub(crate) fn is_electric([r, g, b, _]: [f32; 4]) -> bool {
    CarKind::of_paint([r, g, b]).is_electric()
}

/// The width, height and length a car painted `color` is drawn with, when its
/// rules say a saloon is `size`. Cars of different kinds are on the road, and the
/// kind comes from the paint.
pub(crate) fn drawn_size(size: Vec3, [r, g, b, _]: [f32; 4]) -> Vec3 {
    CarKind::of_paint([r, g, b]).size_m(size)
}

/// Whether the boot of a kind of car has a lid of its own behind the window.
fn has_boot(body: CarKind) -> bool {
    matches!(body, CarKind::Saloon | CarKind::Sports)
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

/// How the body of a kind of car is drawn. Vans, trucks, golf carts and trailers have a mesh of
/// their own.
trait Body: Sized {
    fn stations(self) -> &'static [Station];
    fn along(self, stretch: usize) -> Vec<Station>;
    fn cabin(self) -> Cabin;
}

impl Body for CarKind {
    /// The top of the body from front to back.
    fn stations(self) -> &'static [Station] {
        match self {
            Self::Sports => &[
                (0.0, 0.82, 0.36),
                (0.015, 0.92, 0.44),
                (0.08, 0.99, 0.53),
                (0.20, 1.0, 0.63),
                (0.72, 1.0, 0.70),
                (0.93, 0.98, 0.73),
                (0.99, 0.93, 0.70),
                (1.0, 0.86, 0.58),
            ],
            Self::Saloon
            | Self::Van
            | Self::BoxTruck
            | Self::TowTruck
            | Self::CarCarrier
            | Self::GolfCart
            | Self::Trailer => &[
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

    /// The same with more places between those that are far apart, on a curve through them.
    fn along(self, stretch: usize) -> Vec<Station> {
        let stations = self.stations();
        let at = |index: usize| stations.get(index).copied();
        let mut along = Vec::new();
        for (index, from) in stations.iter().enumerate() {
            along.push(*from);
            let Some(to) = at(index + 1).filter(|to| to.0 - from.0 > 0.12) else {
                continue;
            };
            let before = index.checked_sub(1).and_then(at).unwrap_or(*from);
            let after = at(index + 2).unwrap_or(to);
            // The slope at a station is that between its neighbours, and nothing at a crest.
            let slope = |a: f32, b: f32, c: f32, wide: f32| {
                if (b - a) * (c - b) <= 0.0 {
                    0.0
                } else {
                    (c - a) / wide.max(1e-3)
                }
            };
            for step in 1..stretch {
                let t = step as f32 / stretch as f32;
                let long = to.0 - from.0;
                let curve = |a: f32, b: f32, c: f32, d: f32| {
                    let first = slope(a, b, c, to.0 - before.0) * long;
                    let last = slope(b, c, d, after.0 - from.0) * long;
                    let (t2, t3) = (t * t, t * t * t);
                    b * (2.0 * t3 - 3.0 * t2 + 1.0)
                        + first * (t3 - 2.0 * t2 + t)
                        + c * (3.0 * t2 - 2.0 * t3)
                        + last * (t3 - t2)
                };
                along.push((
                    from.0 + long * t,
                    curve(before.1, from.1, to.1, after.1),
                    curve(before.2, from.2, to.2, after.2),
                ));
            }
        }
        along
    }

    fn cabin(self) -> Cabin {
        match self {
            Self::Sports => Cabin {
                foot: (0.32, 0.90),
                roof: (0.48, 0.66),
                posts: &[0.8],
            },
            Self::Saloon
            | Self::Van
            | Self::BoxTruck
            | Self::TowTruck
            | Self::CarCarrier
            | Self::GolfCart
            | Self::Trailer => Cabin {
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

/// A place with how far out it is times `by`, so that -1 puts it on the other side.
fn mirrored(place: Vec3, by: f32) -> Vec3 {
    Vec3::new(place.x * by, place.y, place.z)
}

/// Adds a curved sheet through rows of places, lit as one smooth surface. Each row has as
/// many places as the first; the sheet is seen from where a row goes counter-clockwise
/// before the next one.
fn push_sheet(mesh: &mut MeshData, rows: &[Vec<Vec3>], color: [f32; 4]) {
    let wide = rows.first().map_or(0, Vec::len);
    let at = |row: usize, place: usize| rows.get(row).and_then(|row| row.get(place)).copied();
    let base = mesh.positions.len() as u32;
    for row in 0..rows.len() {
        for place in 0..wide {
            let here = at(row, place).unwrap_or(Vec3::ZERO);
            // The surface lies along what is before and after on either way.
            let along = at(row, place + 1).unwrap_or(here)
                - place
                    .checked_sub(1)
                    .and_then(|it| at(row, it))
                    .unwrap_or(here);
            let onward = at(row + 1, place).unwrap_or(here)
                - row
                    .checked_sub(1)
                    .and_then(|it| at(it, place))
                    .unwrap_or(here);
            let normal = along.cross(onward).normalize_or(Vec3::Y);
            mesh.positions.push(here.to_array());
            mesh.normals.push(normal.to_array());
            mesh.colors.push(color);
        }
    }
    let wide = wide as u32;
    for row in 1..rows.len() as u32 {
        for place in 1..wide {
            let (a, b) = (
                base + (row - 1) * wide + place - 1,
                base + (row - 1) * wide + place,
            );
            let (c, d) = (a + wide, b + wide);
            mesh.indices.extend([a, b, d, a, d, c]);
        }
    }
}

/// Adds a straight post of a few centimetres between two places.
pub(crate) fn push_post(mesh: &mut MeshData, from: Vec3, to: Vec3, color: [f32; 4]) {
    push_line(mesh, POST_M, (from, to), color);
}

/// The same `wide_m` metres thick, from the first place to the second.
pub(crate) fn push_line(
    mesh: &mut MeshData,
    wide_m: f32,
    (from, to): (Vec3, Vec3),
    color: [f32; 4],
) {
    let way = (to - from).normalize_or(Vec3::ZERO);
    let side = if way.x.abs() > 0.7 { Vec3::Z } else { Vec3::X };
    let across = way.cross(side).normalize_or(Vec3::ZERO) * (wide_m * 0.5);
    let over = across.cross(way).normalize_or(Vec3::ZERO) * (wide_m * 0.5);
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

/// How round the round parts of a car are.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Rounds {
    /// How many sides its tyres, their arches and their rims have.
    wheel: u32,
    arch: u32,
    rim: u32,
    /// How many pieces a long stretch of its body is drawn in.
    stretch: usize,
    /// Whether its rims have spokes with room between them, and not holes.
    has_spokes: bool,
}

impl Rounds {
    /// Of a car among many, and of one that is looked at from close by.
    const PLAIN: Self = Self {
        wheel: 12,
        arch: 11,
        rim: 10,
        stretch: 2,
        has_spokes: false,
    };
    const FINE: Self = Self {
        wheel: 28,
        arch: 26,
        rim: 24,
        stretch: 4,
        has_spokes: true,
    };

    /// How round a car is that is looked at from close by, or not.
    pub(crate) fn of(is_near: bool) -> Self {
        if is_near { Self::FINE } else { Self::PLAIN }
    }
}

/// How many spokes a rim has; from where to where the room between two of them is, as shares of
/// the radius of the tyre; and how wide it is there to each side, in radians.
const SPOKES: u32 = 7;
const BETWEEN_SPOKES: [(f32, f32); 2] = [(0.19, 0.2), (0.54, 0.34)];

/// Adds the rim of a wheel on a side of a car: its disc, and what is dark in it.
fn push_rim(mesh: &mut MeshData, (at, radius): (Vec3, f32), floor: f32, side: f32, rounds: Rounds) {
    push_disc(mesh, rounds.rim, at, radius * 0.62, floor, side, RIM);
    let out = Vec3::X * side * 0.003;
    let on = |share: f32, angle: f32| {
        at + out + Vec3::new(0.0, angle.cos(), angle.sin()) * radius * share
    };
    if !rounds.has_spokes {
        for hole in 0..5 {
            let angle = hole as f32 / 5.0 * std::f32::consts::TAU;
            push_disc(mesh, 4, on(0.4, angle), radius * 0.13, floor, side, DARK);
        }
        return;
    }
    for spoke in 0..SPOKES {
        let angle = spoke as f32 / SPOKES as f32 * std::f32::consts::TAU;
        let [(near, narrow), (far, wide)] = BETWEEN_SPOKES;
        let mut corners = [
            on(near, angle - narrow),
            on(far, angle - wide),
            on(far, angle + wide),
            on(near, angle + narrow),
        ];
        if side < 0.0 {
            corners.reverse();
        }
        push_face(mesh, corners, DARK);
    }
    push_disc(mesh, 10, at + out, radius * 0.09, floor, side, DARK);
}

/// Adds a car so many metres wide, high and long that stands on `floor`,
/// facing -Z, painted `color`, and marks its parts.
pub(crate) fn push_car(
    mesh: &mut MeshData,
    dims: (Vec3, f32, f32),
    color: [f32; 4],
    marks: &mut Marks,
) {
    push_car_of(mesh, dims, color, marks, Rounds::PLAIN);
}

/// The same as round as `rounds` says.
pub(crate) fn push_car_of(
    mesh: &mut MeshData,
    (size, floor, drop): (Vec3, f32, f32),
    color: [f32; 4],
    marks: &mut Marks,
    rounds: Rounds,
) {
    let (w, h, l) = (size.x, size.y, size.z);
    let body = CarKind::of_size(size);
    match body {
        CarKind::Van => return push_van(mesh, (size, floor), color, marks),
        CarKind::BoxTruck => return push_box_truck(mesh, (size, floor), color, marks),
        CarKind::TowTruck => return push_tow_truck(mesh, (size, floor), color, marks),
        CarKind::CarCarrier => return push_car_carrier(mesh, (size, floor), color, marks),
        CarKind::GolfCart => return push_golf_cart(mesh, size, floor, color),
        CarKind::Trailer => return push_trailer(mesh, size, floor, color),
        _ => {}
    }
    // Sports cars have two doors, and their boot has a lid like that of a saloon.
    let two_doors = matches!(body, CarKind::Pickup | CarKind::Sports);
    let radius = (size.z.min(4.6) * 0.073).min(drop);
    let low = floor + radius * 0.55;
    let half = w * 0.5;
    let at_z = |share: f32| (share - 0.5) * l;

    // The body: a sheet over it from sill to sill, and a dark floor under it.
    let stations = body.along(rounds.stretch);
    let foot_at = |along: f32| {
        // The ends curve up from below.
        let end = (0.5 - (along - 0.5).abs()).min(0.06) / 0.06;
        low + (1.0 - end) * radius * 0.45
    };
    let row = |(along, wide, high): &Station| -> Vec<Vec3> {
        let (z, foot, top) = (at_z(*along), foot_at(*along), floor + h * high);
        let place = |side: f32, (out, up): (f32, f32)| {
            Vec3::new(side * half * wide * out, foot + (top - foot) * up, z)
        };
        let right = SIDE.iter().map(|at| place(1.0, *at));
        right
            .chain(SIDE.iter().rev().map(|at| place(-1.0, *at)))
            .collect()
    };
    let rows: Vec<Vec<Vec3>> = stations.iter().map(row).collect();
    push_sheet(mesh, &rows, color);
    // Level but for its ends, which curve up.
    let level = |(along, ..): &&Station| (*along - 0.5).abs() < 0.44;
    let floor_rows: Vec<&Vec<Vec3>> = stations
        .iter()
        .zip(&rows)
        .enumerate()
        .filter(|(index, (station, _))| {
            let beside = |other: usize| stations.get(other).as_ref().is_some_and(level);
            !level(station) || !(beside(index.wrapping_sub(1)) && beside(index + 1))
        })
        .map(|(_, (_, row))| row)
        .collect();
    for pair in floor_rows.windows(2) {
        if let [front, back] = pair
            && let (Some(a), Some(b)) = (front.first(), front.last())
            && let (Some(c), Some(d)) = (back.first(), back.last())
        {
            push_face(mesh, [*b, *a, *c, *d], DARK);
        }
    }
    let paint = shade(color, 0.92);
    for (end, is_front) in [(rows.first(), true), (rows.last(), false)] {
        let Some(end) = end else { continue };
        // Across from side to side, from the sill up.
        for number in 1..SIDE.len() {
            let across = end.len() - 1;
            let four = [number - 1, number, across - number, across - number + 1];
            let mut corners = four.map(|place| end.get(place).copied().unwrap_or(Vec3::ZERO));
            if is_front {
                corners.reverse();
            }
            push_face(mesh, corners, paint);
        }
    }

    // The height of the top of the body at a place along it.
    let station_at = |share: f32| {
        let mut found = stations.last().copied().unwrap_or((1.0, 1.0, 0.6));
        for pair in stations.windows(2) {
            if let [a, b] = pair
                && (a.0..=b.0).contains(&share)
            {
                let part = (share - a.0) / (b.0 - a.0).max(1e-6);
                found = (share, a.1 + (b.1 - a.1) * part, a.2 + (b.2 - a.2) * part);
            }
        }
        found
    };
    let top_at = |share: f32| floor + h * station_at(share).2;
    // The place on the right side of the body at a height, as a share of it.
    let skin = |share: f32, up: f32| {
        let (_, wide, _) = station_at(share);
        let foot = foot_at(share);
        let mut out = 1.0;
        for pair in SIDE.windows(2) {
            if let [a, b] = pair
                && (a.1..=b.1).contains(&up)
            {
                out = a.0 + (b.0 - a.0) * (up - a.1) / (b.1 - a.1).max(1e-6);
            }
        }
        Vec3::new(
            half * wide * out,
            foot + (top_at(share) - foot) * up,
            at_z(share),
        )
    };
    let window = add_cabin(mesh, body, size, floor, color, (&top_at, &at_z), marks);
    // What the parts of the body leave open, and those that hang from it by themselves.
    if marks.is_open(car_part::HOOD) {
        push_engine_room(mesh, size, floor, color);
        let from = mesh.positions.len();
        push_lid(mesh, size, floor, color, (0.0, SHUT_OVER_M));
        marks.mark(car_part::HOOD, from, mesh);
    }
    if marks.is_open(car_part::TRUNK) {
        push_trunk(mesh, body, (size, floor), color, &skin, marks);
    }
    for (side, part) in [(-1.0, car_part::LEFT_DOOR), (1.0, car_part::RIGHT_DOOR)] {
        if marks.is_open(part) {
            let of_side = |at: Vec3| mirrored(at, side);
            let from_to = door_of(body);
            push_door(
                mesh,
                (side, part),
                from_to,
                color,
                (&|along, up| of_side(skin(along, up)), &|along, up| {
                    of_side(window(along, up))
                }),
                marks,
            );
        }
    }

    // The wheels, in their arches.
    let (front_axle, rear_axle) = (0.19, if body == CarKind::Pickup { 0.76 } else { 0.79 });
    for side in [-1.0_f32, 1.0] {
        for axle in [front_axle, rear_axle] {
            let middle = Vec3::new(side * (half + 0.003), floor + radius, at_z(axle));
            push_disc(mesh, rounds.arch, middle, radius * ARCH, low, side, DARK);
            let hub = Vec3::new(side * (half - 0.095), floor + radius, at_z(axle));
            let part = car_part::WHEELS + usize::from(axle > 0.5) * 2 + usize::from(side > 0.0);
            if marks.is_open(part) {
                let disc = Vec3::new(side * (half + 0.006), hub.y, hub.z);
                push_disc(mesh, rounds.rim, disc, radius * 0.5, floor, side, RIM);
            }
            let from = mesh.positions.len();
            push_wheel_of(mesh, rounds.wheel, (hub, radius, 0.21), DARK);
            let face = Vec3::new(side * (half + 0.013), hub.y, hub.z);
            push_rim(mesh, (face, radius), floor, side, rounds);
            marks.mark(part, from, mesh);
        }
        // The gaps round the doors, and their handles.
        let cabin = body.cabin();
        let (from, to) = doors_of(body);
        let doors: &[f32] = if two_doors {
            &[0.0, 1.0]
        } else {
            &[0.0, 0.5, 1.0]
        };
        for (number, door) in doors.iter().enumerate() {
            let along = from + (to - from) * door;
            // The gap follows the side of the body, just proud of it.
            let gap = |up: f32, back: f32| {
                let at = skin(along, up);
                Vec3::new(side * (at.x + 0.006), at.y, at.z + side * back)
            };
            for (from, to) in [(0.04, 0.25), (0.25, 0.68), (0.68, 0.88)] {
                push_face(
                    mesh,
                    [
                        gap(from, GAP_M * 0.5),
                        gap(from, -GAP_M * 0.5),
                        gap(to, -GAP_M * 0.5),
                        gap(to, GAP_M * 0.5),
                    ],
                    DARK,
                );
            }
            if number > 0 {
                // The handle: its top and its outside are all that is seen.
                let at = mirrored(skin(along, HANDLE_UP), side) - Vec3::Z * 0.13;
                let corner = |out: f32, up: f32, back: f32| {
                    at + Vec3::new(side * out, up * 0.013, side * back * 0.07)
                };
                let metal = shade(color, 0.7);
                for (low, high) in [((0.025, -1.0), (0.022, 1.0)), ((0.022, 1.0), (-0.01, 1.2))] {
                    push_face(
                        mesh,
                        [
                            corner(low.0, low.1, 1.0),
                            corner(low.0, low.1, -1.0),
                            corner(high.0, high.1, -1.0),
                            corner(high.0, high.1, 1.0),
                        ],
                        metal,
                    );
                }
            }
        }
        // A mirror.
        let from = mesh.positions.len();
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
        let mirror = if side < 0.0 {
            car_part::LEFT_MIRROR
        } else {
            car_part::RIGHT_MIRROR
        };
        marks.mark(mirror, from, mesh);
        // Lamps at the corners.
        let nose = floor + h * 0.36;
        push_box(
            mesh,
            Vec3::new(side * half * 0.68, nose, at_z(0.0) + 0.02),
            Vec3::new(w * 0.2, h * 0.075, 0.07),
            LAMP,
        );
        let tail = floor + h * if has_boot(body) { 0.47 } else { 0.52 };
        let high = if has_boot(body) { 0.085 } else { 0.14 };
        push_box(
            mesh,
            Vec3::new(side * half * 0.74, tail, at_z(1.0) - 0.02),
            Vec3::new(w * 0.16, h * high, 0.07),
            TAIL,
        );
    }
    // The grille, the bumpers and the plates.
    if body == CarKind::Electric {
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
        let grille = Vec3::new(0.0, floor + h * 0.33, at_z(0.0) - 0.015);
        push_panel(mesh, grille, (w * 0.42, h * 0.08), DARK);
    }
    for (end, out, bumper) in [
        (0.0, 1.0, car_part::FRONT_BUMPER),
        (1.0, -1.0, car_part::REAR_BUMPER),
    ] {
        if marks.is_open(bumper) {
            // The beam that was behind it, a little proud of the body.
            let beam = Vec3::new(0.0, floor + h * 0.225, at_z(end) - out * 0.006);
            push_panel(mesh, beam, (w * 0.7, h * 0.05), shade(RIM, 0.5));
        }
        let from = mesh.positions.len();
        push_box(
            mesh,
            Vec3::new(0.0, floor + h * 0.225, at_z(end) + out * 0.038),
            Vec3::new(w * 0.8, h * 0.07, 0.1),
            DARK,
        );
        let high = if end > 0.5 { 0.38 } else { 0.225 };
        let plate = Vec3::new(0.0, floor + h * high, at_z(end) - out * 0.02);
        push_panel(mesh, plate, (0.3, 0.13), PLATE);
        marks.mark(bumper, from, mesh);
    }
    add_trim(mesh, body, (size, floor, low, foot_at(1.0)), &top_at, &at_z);
    if body == CarKind::Pickup {
        // A dark cover lies over the bed, clear of the body's rounded back.
        let (from, to) = (0.60, 0.975);
        let highest = top_at(from).max(top_at(0.8)).max(top_at(to));
        push_box(
            mesh,
            Vec3::new(0.0, highest + 0.005, at_z((from + to) * 0.5)),
            Vec3::new(w * 0.8, 0.03, l * (to - from)),
            DARK,
        );
    }
}

/// Adds the small parts of a car's outside: the blinkers and the reversing lamps, the line
/// under the lid of its boot, sills between the wheels, wipers and an exhaust. `low` is where
/// its body begins, and `ends_at` where it does at its tail.
fn add_trim(
    mesh: &mut MeshData,
    body: CarKind,
    (size, floor, low, ends_at): (Vec3, f32, f32, f32),
    top_at: &dyn Fn(f32) -> f32,
    at_z: &dyn Fn(f32) -> f32,
) {
    let (w, h, l) = (size.x, size.y, size.z);
    let half = w * 0.5;
    let up = |share: f32| floor + h * share;
    let (tail, nose) = (at_z(1.0), at_z(0.0));
    let lamp = if has_boot(body) { 0.445 } else { 0.475 };
    for side in [-1.0_f32, 1.0] {
        for (across, wide, color) in [(0.68, 0.075, BLINKER), (0.77, 0.055, REVERSING)] {
            let middle = Vec3::new(side * half * across, up(lamp), tail + BEFORE_LAMP_M);
            push_panel(mesh, middle, (w * wide, h * 0.03), color);
        }
        let middle = Vec3::new(side * half * 0.8, up(0.345), nose - BEFORE_LAMP_M);
        push_panel(mesh, middle, (w * 0.09, h * 0.025), BLINKER);
        // The sill between the arches, a little under the doors.
        let sill = |along: f32, up: f32| Vec3::new(side * (half + 0.004), low + up, l * along);
        let (front, back) = if side > 0.0 {
            (0.19, -0.21)
        } else {
            (-0.21, 0.19)
        };
        push_face(
            mesh,
            [
                sill(front, -0.01),
                sill(back, -0.01),
                sill(back, 0.06),
                sill(front, 0.06),
            ],
            DARK,
        );
    }
    // The gap under the lid of the boot, or of the door at the back.
    let gap = Vec3::new(0.0, up(0.315), tail + 0.006);
    push_panel(mesh, gap, (w * 0.74, GAP_M), DARK);
    let cabin = body.cabin();
    let foot = Vec3::new(
        0.0,
        top_at(cabin.foot.0) + 0.012,
        at_z(cabin.foot.0) - BULGE_M,
    );
    for start in [-0.42_f32, 0.12] {
        let from = foot + Vec3::new(half * start, 0.0, 0.03);
        let to = foot + Vec3::new(half * (start + 0.58), 0.02, -0.005);
        let thick = Vec3::new(0.0, 0.012, -0.018);
        push_face(mesh, [to, from, from + thick, to + thick], DARK);
    }
    if body != CarKind::Electric {
        // Close under the end of the body, which curves up there, and into it farther in.
        let at = |z: f32| Vec3::new(half * 0.55, ends_at - 0.012, z);
        tube(mesh, at(tail - 0.4), at(tail + 0.02), EXHAUST_M, RIM);
    }
}

/// Adds a flat panel so wide and high that looks ahead where it is before the middle of the
/// car, and back where it is behind it.
fn push_panel(mesh: &mut MeshData, middle: Vec3, (wide, high): (f32, f32), color: [f32; 4]) {
    let out = if middle.z < 0.0 { -0.5 } else { 0.5 };
    let corner = |x: f32, y: f32| middle + Vec3::new(x * wide * out, y * high * 0.5, 0.0);
    let corners = [
        corner(-1.0, -1.0),
        corner(1.0, -1.0),
        corner(1.0, 1.0),
        corner(-1.0, 1.0),
    ];
    push_face(mesh, corners, color);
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

/// What dust and mud look like on a car, how much of its paint they hide at most, and how much of
/// that high up on it.
const DUST: [f32; 3] = [0.32, 0.26, 0.18];
const DUST_HIDES: f32 = 0.92;
const DUST_HIGH_UP: f32 = 0.5;

/// How dirty a car of this colour is, 0 to 1, and its colour without that.
pub(crate) fn dirt_in(color: [f32; 4]) -> (f32, [f32; 4]) {
    let [r, g, b, strength] = color;
    (ow_vehicles::dirt_of_paint(strength), [r, g, b, 1.0])
}

/// How dark tyres, floors and mats are at most, and how much bluer than they are red.
const RUBBER_MOST: f32 = 0.081;
const RUBBER_BLUER: (f32, f32) = (1e-4, 0.011);

/// Whether a colour is that of tyres, seals and bumpers.
pub(crate) fn is_rubber([red, green, blue, _]: [f32; 4]) -> bool {
    red == green && red < RUBBER_MOST && (RUBBER_BLUER.0..RUBBER_BLUER.1).contains(&(blue - red))
}

/// Puts dirt on a car of a paint whose wheels stand on `floor`, more the lower down, and none on
/// its windows and lamps. `dirt` is 0 to 1. Dust dulls the coat over the paint, which is in the
/// alpha of each vertex, and tyres have none.
pub(crate) fn soil(mesh: &mut MeshData, (size, floor): (Vec3, f32), paint: [f32; 4], dirt: f32) {
    if dirt <= 0.0 {
        return;
    }
    const KEPT_CLEAN: [[f32; 4]; 6] = [GLASS, GLASS_HIGH, LAMP, TAIL, BLINKER, REVERSING];
    for (at, color) in mesh.positions.iter().zip(&mut mesh.colors) {
        if KEPT_CLEAN.contains(color) {
            continue;
        }
        let up = ((at[1] - floor) / size.y.max(0.1)).clamp(0.0, 1.0);
        // Patches, so that it does not look like paint.
        let patch = 0.85 + 0.15 * (at[0] * 7.3 + at[1] * 11.9 + at[2] * 5.1).sin();
        let share = dirt * DUST_HIDES * (1.0 + (DUST_HIGH_UP - 1.0) * up.sqrt()) * patch;
        let has_coat = is_rubber(paint) || !is_rubber(*color);
        color[3] = if has_coat { 1.0 - share } else { 0.0 };
        for (channel, dust) in color.iter_mut().zip(DUST) {
            *channel += (dust - *channel) * share;
        }
    }
}

/// Adds a police car: a saloon painted `color` with pale doors, a guard on its
/// nose and a bar of lights on its roof.
pub(crate) fn push_police_car(
    mesh: &mut MeshData,
    (size, floor, drop): (Vec3, f32, f32),
    color: [f32; 4],
    marks: &mut Marks,
    rounds: Rounds,
) {
    const DOORS: [f32; 4] = [0.86, 0.87, 0.88, 1.0];
    const LIGHTS: [[f32; 4]; 2] = [[0.45, 0.02, 0.02, 1.0], [0.02, 0.06, 0.45, 1.0]];
    push_car_of(mesh, (size, floor, drop), color, marks, rounds);
    let (w, h, l) = (size.x, size.y, size.z);
    for side in [-1.0, 1.0] {
        // The doors, a little outside the paint: the front one goes with the door.
        for (is_front, z, long) in [(true, -0.065, 0.19), (false, 0.115, 0.17)] {
            let from = mesh.positions.len();
            push_box(
                mesh,
                Vec3::new(side * (w * 0.5 + 0.004), floor + h * 0.4, l * z),
                Vec3::new(0.014, h * 0.3, l * long),
                DOORS,
            );
            if is_front {
                let door = if side < 0.0 {
                    car_part::LEFT_DOOR
                } else {
                    car_part::RIGHT_DOOR
                };
                marks.mark(door, from, mesh);
            }
        }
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

/// Adds the open hood of a car of a size, without the car: the dark room of the engine, what
/// is in it and the hood over it, held up by a rod.
pub(crate) fn push_open_hood(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    push_engine_room(mesh, size, floor, color);
    let rod = push_lid(mesh, size, floor, color, (HOOD_UP_RAD, HOOD_OVER_M));
    push_line(mesh, HOOD_ROD_M, rod, RIM);
}

/// Where a hood of a car of a size begins and ends, as shares of its length, and the place
/// on it so far along, so far to the right as a share of its half width, and so many metres
/// over it.
fn hood_of(size: Vec3, floor: f32) -> ((f32, f32), impl Fn(f32, f32, f32) -> Vec3 + use<>) {
    let body = CarKind::of_size(size);
    let stations = body.along(Rounds::PLAIN.stretch);
    let at = move |along: f32, side: f32, up_m: f32| {
        let (wide, high) = shares_at(&stations, along);
        Vec3::new(
            side * size.x * 0.5 * wide * HOOD_WIDE,
            floor + size.y * high + up_m,
            (along - 0.5) * size.z,
        )
    };
    let back = body.cabin().foot.0 - HOOD_BEFORE_SCREEN;
    ((HOOD_FROM, back), at)
}

/// Adds the room under a hood with the engine in it, just over the hood that is drawn shut.
fn push_engine_room(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    let ((front, back), at) = hood_of(size, floor);
    let middle = (front + back) * 0.5;
    let sides = [1.0, -1.0];
    // With a lighter edge.
    for (inside, up_m, paint) in [
        (1.0, HOOD_OVER_M, shade(color, 0.6)),
        (0.93, HOOD_OVER_M * 1.6, DARK),
    ] {
        let rows: Vec<Vec<Vec3>> = [front, middle, back]
            .iter()
            .map(|along| {
                let along = middle + (along - middle) * inside;
                sides
                    .iter()
                    .map(|side| at(along, side * inside, up_m))
                    .collect()
            })
            .collect();
        push_sheet(mesh, &rows, paint);
    }
    for (along, side, half, paint) in ENGINE {
        let along = front + (back - front) * along;
        push_box(
            mesh,
            at(along, side, half[1] * 0.5),
            Vec3::from_array(half),
            paint,
        );
    }
}

/// Adds a hood by itself, turned up by `up_rad` radians about its back edge, `over_m` metres
/// over the one that is drawn shut. Gives where a rod would hold it up, from its foot.
fn push_lid(
    mesh: &mut MeshData,
    size: Vec3,
    floor: f32,
    color: [f32; 4],
    (up_rad, over_m): (f32, f32),
) -> (Vec3, Vec3) {
    let ((front, back), at) = hood_of(size, floor);
    let (hinge, tip) = (at(back, 0.0, over_m), at(front, 0.0, over_m));
    let long_m = hinge.z - tip.z;
    let (sin, cos) = up_rad.sin_cos();
    let raised = |share: f32, side: f32, out_m: f32| {
        let along = back + (front - back) * share;
        let far_m = long_m * share;
        Vec3::new(
            at(along, side, 0.0).x,
            hinge.y + far_m * sin - out_m * cos,
            hinge.z - far_m * cos - out_m * sin,
        )
    };
    for (out_m, paint, order) in [
        (0.0, color, [1.0, -1.0]),
        (HOOD_THICK_M, shade(color, 0.35), [-1.0, 1.0]),
    ] {
        let rows: Vec<Vec<Vec3>> = [1.0, 0.5, 0.0]
            .iter()
            .map(|share| {
                let sides = order.iter();
                sides.map(|side| raised(*share, *side, out_m)).collect()
            })
            .collect();
        push_sheet(mesh, &rows, paint);
    }
    (
        at(front + 0.02, 0.75, over_m),
        raised(0.8, 0.75, HOOD_THICK_M),
    )
}

/// Where the doors of a car begin and end, as shares of its length from the front.
fn doors_of(body: CarKind) -> (f32, f32) {
    let cabin = body.cabin();
    (cabin.foot.0 + 0.05, cabin.roof.1 + 0.03)
}

/// The same for its front doors.
fn door_of(body: CarKind) -> (f32, f32) {
    let (from, to) = doors_of(body);
    let one = if matches!(body, CarKind::Pickup | CarKind::Sports) {
        1.0
    } else {
        0.5
    };
    (from, from + (to - from) * one)
}

/// Adds a sheet that is seen from both sides, `thick_m` metres thick, its far side in
/// `inside`.
fn push_plate(
    mesh: &mut MeshData,
    rows: &[Vec<Vec3>],
    inward: Vec3,
    [color, inside]: [[f32; 4]; 2],
) {
    push_sheet(mesh, rows, color);
    let behind: Vec<Vec<Vec3>> = rows
        .iter()
        .map(|row| row.iter().rev().map(|at| *at + inward).collect())
        .collect();
    push_sheet(mesh, &behind, inside);
}

/// A place on the side of a car: so far along it, as a share of its length, and so far up
/// its panel or its window, as a share of the height there.
type OnSide<'a> = &'a dyn Fn(f32, f32) -> Vec3;

/// Adds what is seen where a front door was, and the door.
fn push_door(
    mesh: &mut MeshData,
    (side, part): (f32, usize),
    (from, to): (f32, f32),
    color: [f32; 4],
    (panel, window): (OnSide<'_>, OnSide<'_>),
    marks: &mut Marks,
) {
    let out = |at: Vec3, by_m: f32| at + Vec3::X * (side * by_m);
    // Rows go up; each goes so that the sheet looks outward.
    let rows = |place: OnSide<'_>, (low, high): (f32, f32), (a, b): (f32, f32), by_m: f32| {
        const STEPS: usize = 4;
        let ends = if side > 0.0 { [b, a] } else { [a, b] };
        let row = |step: usize| {
            let up = low + (high - low) * step as f32 / STEPS as f32;
            let of = |along: &f32| out(place(*along, up), by_m);
            ends.iter().map(of).collect::<Vec<Vec3>>()
        };
        (0..=STEPS).map(row).collect::<Vec<_>>()
    };
    // The dark inside, with the side of a seat in it.
    let edge = 0.006;
    push_sheet(mesh, &rows(panel, DOOR_UP, (from, to), 0.012), INSIDE);
    push_sheet(mesh, &rows(window, (0.0, 0.94), (from, to), 0.014), INSIDE);
    let long = to - from;
    let seat = (from + long * 0.52, from + long * 0.9);
    push_sheet(mesh, &rows(panel, (0.4, DOOR_UP.1), seat, 0.018), SEAT);
    let back = (from + long * 0.76, from + long * 0.93);
    push_sheet(mesh, &rows(window, (0.0, 0.62), back, 0.02), SEAT);
    // The door: its panel, the frame of its window, and the handle inside.
    let first = mesh.positions.len();
    let inner = (from + edge, to - edge);
    let thick = Vec3::X * (-side * DOOR_THICK_M);
    push_plate(
        mesh,
        &rows(panel, DOOR_UP, inner, 0.024),
        thick,
        [color, SEAT],
    );
    let frame = |along: f32, up: f32| out(window(along, up), 0.024);
    let (low, high) = (0.02, 0.95);
    for (a, b) in [
        ((inner.0, low), (inner.0, high)),
        ((inner.0, high), (inner.1, high)),
        ((inner.1, high), (inner.1, low)),
    ] {
        push_line(mesh, 0.035, (frame(a.0, a.1), frame(b.0, b.1)), color);
    }
    marks.mark(part, first, mesh);
}

/// Adds what is seen where the lid of a trunk was, or the door at the back of a car without
/// one, and that lid or door.
fn push_trunk(
    mesh: &mut MeshData,
    body: CarKind,
    (size, floor): (Vec3, f32),
    color: [f32; 4],
    skin: OnSide<'_>,
    marks: &mut Marks,
) {
    let stations = body.along(Rounds::PLAIN.stretch);
    let inside = [shade(color, 0.6), DARK];
    if has_boot(body) {
        let (from, to) = (body.cabin().foot.1 + 0.015, 0.985);
        let middle = (from + to) * 0.5;
        let rows = |by: f32, up_m: f32| -> Vec<Vec<Vec3>> {
            let along = [from, middle, to].map(|at| middle + (at - middle) * by);
            let row = |at: &f32| {
                let (wide, high) = shares_at(&stations, *at);
                let half = size.x * 0.5 * wide * HOOD_WIDE * by;
                let (y, z) = (floor + size.y * high + up_m, (at - 0.5) * size.z);
                vec![Vec3::new(half, y, z), Vec3::new(-half, y, z)]
            };
            along.iter().map(row).collect()
        };
        push_sheet(mesh, &rows(1.0, HOOD_OVER_M), inside[0]);
        push_sheet(mesh, &rows(0.9, HOOD_OVER_M * 1.6), inside[1]);
        let first = mesh.positions.len();
        let down = Vec3::Y * -HOOD_THICK_M;
        let lid = rows(1.0, SHUT_OVER_M + HOOD_THICK_M);
        push_plate(mesh, &lid, down, [color, shade(color, 0.35)]);
        marks.mark(car_part::TRUNK, first, mesh);
        return;
    }
    // The flat end of the body, from side to side and from the sill up.
    let rows = |by: f32, out_m: f32| -> Vec<Vec<Vec3>> {
        let row = |up: f32| {
            let up = 0.62 + (up - 0.62) * by;
            let at = skin(1.0, up) + Vec3::Z * out_m;
            let at = Vec3::new(at.x * 0.93 * by, at.y, at.z);
            vec![mirrored(at, -1.0), at]
        };
        [0.38, 0.62, 0.86, 0.97].into_iter().map(row).collect()
    };
    // Proud of the lamps, which are on the sides of it.
    let proud = 0.03;
    push_sheet(mesh, &rows(1.0, proud), inside[0]);
    push_sheet(mesh, &rows(0.92, proud * 1.2), inside[1]);
    let first = mesh.positions.len();
    let thick = Vec3::Z * -HOOD_THICK_M;
    let door = rows(1.0, proud * 1.4 + HOOD_THICK_M);
    push_plate(mesh, &door, thick, [color, shade(color, 0.35)]);
    marks.mark(car_part::TRUNK, first, mesh);
}

/// How far over what is under it the lid of a hood or of a trunk that is loose lies, and how
/// thick a door is, in metres.
const SHUT_OVER_M: f32 = 0.03;
const DOOR_THICK_M: f32 = 0.05;
/// From where to where up the side of a car its doors go, as shares of the height there.
const DOOR_UP: (f32, f32) = (0.06, 0.88);
/// What is inside of a car: the dark, and its seats.
const INSIDE: [f32; 4] = [0.022, 0.022, 0.025, 1.0];
const SEAT: [f32; 4] = [0.11, 0.105, 0.1, 1.0];
/// A window at the back that goes with its door. It does not crack.
const BACK_GLASS: [f32; 4] = [0.06, 0.08, 0.1, 1.0];

/// The half width and the height of the top of a body, as shares, so far along it.
fn shares_at(stations: &[Station], share: f32) -> (f32, f32) {
    let mut found = stations.last().map_or((1.0, 0.6), |last| (last.1, last.2));
    for pair in stations.windows(2) {
        if let [a, b] = pair
            && (a.0..=b.0).contains(&share)
        {
            let part = (share - a.0) / (b.0 - a.0).max(1e-6);
            found = (a.1 + (b.1 - a.1) * part, a.2 + (b.2 - a.2) * part);
        }
    }
    found
}

/// Where a hood begins, how far before the foot of the windscreen it ends, both as shares
/// of the length of the car, and how wide it is, as a share of the body there.
const HOOD_FROM: f32 = 0.03;
const HOOD_BEFORE_SCREEN: f32 = 0.012;
const HOOD_WIDE: f32 = 0.84;
/// How far it is opened, in radians, how thick it and the rod under it are, and how far over
/// the shut one what is under it is drawn, in metres.
const HOOD_UP_RAD: f32 = 0.98;
const HOOD_THICK_M: f32 = 0.03;
const HOOD_ROD_M: f32 = 0.014;
const HOOD_OVER_M: f32 = 0.012;
/// What is under a hood: how far back and to the right it is, as shares of the room there,
/// its size in metres and its colour.
const ENGINE: [(f32, f32, [f32; 3], [f32; 4]); 5] = [
    (0.55, 0.05, [0.62, 0.09, 0.5], [0.16, 0.16, 0.17, 1.0]),
    (0.55, 0.05, [0.42, 0.13, 0.22], [0.3, 0.05, 0.04, 1.0]),
    (0.45, -0.72, [0.2, 0.12, 0.3], [0.05, 0.05, 0.06, 1.0]),
    (0.75, 0.72, [0.22, 0.1, 0.2], [0.55, 0.56, 0.52, 1.0]),
    (0.12, 0.0, [1.0, 0.07, 0.08], [0.09, 0.09, 0.1, 1.0]),
];

/// The glass, the posts and the roof over the body of a car. Gives the place on its right
/// side window so far along the car, as a share of its length, and so far up the window.
fn add_cabin(
    mesh: &mut MeshData,
    body: CarKind,
    size: Vec3,
    floor: f32,
    color: [f32; 4],
    (top_at, at_z): (&dyn Fn(f32) -> f32, &dyn Fn(f32) -> f32),
    marks: &mut Marks,
) -> impl Fn(f32, f32) -> Vec3 + use<> {
    let cabin = body.cabin();
    let half = size.x * 0.5;
    let roof_y = floor + size.y - ROOF_M;
    let (wide, narrow) = (half * 0.92, half * 0.74);
    let foot = |along: f32, side: f32| Vec3::new(side * wide, top_at(along) - 0.02, at_z(along));
    let roof = |along: f32, side: f32| Vec3::new(side * narrow, roof_y, at_z(along));
    let (a, b) = cabin.foot;
    let (c, d) = cabin.roof;
    let first = mesh.positions.len();
    // Windscreen and back window, which bulge a little, and the two sides.
    for (below, above, way) in [(a, c, -1.0), (b, d, 1.0)] {
        let row = |place: &dyn Fn(f32, f32) -> Vec3, along: f32, out_m: f32| -> Vec<Vec3> {
            (0..=SCREEN)
                .map(|step| {
                    let across = (step as f32 / SCREEN as f32 * 2.0 - 1.0) * way;
                    let bulge = way * out_m * (1.0 - across * across);
                    mirrored(place(along, 1.0), across) + Vec3::Z * bulge
                })
                .collect()
        };
        let rows = [row(&foot, below, BULGE_M), row(&roof, above, BULGE_M * 0.5)];
        // A door at the back takes its window along.
        let goes = way > 0.0
            && !has_boot(body)
            && body != CarKind::Pickup
            && marks.is_open(car_part::TRUNK);
        if goes {
            let inside = rows.clone().map(|row| {
                let deeper = |at: Vec3| at - Vec3::Z * BULGE_M * 0.6;
                row.into_iter().map(deeper).collect()
            });
            push_sheet(mesh, &inside, INSIDE);
            let from = mesh.positions.len();
            push_plate(mesh, &rows, Vec3::Z * -0.02, [BACK_GLASS, BACK_GLASS]);
            marks.mark(car_part::TRUNK, from, mesh);
        } else {
            push_sheet(mesh, &rows, GLASS);
        }
    }
    push_face(
        mesh,
        [foot(b, 1.0), foot(a, 1.0), roof(c, 1.0), roof(d, 1.0)],
        GLASS,
    );
    push_face(
        mesh,
        [foot(a, -1.0), foot(b, -1.0), roof(d, -1.0), roof(c, -1.0)],
        GLASS,
    );
    let middle_y = (roof_y + top_at((a + b) * 0.5)) * 0.5;
    let glass = mesh.positions.iter().zip(&mut mesh.colors).skip(first);
    for (_, color) in glass.filter(|(at, _)| at[1] > middle_y) {
        *color = GLASS_HIGH;
    }
    // The roof: a sheet that is highest in the middle and turned down at its edges.
    let (front, back) = (c - 0.012, d + 0.012);
    let rows: Vec<Vec<Vec3>> = [
        (front, 0.0, BULGE_M * 0.5),
        (c + 0.04, 0.75, BULGE_M * 0.3),
        ((c + d) * 0.5, 1.0, 0.0),
        (d - 0.04, 0.75, -BULGE_M * 0.3),
        (back, 0.0, -BULGE_M * 0.5),
    ]
    .iter()
    .map(|(along, high, out_m)| {
        ROOF.iter()
            .map(|(across, up)| {
                Vec3::new(
                    across * (narrow + 0.03),
                    roof_y + ROOF_M * high * up,
                    at_z(*along) - out_m * (1.0 - across * across),
                )
            })
            .collect()
    })
    .collect();
    push_sheet(mesh, &rows, color);
    for side in [-1.0, 1.0] {
        push_post(mesh, foot(a, side), roof(c, side), color);
        push_post(mesh, foot(b, side), roof(d, side), color);
        for post in cabin.posts {
            let along = c + (d - c) * post;
            let below = a + (b - a) * (0.18 + 0.64 * post);
            push_post(mesh, foot(below, side), roof(along, side), DARK);
        }
    }
    // Within the window: it leans in and back at the front as it goes up.
    let (low, high) = ([foot(a, 1.0), foot(b, 1.0)], [roof(c, 1.0), roof(d, 1.0)]);
    let long = size.z;
    move |along: f32, up: f32| {
        let ends = [0, 1].map(|end| low[end].lerp(high[end], up));
        let z = ((along - 0.5) * long).clamp(ends[0].z, ends[1].z);
        let share = (z - ends[0].z) / (ends[1].z - ends[0].z).max(1e-3);
        ends[0].lerp(ends[1], share)
    }
}

/// Whether the cabin of a kind of car can be looked into from close by.
pub(crate) fn has_cabin(body: CarKind) -> bool {
    matches!(
        body,
        CarKind::Saloon
            | CarKind::Hatchback
            | CarKind::Estate
            | CarKind::Pickup
            | CarKind::Electric
            | CarKind::Sports
    )
}

/// How thick the roof is in the middle, in metres.
const ROOF_M: f32 = 0.05;
/// The roof from right to left: how far out, as a share of its half width, and how high,
/// as a share of the height of its middle.
const ROOF: [(f32, f32); 5] = [
    (1.0, 0.0),
    (0.86, 0.7),
    (0.0, 1.0),
    (-0.86, 0.7),
    (-1.0, 0.0),
];
/// How many pieces wide a windscreen is, and how far its middle bulges, in metres.
const SCREEN: usize = 3;
const BULGE_M: f32 = 0.1;

#[cfg(test)]
mod tests {
    use super::*;
    use ow_vehicles::Parts;

    #[test]
    fn dirt_lies_low_on_a_car_and_not_on_its_windows() {
        let size = Vec3::new(1.8, 1.45, 4.4);
        let white = [0.8, 0.8, 0.8, ow_vehicles::paint_strength(1.0)];
        let (dirt, paint) = dirt_in(white);
        assert!((dirt - 1.0).abs() < 1e-5 && paint[3] == 1.0);
        let mut clean = MeshData::default();
        push_car(
            &mut clean,
            (size, -0.52, 0.52),
            paint,
            &mut Marks::new(Parts::WHOLE),
        );
        let mut dirty = clean.clone();
        soil(&mut dirty, (size, -0.52), paint, 0.0);
        assert_eq!(dirty.colors, clean.colors);
        soil(&mut dirty, (size, -0.52), paint, dirt);
        let (mut low, mut high) = (1.0_f32, 1.0_f32);
        for (at, (was, is)) in clean
            .positions
            .iter()
            .zip(clean.colors.iter().zip(&dirty.colors))
        {
            if is_glass(*was) {
                assert_eq!(was, is);
            } else if is_rubber(*was) {
                assert_eq!(is[3], 0.0, "no coat on tyres");
            } else if *was == paint {
                assert!(0.0 < is[3] && is[3] < 1.0, "the coat is dulled");
                let side = if at[1] < 0.0 { &mut low } else { &mut high };
                *side = side.min(is[0] / was[0]);
            }
        }
        assert!(low < high && high < 1.0, "{low} {high}");
    }

    #[test]
    fn a_car_stays_within_its_size_but_for_its_mirrors() {
        for kind in CarKind::ALL.iter().copied() {
            let size = kind.size_m(Vec3::new(1.8, 1.45, 4.4));
            let works = matches!(kind, CarKind::TowTruck | CarKind::CarCarrier);
            let reach = if kind.is_large() || works { 0.26 } else { 0.16 };
            let mut mesh = MeshData::default();
            let mut marks = Marks::new(Parts::WHOLE);
            push_car(
                &mut mesh,
                (size, -0.52, 0.52),
                [0.5, 0.1, 0.1, 1.0],
                &mut marks,
            );
            assert_eq!(mesh.validate(), Ok(()));
            let most = |axis: usize| {
                mesh.positions
                    .iter()
                    .map(|position| position[axis].abs())
                    .fold(0.0, f32::max)
            };
            assert!(most(0) < size.x * 0.5 + reach, "{}", most(0));
            // A drawbar and a fork reach out beyond that.
            let beyond = match kind {
                CarKind::Trailer => ow_vehicles::DRAWBAR_M,
                CarKind::TowTruck => ow_vehicles::FORK_M,
                _ => 0.0,
            };
            assert!(most(2) < size.z * 0.5 + 0.12 + beyond, "{}", most(2));
            // A tow truck carries a boom, a winch and a fork, a car carrier its bed, and there
            // are few of them.
            let allowed = if works { 1_100 } else { 900 };
            assert!(
                mesh.triangle_count() < allowed,
                "{kind:?} {}",
                mesh.triangle_count()
            );
        }
    }
}
