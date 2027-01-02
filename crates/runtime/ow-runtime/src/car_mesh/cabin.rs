//! What is behind the windows of a car that is looked at from close by: its seats, its
//! dashboard and its wheel, and where whoever drives it sits. From farther off its windows are
//! dark, and nothing of this is drawn.

use super::{
    Body, CarKind, ROOF_M, has_cabin, is_glass, push_box, push_face, push_line, shares_at,
};
use ow_math::{DVec3, Transform, Vec3};
use ow_port_render::MeshData;

/// What the seats and the lining of cars are covered with, as linear red, green and blue.
/// Nothing within has the coat of the paint outside, so none is opaque to it.
pub(super) const COVERS: [[f32; 4]; 4] = [
    [0.035, 0.035, 0.038, 0.0],
    [0.085, 0.08, 0.078, 0.0],
    [0.2, 0.15, 0.1, 0.0],
    [0.055, 0.05, 0.05, 0.0],
];
/// The deck under the windows and the dashboard, the lining of the roof, and the wheel.
const DECK: [f32; 4] = [0.016, 0.016, 0.018, 0.0];
pub(super) const DASHBOARD: [f32; 4] = [0.03, 0.03, 0.033, 0.0];
pub(super) const LINING: [f32; 4] = [0.28, 0.27, 0.25, 0.0];
const WHEEL: [f32; 4] = [0.018, 0.018, 0.02, 0.0];

/// How far behind the front of the roof the backs of the front seats are, and how far behind
/// those the back of the bench is, in metres.
const SEATS_BEHIND_M: f32 = 0.52;
const BENCH_BEHIND_M: f32 = 0.95;
/// How far from the middle the two front seats are, as a share of half the width.
const SEAT_OUT: f32 = 0.43;
/// How wide and thick the back of a seat is, and the rest for a head on it, in metres.
pub(super) const SEAT_M: (f32, f32) = (0.46, 0.13);
pub(super) const REST_M: Vec3 = Vec3::new(0.25, 0.16, 0.09);
/// The edge of something padded, seen from behind: how far right and up each corner is, as shares
/// of half its width and height; and how far its edges turn in, in metres.
const PADDED: [(f32, f32); 6] = [
    (-1.0, -1.0),
    (1.0, -1.0),
    (1.0, 0.45),
    (0.72, 1.0),
    (-0.72, 1.0),
    (-1.0, 0.45),
];
const PAD_TURNS_M: f32 = 0.035;
/// How high the back of a seat reaches, as a share of the way from the foot of the windows to
/// the roof.
const SEAT_UP: f32 = 0.5;
/// How wide the wheel is from its middle, how thick its rim is, and how far before the back of
/// the seat its middle is, in metres; how far it leans, in radians; and its sides.
const WHEEL_M: f32 = 0.18;
const RIM_M: f32 = 0.028;
const WHEEL_BEFORE_M: f32 = 0.62;
const WHEEL_LEANS_RAD: f32 = 0.45;
const WHEEL_SIDES: u32 = 9;
/// How far over the body the deck lies, in metres, and in how many pieces.
const DECK_OVER_M: f32 = 0.012;
const DECK_PIECES: usize = 6;
/// How far under the roof its lining is, in metres.
const LINING_UNDER_M: f32 = 0.012;
/// How tall somebody is who drives, how far the top of their head is under the roof, and how
/// far before the back of the seat their middle is, in metres.
pub(crate) const DRIVER_M: f32 = 1.7;
const DRIVER_UNDER_M: f32 = 0.07;
const DRIVER_BEFORE_M: f32 = 0.2;

/// Where things are in the cabin of a car.
struct Inside {
    body: CarKind,
    size: Vec3,
    floor: f32,
}

impl Inside {
    fn z(&self, along: f32) -> f32 {
        (along - 0.5) * self.size.z
    }

    /// The height of the body at a place along it, in metres.
    fn belt(&self, along: f32) -> f32 {
        self.floor + self.size.y * shares_at(self.body.stations(), along).1
    }

    fn roof_y(&self) -> f32 {
        self.floor + self.size.y - ROOF_M
    }

    /// How far along the car the backs of the front seats are, as a share of its length.
    fn seats(&self) -> f32 {
        self.body.cabin().roof.0 + SEATS_BEHIND_M / self.size.z
    }

    /// The side the driver sits on, in metres to the right.
    fn driver_x(&self) -> f32 {
        -self.size.x * 0.5 * SEAT_OUT
    }
}

/// Adds something padded about a middle, so wide, high and thick: narrower at its top, and with
/// its edges turned in all round.
pub(super) fn push_padded(mesh: &mut MeshData, middle: Vec3, size: Vec3, color: [f32; 4]) {
    let half = size * 0.5;
    // Round the edge from the lower right, and the same a little in, on the front and the back.
    let ring = |share: f32, z: f32| {
        PADDED.map(|(across, up)| {
            let (across, up) = (across * half.x, up * half.y);
            let turned = (half.x * (1.0 - share)).min(PAD_TURNS_M);
            let towards = |at: f32| at - at.signum() * turned.min(at.abs());
            let (x, y) = (towards(across), towards(up));
            middle + Vec3::new(x, y, z * half.z)
        })
    };
    let edge = ring(1.0, 0.0);
    for way in [-1.0_f32, 1.0] {
        let face = ring(0.0, way);
        for number in 0..PADDED.len() {
            let next = (number + 1) % PADDED.len();
            let corner = |of: &[Vec3], at: usize| of.get(at).copied().unwrap_or(middle);
            let mut rim = [
                corner(&edge, number),
                corner(&edge, next),
                corner(&face, next),
                corner(&face, number),
            ];
            if way < 0.0 {
                rim.reverse();
            }
            push_face(mesh, rim, color);
        }
        for [a, b, c, d] in [[0, 1, 2, 5], [5, 2, 3, 4]] {
            let mut flat = [a, b, c, d].map(|at| face.get(at).copied().unwrap_or(middle));
            if way < 0.0 {
                flat.reverse();
            }
            push_face(mesh, flat, color);
        }
    }
}

/// Adds what is within a car so many metres wide, high and long that stands on `floor`, painted
/// `color`, if its kind can be looked into.
pub(crate) fn push_inside(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    let body = CarKind::of_size(size);
    if !has_cabin(body) {
        return;
    }
    let inside = Inside { body, size, floor };
    let cabin = body.cabin();
    let (a, b) = cabin.foot;
    let half = size.x * 0.5;
    // Two cars of one paint are much alike; of two paints they are not.
    let of_paint = color.iter().take(3).map(|channel| channel * 97.0);
    let number = of_paint.sum::<f32>() as usize % COVERS.len();
    let cover = COVERS.get(number).copied().unwrap_or(DASHBOARD);

    // The body goes on under the windows, in its paint. What is seen there is dark.
    let wide = half * 0.9;
    let at = |step: usize| a + (b - a) * step as f32 / DECK_PIECES as f32;
    let deck = |along: f32, side: f32| {
        let up = inside.belt(along) + DECK_OVER_M;
        Vec3::new(side * wide, up, inside.z(along))
    };
    for step in 0..DECK_PIECES {
        let (from, to) = (at(step), at(step + 1));
        push_face(
            mesh,
            [
                deck(from, -1.0),
                deck(to, -1.0),
                deck(to, 1.0),
                deck(from, 1.0),
            ],
            DECK,
        );
    }
    // The roof is seen from above only, but for its lining.
    let (front, back) = cabin.roof;
    let narrow = half * 0.74;
    let under = inside.roof_y() - LINING_UNDER_M;
    let roof = |along: f32, side: f32| Vec3::new(side * narrow, under, inside.z(along));
    push_face(
        mesh,
        [
            roof(front, -1.0),
            roof(front, 1.0),
            roof(back, 1.0),
            roof(back, -1.0),
        ],
        LINING,
    );

    let mut row = |along: f32, seats: &[f32], wide: f32| {
        let (foot, z) = (inside.belt(along) - 0.05, inside.z(along));
        let top = foot + (inside.roof_y() - foot) * SEAT_UP;
        for x in seats {
            push_padded(
                mesh,
                Vec3::new(*x, (foot + top) * 0.5, z),
                Vec3::new(wide, top - foot, SEAT_M.1),
                cover,
            );
            // A bench has two rests.
            let rests: &[f32] = if wide > SEAT_M.0 {
                &[-1.0, 1.0]
            } else {
                &[0.0]
            };
            for rest in rests {
                let out = rest * half * SEAT_OUT;
                push_padded(
                    mesh,
                    Vec3::new(x + out, top + REST_M.y * 0.5 + 0.02, z + 0.02),
                    REST_M,
                    cover,
                );
            }
        }
    };
    let seats = inside.seats();
    let x = inside.driver_x();
    row(seats, &[x, -x], SEAT_M.0);
    if !matches!(body, CarKind::Pickup | CarKind::Sports) {
        let bench = (seats + BENCH_BEHIND_M / size.z).min(back + 0.02);
        row(bench, &[0.0], half * 1.45);
    }

    // The dashboard, which rises a little behind the windscreen, and the wheel over it.
    let along = a + (seats - a) * 0.42;
    let top = inside.belt(along);
    push_box(
        mesh,
        Vec3::new(0.0, top + 0.02, inside.z(along)),
        Vec3::new(half * 1.7, 0.1, 0.3),
        DASHBOARD,
    );
    let middle = Vec3::new(x, top + 0.07, inside.z(seats) - WHEEL_BEFORE_M);
    push_steering(mesh, middle, WHEEL_M);
    // The mirror on the windscreen.
    push_box(
        mesh,
        Vec3::new(0.0, under - 0.06, inside.z(front) - 0.06),
        Vec3::new(0.22, 0.06, 0.03),
        WHEEL,
    );
}

/// Adds a wheel to steer by about its middle, so many metres from there to its rim.
pub(super) fn push_steering(mesh: &mut MeshData, middle: Vec3, radius: f32) {
    let (lean_sin, lean_cos) = WHEEL_LEANS_RAD.sin_cos();
    let on_rim = |number: u32| {
        let turn = number as f32 / WHEEL_SIDES as f32 * std::f32::consts::TAU;
        let (across, up) = (turn.cos() * radius, turn.sin() * radius);
        middle + Vec3::new(across, up * lean_cos, -up * lean_sin)
    };
    for number in 0..WHEEL_SIDES {
        push_line(mesh, RIM_M, (on_rim(number), on_rim(number + 1)), WHEEL);
    }
}

/// Where somebody [`DRIVER_M`] tall who sits with their hands before them is in a car so many
/// metres wide, high and long that stands on `floor`, when the top of their head is `top_m`
/// over their origin. `None` if nobody is seen to drive a car of its kind.
pub(crate) fn driver_in(size: Vec3, floor: f32, top_m: f32) -> Option<Transform> {
    let body = CarKind::of_size(size);
    has_cabin(body).then(|| {
        let inside = Inside { body, size, floor };
        let z = inside.z(inside.seats()) - DRIVER_BEFORE_M;
        Transform::from_translation(DVec3::new(
            inside.driver_x().into(),
            (inside.roof_y() - DRIVER_UNDER_M - top_m).into(),
            z.into(),
        ))
    })
}

/// Takes the windows out of a car and gives them back as a mesh of their own, for what is
/// seen through has to be drawn after what is behind it.
pub(crate) fn take_panes(mesh: &mut MeshData) -> MeshData {
    let mut panes = MeshData::default();
    let whole = std::mem::take(&mut mesh.indices);
    let mut now: Vec<Option<u32>> = vec![None; mesh.positions.len()];
    for triangle in whole.as_chunks::<3>().0 {
        let of_glass = triangle.iter().all(|index| {
            let color = mesh.colors.get(*index as usize);
            color.copied().is_some_and(is_glass)
        });
        if !of_glass {
            mesh.indices.extend(triangle);
            continue;
        }
        for index in triangle {
            let index = *index as usize;
            let (Some(number), Some(position), Some(normal), Some(color)) = (
                now.get_mut(index),
                mesh.positions.get(index),
                mesh.normals.get(index),
                mesh.colors.get(index),
            ) else {
                continue;
            };
            let number = *number.get_or_insert_with(|| {
                panes.positions.push(*position);
                panes.normals.push(*normal);
                panes.colors.push(*color);
                panes.positions.len() as u32 - 1
            });
            panes.indices.push(number);
        }
    }
    panes
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apart::Marks;
    use crate::car_mesh::{Rounds, push_car, push_car_of};
    use ow_vehicles::Parts;

    const FLOOR: f32 = -0.52;

    fn car(kind: CarKind) -> (MeshData, Vec3, usize) {
        let size = kind.size_m(Vec3::new(1.8, 1.45, 4.4));
        let color = [0.5, 0.1, 0.1, 1.0];
        let mut mesh = MeshData::default();
        let mut marks = Marks::new(Parts::WHOLE);
        push_car(&mut mesh, (size, FLOOR, 0.52), color, &mut marks);
        let outside = mesh.positions.len();
        push_inside(&mut mesh, size, FLOOR, color);
        (mesh, size, outside)
    }

    /// The most triangles that looking into a car may add to it: a street holds dozens of them.
    const ADDED_AT_MOST: usize = 1600;

    #[test]
    fn a_car_to_look_into_costs_only_so_much_more() {
        for kind in CarKind::ALL.iter().copied().filter(|kind| has_cabin(*kind)) {
            let size = kind.size_m(Vec3::new(1.8, 1.45, 4.4));
            let triangles = |rounds: Rounds| {
                let mut mesh = MeshData::default();
                let mut marks = Marks::new(Parts::WHOLE);
                let color = [0.5, 0.1, 0.1, 1.0];
                push_car_of(&mut mesh, (size, FLOOR, 0.52), color, &mut marks, rounds);
                if rounds.has_spokes {
                    push_inside(&mut mesh, size, FLOOR, color);
                }
                mesh.indices.len() / 3
            };
            let added = triangles(Rounds::FINE) - triangles(Rounds::PLAIN);
            assert!(added < ADDED_AT_MOST, "{kind:?}: {added}");
        }
    }

    #[test]
    fn what_is_in_a_car_stays_in_it() {
        for kind in CarKind::ALL.iter().copied().filter(|kind| has_cabin(*kind)) {
            let (mesh, size, outside) = car(kind);
            assert_eq!(mesh.validate(), Ok(()));
            let cabin = kind.cabin();
            assert!(mesh.positions.len() > outside);
            for [x, y, z] in mesh.positions.iter().skip(outside) {
                assert!(x.abs() < size.x * 0.47, "{kind:?}: {x}");
                assert!(*y < FLOOR + size.y - ROOF_M, "{kind:?}: {y}");
                let along = z / size.z + 0.5;
                // Behind the windscreen and before the back window, at its height.
                let inside = Inside {
                    body: kind,
                    size,
                    floor: FLOOR,
                };
                let up = ((y - inside.belt(along)) / (inside.roof_y() - inside.belt(along)))
                    .clamp(0.0, 1.0);
                let front = cabin.foot.0 + (cabin.roof.0 - cabin.foot.0) * up;
                let back = cabin.foot.1 + (cabin.roof.1 - cabin.foot.1) * up;
                assert!(
                    along > front - 0.02 && along < back + 0.02,
                    "{kind:?}: {along} at {up}, from {front} to {back}"
                );
            }
        }
    }

    #[test]
    fn the_windows_of_a_car_come_out_whole_and_the_rest_stays() {
        for kind in CarKind::ALL.iter().copied() {
            let (mut mesh, ..) = car(kind);
            let all = mesh.indices.len();
            let panes = take_panes(&mut mesh);
            assert_eq!(mesh.validate(), Ok(()));
            assert_eq!(panes.indices.len() + mesh.indices.len(), all);
            assert!(panes.colors.iter().all(|color| is_glass(*color)));
            if has_cabin(kind) {
                // Two sides, and a front and a back of three pieces each.
                assert_eq!(panes.indices.len() / 3, 16, "{kind:?}");
            }
        }
    }

    #[test]
    fn whoever_drives_has_room_over_their_head() {
        let size = Vec3::new(1.8, 1.45, 4.4);
        let seat = driver_in(size, FLOOR, 1.3).map(|seat| seat.translation);
        let top = seat.map(|at| at.y + 1.3);
        assert!(top.is_some_and(|top| top < f64::from(FLOOR + size.y - ROOF_M)));
        assert!(seat.is_some_and(|at| at.x < 0.0), "on the left");
        let van = CarKind::Van.size_m(size);
        assert_eq!(driver_in(van, FLOOR, 1.3), None);
    }
}
