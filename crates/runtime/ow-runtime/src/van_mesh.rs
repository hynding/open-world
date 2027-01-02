//! The look of what carries goods and is driven like a car: a delivery van, and a truck
//! with a box behind its cab.

use crate::apart::Marks;
use crate::car_mesh::{GLASS, LAMP, TAIL, push_face, push_line};
use crate::primitives::{push_box, push_wheel, shade};
use ow_math::Vec3;
use ow_port_render::MeshData;
use ow_vehicles::{CarKind, car_part};

pub(crate) const DARK: [f32; 4] = [0.035, 0.035, 0.04, 1.0];
const RIM: [f32; 4] = [0.42, 0.43, 0.45, 1.0];
pub(crate) const STEEL: [f32; 4] = [0.3, 0.31, 0.32, 1.0];
pub(crate) const PLATE: [f32; 4] = [0.85, 0.85, 0.82, 1.0];
const BLINKER: [f32; 4] = [0.8, 0.32, 0.03, 1.0];
/// The box of a truck, and what is in it when its door is gone.
const BOX: [f32; 4] = [0.74, 0.75, 0.76, 1.0];
const INSIDE: [f32; 4] = [0.022, 0.022, 0.025, 1.0];

/// How far the corners of a body are cut off, in metres.
const CORNER_M: f32 = 0.09;
/// How far what is seen where a part has gone is proud of the body, and how far a loose
/// part is, in metres.
const OPEN_M: f32 = 0.012;
const LOOSE_M: f32 = 0.03;
/// How far a wheel goes into its arch, and how wide it is, in metres.
const WHEEL_IN_M: f32 = 0.1;
const WHEEL_WIDE_M: f32 = 0.24;
/// How many flat pieces the edge of a wheel arch has.
const ARCH_SIDES: u32 = 12;

/// The body of a van or the cab of a truck, by how high up it is: each place says how high,
/// as a share of the height, how far back its front is there, as a share of the length, and
/// how far out its sides are, as a share of the half width.
pub(crate) type Level = (f32, f32, f32);

/// Where the parts of one are.
pub(crate) struct Plan {
    pub(crate) levels: &'static [Level],
    /// Where the body ends, as a share of the length.
    pub(crate) back: f32,
    /// The levels the hood and the windscreen reach between.
    pub(crate) hood: (usize, usize),
    pub(crate) screen: (usize, usize),
    /// Where the side windows and the doors begin and end along the length, and how high the
    /// foot and the top of the windows are.
    pub(crate) door: (f32, f32),
    pub(crate) window: (f32, f32),
    /// Where the axles are along the length.
    pub(crate) axles: (f32, f32),
    /// The radius of the wheels, as a share of the height.
    pub(crate) wheel: f32,
}

const VAN: Plan = Plan {
    levels: &[
        (0.13, 0.03, 0.93),
        (0.18, 0.004, 0.98),
        (0.36, 0.0, 1.0),
        (0.43, 0.025, 1.0),
        (0.52, 0.15, 0.995),
        (0.92, 0.285, 0.9),
        (0.975, 0.33, 0.86),
        (1.0, 0.4, 0.74),
    ],
    back: 1.0,
    hood: (3, 4),
    screen: (4, 5),
    door: (0.2, 0.385),
    window: (0.545, 0.84),
    axles: (0.19, 0.835),
    wheel: 0.137,
};
const TRUCK: Plan = Plan {
    levels: &[
        (0.15, 0.012, 0.86),
        (0.19, 0.0, 0.9),
        (0.36, 0.0, 0.92),
        (0.395, 0.018, 0.92),
        (0.43, 0.075, 0.915),
        (0.665, 0.125, 0.84),
        (0.7, 0.155, 0.76),
    ],
    back: 0.27,
    hood: (3, 4),
    screen: (4, 5),
    door: (0.115, 0.25),
    window: (0.455, 0.63),
    axles: (0.15, 0.753),
    wheel: 0.128,
};
/// Where the box of a truck begins, as a share of its length, and how high its floor is.
const BOX_FROM: f32 = 0.285;
const BOX_FLOOR: f32 = 0.31;

/// How the cab of a kind of car is laid out, if it has one built as a van's is.
pub(crate) fn plan_of(kind: CarKind) -> Option<&'static Plan> {
    match kind {
        CarKind::Van => Some(&VAN),
        CarKind::BoxTruck => Some(&TRUCK),
        CarKind::TowTruck => Some(&crate::tow_truck_mesh::TOW_TRUCK),
        CarKind::CarCarrier => Some(&crate::car_carrier_mesh::CAR_CARRIER),
        _ => None,
    }
}

/// Places on a body of a size that stands on `floor`.
pub(crate) struct Body {
    pub(crate) plan: &'static Plan,
    pub(crate) size: Vec3,
    pub(crate) floor: f32,
}

impl Body {
    pub(crate) fn z(&self, along: f32) -> f32 {
        (along - 0.5) * self.size.z
    }

    pub(crate) fn y(&self, up: f32) -> f32 {
        self.floor + self.size.y * up
    }

    /// How far back the front is and how far out the sides are so high up, in metres.
    pub(crate) fn at(&self, up: f32) -> (f32, f32) {
        let levels = self.plan.levels;
        let mut found = levels.last().copied().unwrap_or((1.0, 0.0, 1.0));
        if let Some(first) = levels.first().filter(|first| up <= first.0) {
            found = *first;
        }
        for pair in levels.windows(2) {
            if let [a, b] = pair
                && (a.0..=b.0).contains(&up)
            {
                let share = (up - a.0) / (b.0 - a.0).max(1e-6);
                found = (up, a.1 + (b.1 - a.1) * share, a.2 + (b.2 - a.2) * share);
            }
        }
        (self.z(found.1), self.size.x * 0.5 * found.2)
    }

    /// A place on the right side, so far along and so high up, `out_m` metres proud of it.
    fn side(&self, side: f32, along: f32, up: f32, out_m: f32) -> Vec3 {
        let (front, half) = self.at(up);
        Vec3::new(
            side * (half + out_m),
            self.y(up),
            self.z(along).max(front + CORNER_M),
        )
    }

    /// A place on the front, so far to the right as a share of the half width there.
    fn front(&self, across: f32, up: f32, out_m: f32) -> Vec3 {
        let (front, half) = self.at(up);
        Vec3::new(
            across * (half - CORNER_M),
            self.y(up) + out_m * 0.7,
            front - out_m,
        )
    }

    /// The same on the back.
    fn rear(&self, across: f32, up: f32, out_m: f32) -> Vec3 {
        let (_, half) = self.at(up);
        Vec3::new(
            across * (half - CORNER_M),
            self.y(up),
            self.z(self.plan.back) + out_m,
        )
    }
}

/// Adds a flat panel of four corners that is seen from `from_side`, whichever way round the
/// corners go.
fn push_seen(mesh: &mut MeshData, corners: [Vec3; 4], toward: Vec3, color: [f32; 4]) {
    let [a, b, c, d] = corners;
    if (c - a).cross(d - b).dot(toward) >= 0.0 {
        push_face(mesh, corners, color);
    } else {
        push_face(mesh, [d, c, b, a], color);
    }
}

/// Adds a part that lies on the body when it hangs loose or is gone: the dark behind it, and
/// itself. `place` gives its four corners so many metres proud of the body.
fn push_part(
    mesh: &mut MeshData,
    part: usize,
    place: &dyn Fn(f32) -> [Vec3; 4],
    toward: Vec3,
    color: [f32; 4],
    marks: &mut Marks,
) {
    if !marks.is_open(part) {
        return;
    }
    push_seen(mesh, place(OPEN_M), toward, INSIDE);
    let from = mesh.positions.len();
    push_seen(mesh, place(LOOSE_M + OPEN_M), toward, color);
    push_seen(mesh, place(LOOSE_M), toward * -1.0, shade(color, 0.35));
    marks.mark(part, from, mesh);
}

/// Adds the body itself: a ring of eight corners at each level, joined to the next.
pub(crate) fn push_shell(mesh: &mut MeshData, body: &Body, color: [f32; 4]) {
    let back = body.z(body.plan.back);
    let ring = |level: &Level| {
        let (front, half) = (body.z(level.1), body.size.x * 0.5 * level.2);
        let (y, cut) = (body.y(level.0), CORNER_M);
        [
            Vec3::new(half, y, front + cut),
            Vec3::new(half, y, back - cut * 0.4),
            Vec3::new(half - cut * 0.4, y, back),
            Vec3::new(cut * 0.4 - half, y, back),
            Vec3::new(-half, y, back - cut * 0.4),
            Vec3::new(-half, y, front + cut),
            Vec3::new(cut - half, y, front),
            Vec3::new(half - cut, y, front),
        ]
    };
    let rings: Vec<[Vec3; 8]> = body.plan.levels.iter().map(ring).collect();
    for pair in rings.windows(2) {
        let [low, high] = pair else { continue };
        for corner in 0..8 {
            let next = (corner + 1) % 8;
            push_face(
                mesh,
                [low[corner], high[corner], high[next], low[next]],
                color,
            );
        }
    }
    for (ring, toward) in [(rings.first(), Vec3::Y * -1.0), (rings.last(), Vec3::Y)] {
        let Some(at) = ring else { continue };
        let color = if toward.y > 0.0 { color } else { DARK };
        for [a, b, c, d] in [[0, 1, 4, 5], [1, 2, 3, 4], [0, 5, 6, 7]] {
            push_seen(mesh, [at[a], at[b], at[c], at[d]], toward, color);
        }
    }
}

/// Adds the dark of a wheel arch on a side at `middle`, no lower than `lowest`.
fn push_arch(mesh: &mut MeshData, middle: Vec3, radius: f32, lowest: f32, side: f32) {
    let rim = |step: u32| {
        let angle = step as f32 / ARCH_SIDES as f32 * std::f32::consts::TAU;
        Vec3::new(
            middle.x,
            (middle.y + angle.cos() * radius).max(lowest),
            middle.z + angle.sin() * radius,
        )
    };
    for step in 0..ARCH_SIDES / 2 {
        // Two pieces at a time, as a face of four corners.
        let of = [rim(step * 2), rim(step * 2 + 1), rim(step * 2 + 2), middle];
        push_seen(mesh, of, Vec3::X * side, DARK);
    }
}

pub(crate) fn push_wheels(mesh: &mut MeshData, body: &Body, half: f32, marks: &mut Marks) {
    let radius = body.size.y * body.plan.wheel;
    for side in [-1.0_f32, 1.0] {
        for (number, axle) in [body.plan.axles.0, body.plan.axles.1]
            .into_iter()
            .enumerate()
        {
            let hub = Vec3::new(
                side * (half - WHEEL_IN_M),
                body.floor + radius,
                body.z(axle),
            );
            let out = |by: f32| Vec3::new(side * (half + by), hub.y, hub.z);
            let part = car_part::WHEELS + number * 2 + usize::from(side > 0.0);
            let low = body.y(0.13).min(hub.y);
            push_arch(mesh, out(0.006), radius * 1.18, low, side);
            let from = mesh.positions.len();
            push_wheel(mesh, hub, radius, WHEEL_WIDE_M, DARK);
            push_wheel(mesh, out(0.0), radius * 0.6, 0.05, RIM);
            let nave = radius * 0.32;
            push_box(mesh, out(0.01), Vec3::new(0.06, nave, nave), DARK);
            marks.mark(part, from, mesh);
        }
    }
}

/// Adds the windows, the doors, the lamps and what else is on a van or on the cab of a truck.
pub(crate) fn push_fittings(mesh: &mut MeshData, body: &Body, color: [f32; 4], marks: &mut Marks) {
    let plan = body.plan;
    let up = |index: usize| plan.levels.get(index).map_or(0.5, |level| level.0);
    let (w, h) = (body.size.x, body.size.y);
    let ahead = Vec3::new(0.0, 0.4, -1.0);
    // The windscreen, within its posts, and the hood under it.
    let (foot, top) = (up(plan.screen.0) + 0.012, up(plan.screen.1) - 0.012);
    let screen = |out_m: f32| {
        [
            body.front(0.97, foot, out_m),
            body.front(0.94, top, out_m),
            body.front(-0.94, top, out_m),
            body.front(-0.97, foot, out_m),
        ]
    };
    push_seen(mesh, screen(0.008), ahead, GLASS);
    let (low, high) = (up(plan.hood.0), up(plan.hood.1) - 0.008);
    let hood = |out_m: f32| {
        [
            body.front(0.92, low, out_m),
            body.front(0.92, high, out_m),
            body.front(-0.92, high, out_m),
            body.front(-0.92, low, out_m),
        ]
    };
    push_part(mesh, car_part::HOOD, &hood, ahead, color, marks);
    for start in [-0.85_f32, 0.05] {
        let from = body.front(start, foot + 0.004, 0.02);
        let to = body.front(start + 0.75, foot + 0.02, 0.02);
        push_line(mesh, 0.018, (from, to), DARK);
    }
    // The grille, the lamps, the bumper and the plate.
    let grille = [
        body.front(0.55, 0.245, 0.008),
        body.front(0.55, 0.335, 0.008),
        body.front(-0.55, 0.335, 0.008),
        body.front(-0.55, 0.245, 0.008),
    ];
    push_seen(mesh, grille, Vec3::Z * -1.0, DARK);
    for side in [-1.0_f32, 1.0] {
        let lamp = body.front(side * 0.82, 0.3, 0.0);
        push_box(mesh, lamp, Vec3::new(w * 0.13, h * 0.06, 0.07), LAMP);
        let blinker = body.front(side * 0.82, 0.257, 0.0);
        push_box(mesh, blinker, Vec3::new(w * 0.13, h * 0.015, 0.06), BLINKER);
    }
    if marks.is_open(car_part::FRONT_BUMPER) {
        let beam = body.front(0.0, 0.19, 0.0);
        push_box(mesh, beam, Vec3::new(w * 0.6, h * 0.02, 0.03), STEEL);
    }
    let from = mesh.positions.len();
    let bumper = body.front(0.0, 0.17, 0.03);
    push_box(mesh, bumper, Vec3::new(w * 0.94, h * 0.07, 0.14), DARK);
    push_box(
        mesh,
        bumper - Vec3::Z * 0.075,
        Vec3::new(0.3, 0.13, 0.01),
        PLATE,
    );
    marks.mark(car_part::FRONT_BUMPER, from, mesh);
    for side in [-1.0_f32, 1.0] {
        let out = Vec3::X * side;
        let panel = |(a, b): (f32, f32), (low, high): (f32, f32), out_m: f32| {
            [
                body.side(side, a, low, out_m),
                body.side(side, a, high, out_m),
                body.side(side, b, high, out_m),
                body.side(side, b, low, out_m),
            ]
        };
        // The window leans back with the windscreen, which `side` sees to.
        push_seen(mesh, panel(plan.door, plan.window, 0.006), out, GLASS);
        let (part, mirror) = if side < 0.0 {
            (car_part::LEFT_DOOR, car_part::LEFT_MIRROR)
        } else {
            (car_part::RIGHT_DOOR, car_part::RIGHT_MIRROR)
        };
        let door = |out_m: f32| panel(plan.door, (0.2, plan.window.0 - 0.01), out_m);
        push_part(mesh, part, &door, out, color, marks);
        for along in [plan.door.0 + 0.005, plan.door.1 + 0.008] {
            let gap = (along, along + 0.003);
            push_seen(mesh, panel(gap, (0.2, plan.window.0), 0.004), out, DARK);
        }
        let handle = body.side(side, plan.door.1 - 0.02, plan.window.0 - 0.05, 0.015);
        push_box(mesh, handle, Vec3::new(0.03, 0.03, 0.16), DARK);
        let from = mesh.positions.len();
        let arm = body.side(side, plan.door.0, plan.window.0 + 0.06, 0.14);
        push_box(mesh, arm, Vec3::new(0.18, 0.28, 0.07), DARK);
        marks.mark(mirror, from, mesh);
    }
}

/// Adds the back of a van.
fn push_van_back(mesh: &mut MeshData, body: &Body, color: [f32; 4], marks: &mut Marks) {
    let (w, h) = (body.size.x, body.size.y);
    let of = |(a, b): (f32, f32), (low, high): (f32, f32), out_m: f32| {
        [
            body.rear(a, low, out_m),
            body.rear(a, high, out_m),
            body.rear(b, high, out_m),
            body.rear(b, low, out_m),
        ]
    };
    let doors = |out_m: f32| of((-0.95, 0.95), (0.2, 0.93), out_m);
    push_part(mesh, car_part::TRUNK, &doors, Vec3::Z, color, marks);
    if !marks.is_open(car_part::TRUNK) {
        push_seen(mesh, of((-0.01, 0.01), (0.2, 0.93), 0.005), Vec3::Z, DARK);
        for side in [-1.0, 1.0] {
            let window = of((side * 0.15, side * 0.8), (0.58, 0.82), 0.006);
            push_seen(mesh, window, Vec3::Z, GLASS);
        }
        let plate = body.rear(0.45, 0.42, 0.01);
        push_box(mesh, plate, Vec3::new(0.3, 0.13, 0.012), PLATE);
    }
    for side in [-1.0, 1.0] {
        let lamp = body.rear(side * 1.02, 0.4, 0.0);
        push_box(mesh, lamp, Vec3::new(w * 0.06, h * 0.16, 0.05), TAIL);
    }
    push_rear_bumper(
        mesh,
        body.rear(0.0, 0.17, 0.04),
        (w * 0.94, h * 0.06),
        marks,
    );
    // A rail along either side, where a car would have its trim.
    for side in [-1.0_f32, 1.0] {
        let rail = [
            body.side(side, 0.4, 0.27, 0.006),
            body.side(side, 0.4, 0.3, 0.006),
            body.side(side, 0.76, 0.3, 0.006),
            body.side(side, 0.76, 0.27, 0.006),
        ];
        push_seen(mesh, rail, Vec3::X * side, DARK);
    }
}

pub(crate) fn push_rear_bumper(
    mesh: &mut MeshData,
    at: Vec3,
    (wide, high): (f32, f32),
    marks: &mut Marks,
) {
    if marks.is_open(car_part::REAR_BUMPER) {
        let beam = at - Vec3::Z * 0.05;
        push_box(mesh, beam, Vec3::new(wide * 0.6, high * 0.4, 0.05), STEEL);
    }
    let from = mesh.positions.len();
    push_box(mesh, at, Vec3::new(wide, high, 0.12), DARK);
    marks.mark(car_part::REAR_BUMPER, from, mesh);
}

/// Adds the frame of a truck and the box on it.
fn push_box_body(mesh: &mut MeshData, body: &Body, marks: &mut Marks) {
    let (w, h) = (body.size.x, body.size.y);
    let (from, to) = (body.z(BOX_FROM), body.z(1.0));
    let (low, high) = (body.y(BOX_FLOOR), body.y(1.0));
    let middle = Vec3::new(0.0, (low + high) * 0.5, (from + to) * 0.5);
    push_box(mesh, middle, Vec3::new(w, high - low, to - from), BOX);
    for side in [-1.0_f32, 1.0] {
        let rail = Vec3::new(side * w * 0.2, low - h * 0.035, body.z(0.6));
        push_box(
            mesh,
            rail,
            Vec3::new(0.12, h * 0.07, body.size.z * 0.78),
            STEEL,
        );
        // The edges of the box, and the guard under its side.
        for y in [low + 0.04, high - 0.04] {
            let edge = Vec3::new(side * (w * 0.5 + 0.004), y, middle.z);
            push_box(mesh, edge, Vec3::new(0.012, 0.08, to - from), STEEL);
        }
        let guard = Vec3::new(side * w * 0.46, body.y(0.21), body.z(0.51));
        push_box(
            mesh,
            guard,
            Vec3::new(0.04, h * 0.05, body.size.z * 0.27),
            STEEL,
        );
        let lamp = Vec3::new(side * w * 0.42, body.y(0.27), to - 0.03);
        push_box(mesh, lamp, Vec3::new(w * 0.1, h * 0.035, 0.05), TAIL);
    }
    // The door at the back, in slats that roll up.
    let corner = |across: f32, up: f32, out_m: f32| {
        Vec3::new(across * w * 0.45, low + (high - low) * up, to + out_m)
    };
    let door = |out_m: f32| {
        [
            corner(-1.0, 0.03, out_m),
            corner(-1.0, 0.95, out_m),
            corner(1.0, 0.95, out_m),
            corner(1.0, 0.03, out_m),
        ]
    };
    let paint = shade(BOX, 0.9);
    if marks.is_open(car_part::TRUNK) {
        push_part(mesh, car_part::TRUNK, &door, Vec3::Z, paint, marks);
    } else {
        push_seen(mesh, door(0.005), Vec3::Z, paint);
        for slat in 1..8_u8 {
            let up = 0.03 + 0.92 * f32::from(slat) / 8.0;
            let line = [
                corner(-1.0, up, 0.008),
                corner(-1.0, up + 0.008, 0.008),
                corner(1.0, up + 0.008, 0.008),
                corner(1.0, up, 0.008),
            ];
            push_seen(mesh, line, Vec3::Z, STEEL);
        }
    }
    let bumper = Vec3::new(0.0, body.y(0.2), to - 0.04);
    push_rear_bumper(mesh, bumper, (w * 0.9, h * 0.04), marks);
    let plate = Vec3::new(w * 0.2, body.y(0.265), to - 0.02);
    push_box(mesh, plate, Vec3::new(0.3, 0.13, 0.012), PLATE);
}

/// Adds a delivery van so many metres wide, high and long that stands on `floor`, facing -Z.
pub(crate) fn push_van(
    mesh: &mut MeshData,
    (size, floor): (Vec3, f32),
    color: [f32; 4],
    marks: &mut Marks,
) {
    let body = Body {
        plan: &VAN,
        size,
        floor,
    };
    push_shell(mesh, &body, color);
    push_fittings(mesh, &body, color, marks);
    push_van_back(mesh, &body, color, marks);
    push_wheels(mesh, &body, size.x * 0.5, marks);
}

/// Adds a truck with a box behind its cab, given as a van is. The paint is that of the cab.
pub(crate) fn push_box_truck(
    mesh: &mut MeshData,
    (size, floor): (Vec3, f32),
    color: [f32; 4],
    marks: &mut Marks,
) {
    let body = Body {
        plan: &TRUCK,
        size,
        floor,
    };
    push_shell(mesh, &body, color);
    push_fittings(mesh, &body, color, marks);
    push_box_body(mesh, &body, marks);
    push_wheels(mesh, &body, size.x * 0.46, marks);
}
