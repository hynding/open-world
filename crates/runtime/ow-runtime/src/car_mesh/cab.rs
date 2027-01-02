//! What is behind the windows of vans, trucks and what else has a cab, looked at from close by:
//! its walls within, its seats, its dashboard and its wheel, and where whoever drives it sits.

use super::cabin::{COVERS, DASHBOARD, LINING, REST_M, SEAT_M, push_padded, push_steering};
use super::windows::hollow_out;
use super::{CarKind, push_box, push_face};
use crate::garbage_truck_mesh::GARBAGE_TRUCK_M;
use crate::ice_cream_truck_mesh::ICE_CREAM_TRUCK_M;
use crate::mail_truck_mesh::MAIL_TRUCK_M;
use crate::sweeper_mesh::SWEEPER_M;
use crate::truck_mesh::TRUCK_M;
use ow_math::{DVec3, Transform, Vec3};
use ow_port_render::MeshData;
use ow_session::StandIn;

/// The lining under the windows, the floor, and the wall behind the seats.
const LOW: [f32; 4] = [0.06, 0.06, 0.065, 0.0];
const FLOOR: [f32; 4] = [0.025, 0.025, 0.028, 0.0];
const WALL: [f32; 4] = [0.17, 0.17, 0.17, 0.0];
/// The walls of a room behind the cab, and what is carried in it.
const ROOM: [f32; 4] = [0.42, 0.43, 0.43, 0.0];
const PARCEL: [f32; 4] = [0.36, 0.23, 0.12, 0.0];
const SHEET: [f32; 4] = [0.75, 0.76, 0.76, 0.0];
/// How far within the walls their lining is, in metres.
const WITHIN_M: f32 = 0.05;
/// How high over the floor the cushion of a seat is, how thick and deep it is, and how high
/// its back reaches over it, in metres.
const CUSHION_UP_M: f32 = 0.42;
const CUSHION_M: (f32, f32) = (0.12, 0.46);
const BACK_M: f32 = 0.6;
/// How far before the middle of the seat, and how high over the floor, the wheel is, and how
/// wide it is from its middle, in metres.
const WHEEL_BEFORE_M: f32 = 0.42;
const WHEEL_UP_M: f32 = 0.84;
const WHEEL_M: f32 = 0.21;
/// How high over their feet the top of the head of whoever drives is, in metres, and how far
/// up the window it is, as a share of its height.
const SITS_M: f32 = 1.36;
const HEAD_UP: f32 = 0.78;
/// How far behind the foot of the windscreen the middle of the seats is, in metres.
const SEAT_BEHIND_M: f32 = 0.88;

/// Where a cab is, in metres from the origin of its vehicle.
struct Cab {
    /// Half its width, and its front, at the foot of its windows and at their top.
    half: (f32, f32),
    front: (f32, f32),
    /// The foot and the top of its windows, and its roof.
    window: (f32, f32),
    roof: f32,
    back: f32,
    /// How far out the seats are, and where whoever drives sits.
    seats: f32,
    driver: f32,
    /// Whether it is solid, and needs walls within.
    is_closed: bool,
    /// What is behind it, if that has windows of its own.
    behind: Option<Behind>,
}

/// A room behind a cab, from its floor to its roof and from front to back, and half its width.
struct Behind {
    up: (f32, f32),
    along: (f32, f32),
    half: f32,
    is_ward: bool,
}

impl Cab {
    fn floor(&self) -> f32 {
        let (low, high) = self.window;
        low + (high - low) * HEAD_UP - SITS_M
    }

    fn seat_z(&self) -> f32 {
        (self.front.0 + SEAT_BEHIND_M).min(self.back - 0.34)
    }
}

/// The cab of a vehicle of a kind and a size that stands on `floor`, if it can be looked into
/// and is not a car or a bus.
fn cab_of(kind: StandIn, size: Vec3, floor: f32) -> Option<Cab> {
    let (w, h, l) = (size.x, size.y, size.z);
    let nose = -l * 0.5;
    let up = |share: f32| floor + h * share;
    let along = |share: f32| nose + l * share;
    // Of what is built at a size of its own, in metres from its front.
    let built = |own: Vec3, (out, window, front, back): (f32, (f32, f32), f32, f32)| Cab {
        half: (out * w / own.x, out * w / own.x),
        front: (nose + front * l / own.z, nose + front * l / own.z),
        window: (up(window.0 / own.y), up(window.1 / own.y)),
        roof: up((window.1 + 0.1) / own.y),
        back: nose + back * l / own.z,
        seats: 0.24 * w,
        driver: -1.0,
        is_closed: true,
        behind: None,
    };
    Some(match kind {
        StandIn::Car => {
            let plan = crate::van_mesh::plan_of(CarKind::of_size(size))?;
            let body = crate::van_mesh::Body { plan, size, floor };
            let (low, high) = plan.window;
            let (foot, top) = (body.at(low), body.at(high));
            let is_van = plan.back > 0.9;
            let parting = along(plan.door.1) + 0.12;
            Cab {
                half: (foot.1, top.1),
                front: (foot.0, top.0),
                window: (up(low), up(high)),
                roof: up(high) + 0.05,
                back: if is_van { parting } else { along(plan.back) },
                seats: 0.22 * w,
                driver: -1.0,
                is_closed: true,
                behind: is_van.then(|| Behind {
                    up: (up(0.2), up(0.9)),
                    along: (parting + 0.02, along(1.0)),
                    half: top.1,
                    is_ward: false,
                }),
            }
        }
        StandIn::GarbageTruck | StandIn::GarbageTruckReaching | StandIn::GarbageTruckTipping => {
            built(GARBAGE_TRUCK_M, (1.25, (1.8, 2.65), 0.08, 1.9))
        }
        StandIn::Sweeper => built(SWEEPER_M, (0.99, (1.2, 2.35), 0.1, 1.6)),
        StandIn::MailTruck => {
            let cab = built(MAIL_TRUCK_M, (0.945, (1.2, 2.33), 0.8, 2.05));
            Cab {
                // It is driven from the right, beside the boxes, and its screen leans back.
                driver: 1.0,
                front: (cab.front.0, cab.front.0 + 0.4 * l / MAIL_TRUCK_M.z),
                ..cab
            }
        }
        StandIn::IceCreamTruck | StandIn::IceCreamTruckSelling => {
            built(ICE_CREAM_TRUCK_M, (1.025, (1.4, 2.25), 0.6, 2.1))
        }
        StandIn::FoodTruck => Cab {
            is_closed: false,
            ..built(TRUCK_M, (1.0, (1.5, 2.3), 0.6, 1.9))
        },
        StandIn::Ambulance | StandIn::AmbulanceHurrying | StandIn::AmbulanceThere => {
            let foot = floor + h * 0.12;
            Cab {
                half: (w * 0.44, w * 0.44),
                front: (-l * 0.33, -l * 0.33),
                window: (foot + h * 0.35, foot + h * 0.55),
                roof: foot + h * 0.6,
                back: -l * 0.145,
                seats: 0.22 * w,
                driver: -1.0,
                is_closed: true,
                behind: Some(Behind {
                    up: (foot + h * 0.1, foot + h * 0.78),
                    along: (-l * 0.13, l * 0.48),
                    half: w * 0.5,
                    is_ward: true,
                }),
            }
        }
        StandIn::FireEngine | StandIn::FireEngineHurrying | StandIn::FireEngineThere => {
            let share = (
                crate::fire_engine_mesh::FOOT,
                crate::fire_engine_mesh::CAB_SHARE,
            );
            let foot = floor + h * share.0;
            Cab {
                half: (w * 0.48, w * 0.48),
                front: (nose + 0.12, nose + 0.12),
                window: (foot + h * 0.36, foot + h * 0.6),
                roof: foot + h * 0.66,
                back: nose + 0.12 + l * share.1,
                seats: 0.27 * w,
                driver: -1.0,
                is_closed: true,
                behind: None,
            }
        }
        _ => return None,
    })
}

/// Whether a vehicle has a cab that can be looked into from close by, and is not a car.
pub(crate) fn has_cab(kind: StandIn, size: Vec3) -> bool {
    matches!(kind, StandIn::Bus | StandIn::Tram) || cab_of(kind, size, 0.0).is_some()
}

/// Adds the walls, the floor and the roof of a room, seen from within. Each ring is a height,
/// half a width, and where its front is.
fn push_room(
    mesh: &mut MeshData,
    rings: &[(f32, f32, f32)],
    back: f32,
    colors: &[[f32; 4]],
    (floor, roof, wall): ([f32; 4], [f32; 4], [f32; 4]),
) {
    let ring = |(y, half, front): (f32, f32, f32)| {
        [
            Vec3::new(half, y, front),
            Vec3::new(half, y, back),
            Vec3::new(-half, y, back),
            Vec3::new(-half, y, front),
        ]
    };
    for (pair, color) in rings.windows(2).zip(colors) {
        let [low, high] = pair else { continue };
        let (low, high) = (ring(*low), ring(*high));
        for side in 0..4 {
            let next = (side + 1) % 4;
            let color = if side == 1 { wall } else { *color };
            push_face(mesh, [low[side], low[next], high[next], high[side]], color);
        }
    }
    if let Some(low) = rings.first() {
        let [a, b, c, d] = ring(*low);
        push_face(mesh, [d, c, b, a], floor);
    }
    if let Some(high) = rings.last() {
        let [a, b, c, d] = ring(*high);
        push_face(mesh, [a, b, c, d], roof);
    }
}

/// Adds what is within the cab of a vehicle painted `color`, if it has one.
pub(crate) fn push_cab(
    mesh: &mut MeshData,
    kind: StandIn,
    size: Vec3,
    stands_on: f32,
    color: [f32; 4],
) {
    let Some(cab) = cab_of(kind, size, stands_on) else {
        return;
    };
    let floor = cab.floor();
    let (sill, top) = cab.window;
    if cab.is_closed {
        // Nothing of a solid body is in the way.
        let (half, front) = (cab.half.0 - WITHIN_M * 0.5, cab.front.0 + WITHIN_M * 0.5);
        if cab.half.0 == cab.half.1 {
            hollow_out(
                mesh,
                Vec3::new(-half, floor, front),
                Vec3::new(half, cab.roof, cab.back - WITHIN_M * 0.5),
            );
        }
        let within = |(half, front): (f32, f32)| (half - WITHIN_M, front + WITHIN_M);
        let (foot, head) = (
            within((cab.half.0, cab.front.0)),
            within((cab.half.1, cab.front.1)),
        );
        push_room(
            mesh,
            &[
                (floor, foot.0, foot.1),
                (sill, foot.0, foot.1),
                (top, head.0, head.1),
                (cab.roof, head.0, head.1),
            ],
            cab.back - WITHIN_M,
            &[LOW, LINING, LINING],
            (FLOOR, LINING, WALL),
        );
    }
    if let Some(behind) = &cab.behind {
        push_behind(mesh, behind);
    }
    let of_paint = color.iter().take(3).map(|channel| channel * 97.0);
    let number = of_paint.sum::<f32>() as usize % COVERS.len();
    let cover = COVERS.get(number).copied().unwrap_or(DASHBOARD);
    let (z, (thick, deep)) = (cab.seat_z(), CUSHION_M);
    for side in [-1.0_f32, 1.0] {
        let x = side * cab.seats;
        if kind == StandIn::MailTruck && side != cab.driver {
            // Trays of letters.
            for tray in 0..2_u8 {
                let y = floor + 0.5 + f32::from(tray) * 0.3;
                push_box(mesh, Vec3::new(x, y, z), Vec3::new(0.5, 0.26, 0.55), SHEET);
            }
            continue;
        }
        let cushion = Vec3::new(x, floor + CUSHION_UP_M - thick * 0.5, z);
        push_padded(mesh, cushion, Vec3::new(SEAT_M.0, thick, deep), cover);
        let (foot, behind) = (floor + CUSHION_UP_M, z + deep * 0.5);
        let back = Vec3::new(x, foot + BACK_M * 0.5, behind);
        push_padded(mesh, back, Vec3::new(SEAT_M.0, BACK_M, SEAT_M.1), cover);
        let rest = Vec3::new(x, foot + BACK_M + REST_M.y * 0.5 + 0.02, behind + 0.02);
        push_padded(mesh, rest, REST_M, cover);
    }
    // The dashboard from side to side, and the wheel over it.
    let front = cab.front.0 + WITHIN_M;
    let wide = (cab.half.0 - WITHIN_M) * 2.0;
    push_box(
        mesh,
        Vec3::new(0.0, sill - 0.14, front + 0.17),
        Vec3::new(wide, 0.24, 0.34),
        DASHBOARD,
    );
    let wheel = Vec3::new(
        cab.driver * cab.seats,
        (floor + WHEEL_UP_M).max(sill + 0.02),
        z - WHEEL_BEFORE_M,
    );
    push_steering(mesh, wheel, WHEEL_M);
}

/// Adds the walls of a room behind a cab and what is in it: parcels, or a bed on wheels.
fn push_behind(mesh: &mut MeshData, behind: &Behind) {
    let ((low, high), (front, back)) = (behind.up, behind.along);
    let half = behind.half - WITHIN_M;
    push_room(
        mesh,
        &[(low, half, front), (high, half, front)],
        back - WITHIN_M,
        &[ROOM],
        (FLOOR, LINING, ROOM),
    );
    if behind.is_ward {
        let bed = Vec3::new(-half * 0.3, low + 0.62, back - 1.3);
        push_padded(mesh, bed, Vec3::new(0.56, 0.14, 1.9), SHEET);
        let locker = Vec3::new(half - 0.2, (low + high) * 0.5, (front + back) * 0.5);
        push_box(
            mesh,
            locker,
            Vec3::new(0.36, (high - low) * 0.9, (back - front) * 0.6),
            WALL,
        );
        return;
    }
    for (side, far, size) in [
        (-0.55, 0.9, Vec3::new(0.6, 0.95, 0.7)),
        (0.5, 0.7, Vec3::new(0.7, 0.62, 0.6)),
        (0.45, 1.5, Vec3::new(0.8, 1.15, 0.7)),
        (-0.4, 1.8, Vec3::new(0.9, 0.8, 0.8)),
    ] {
        let at = Vec3::new(side * half, low + size.y * 0.5, back - far);
        push_box(mesh, at, size, PARCEL);
    }
}

/// Where the feet of somebody [`super::DRIVER_M`] tall who drives a vehicle with a cab are, when it
/// stands on `floor`. `None` if nobody is seen to drive it, or its driver is part of it.
pub(crate) fn driver_at(kind: StandIn, size: Vec3, floor: f32) -> Option<Transform> {
    let cab = cab_of(kind, size, floor)?;
    Some(Transform::from_translation(DVec3::new(
        (cab.driver * cab.seats).into(),
        cab.floor().into(),
        cab.seat_z().into(),
    )))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::{Fineness, Looks};
    use crate::car_mesh::{is_glass, take_panes};
    use crate::primitives::figure_mesh_of;
    use ow_session::Dents;

    const DROP: f32 = 0.5;

    fn kinds() -> Vec<(StandIn, Vec3)> {
        let car = Vec3::new(1.8, 1.45, 4.4);
        let mut kinds: Vec<(StandIn, Vec3)> = [
            CarKind::Van,
            CarKind::BoxTruck,
            CarKind::TowTruck,
            CarKind::CarCarrier,
        ]
        .map(|kind| (StandIn::Car, kind.size_m(car)))
        .to_vec();
        kinds.extend([
            (StandIn::Bus, Vec3::new(2.55, 3.05, 12.0)),
            (StandIn::Tram, Vec3::new(2.65, 3.7, 13.4)),
            (StandIn::GarbageTruck, GARBAGE_TRUCK_M),
            (StandIn::Sweeper, SWEEPER_M),
            (StandIn::MailTruck, MAIL_TRUCK_M),
            (StandIn::IceCreamTruck, ICE_CREAM_TRUCK_M),
            (StandIn::FoodTruck, TRUCK_M),
            (StandIn::Ambulance, Vec3::new(2.2, 2.8, 6.6)),
            (StandIn::FireEngine, Vec3::new(2.5, 3.1, 9.0)),
        ]);
        kinds
    }

    fn built(kind: StandIn, size: Vec3, fineness: Fineness) -> MeshData {
        let color = [0.5, 0.1, 0.1, 1.0];
        let of = (Looks::of(0), fineness);
        figure_mesh_of(kind, size, color, DROP, of, Dents::NONE)
    }

    #[test]
    fn a_line_from_the_eye_goes_through_the_windscreen_to_the_driver() {
        for (kind, size) in kinds() {
            assert!(has_cab(kind, size), "{kind:?}");
            let mut mesh = built(kind, size, Fineness::Whole);
            assert_eq!(mesh.validate(), Ok(()), "{kind:?}");
            let panes = take_panes(&mut mesh);
            assert!(!panes.indices.is_empty(), "{kind:?}");
            assert!(mesh.colors.iter().all(|color| color[3] >= 0.0));
            let Some(feet) = driver_at(kind, size, -DROP) else {
                continue;
            };
            let head = feet.translation.as_vec3() + Vec3::Y * (SITS_M - 0.12);
            let eye = Vec3::new(head.x * 0.9, head.y, -size.z * 0.5 - 3.0);
            let at = |mesh: &MeshData, index: u32| Vec3::from_array(mesh.positions[index as usize]);
            let meets = |mesh: &MeshData| {
                mesh.indices.as_chunks::<3>().0.iter().any(|it| {
                    let [a, b, c] = it.map(|index| at(mesh, index));
                    hits(eye, head - eye, [a, b, c])
                })
            };
            assert!(meets(&panes), "{kind:?} has no pane before its driver");
            assert!(!meets(&mesh), "{kind:?}: something hides who drives it");
        }
    }

    /// Whether a way from a place meets a triangle, whichever side it is seen from.
    fn hits(from: Vec3, way: Vec3, [a, b, c]: [Vec3; 3]) -> bool {
        let out = (b - a).cross(c - a);
        let slope = out.dot(way);
        if slope.abs() < 1e-9 {
            return false;
        }
        let share = out.dot(a - from) / slope;
        let place = from + way * share;
        (0.0..1.0).contains(&share)
            && [(a, b), (b, c), (c, a)]
                .iter()
                .all(|(p, q)| (*q - *p).cross(place - *p).dot(out) >= 0.0)
    }

    /// The most triangles that looking into a vehicle with a cab may add to it, without who
    /// drives it.
    const ADDED_AT_MOST: usize = 1200;

    #[test]
    fn what_is_looked_into_costs_only_so_much_more() {
        for (kind, size) in kinds() {
            let near = built(kind, size, Fineness::Whole).triangle_count();
            let far = built(kind, size, Fineness::Middle);
            let added = near.saturating_sub(far.triangle_count());
            assert!(added < ADDED_AT_MOST, "{kind:?}: {added}");
            assert!(added > 10, "{kind:?}: {added}");
            assert!(far.colors.iter().any(|color| is_glass(*color)), "{kind:?}");
        }
    }

    #[test]
    fn who_drives_sits_within_the_cab_on_the_side_of_the_wheel() {
        for (kind, size) in kinds() {
            let Some(feet) = driver_at(kind, size, -DROP) else {
                continue;
            };
            let at = feet.translation.as_vec3();
            assert!(at.y > -DROP + 0.15, "{kind:?}: feet on the road, {}", at.y);
            assert!(at.y + SITS_M < size.y - DROP, "{kind:?}");
            assert_eq!(at.x > 0.0, kind == StandIn::MailTruck, "{kind:?}");
        }
    }
}
