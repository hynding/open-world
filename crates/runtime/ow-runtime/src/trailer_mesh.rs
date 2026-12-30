//! How a trailer is drawn: an open bed with rails round it on two axles, and a drawbar.

use crate::car_mesh::{TAIL, push_line};
use crate::primitives::{push_box, push_wheel, shade};
use ow_math::Vec3;
use ow_port_render::MeshData;
use ow_vehicles::{DRAWBAR_M, TRAILER_BED_UP, TRAILER_BED_WIDE};

const TYRE: [f32; 4] = [0.03, 0.03, 0.033, 1.0];
const RIM: [f32; 4] = [0.5, 0.5, 0.52, 1.0];
const WOOD: [f32; 4] = [0.2, 0.125, 0.065, 1.0];
const BLINKER: [f32; 4] = [0.8, 0.32, 0.03, 1.0];
const PLATE: [f32; 4] = [0.85, 0.85, 0.82, 1.0];
/// How far each axle is from its middle, as a share of the length, and the radius and width of
/// a wheel, in metres.
const AXLE: f32 = 0.12;
const WHEEL_M: (f32, f32) = (0.295, 0.19);
/// How many boards its floor has.
const BOARDS: usize = 6;

/// Adds a trailer so many metres wide, high and long that stands on `floor`, its drawbar
/// towards -Z.
pub(crate) fn push_trailer(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    let (w, h, l) = (size.x, size.y, size.z);
    let bed = floor + h * TRAILER_BED_UP;
    let top = floor + h;
    let wide = w * TRAILER_BED_WIDE;
    let half = wide * 0.5;
    let steel = shade(color, 0.8);
    for board in 0..BOARDS {
        let each = wide / BOARDS as f32;
        let x = (board as f32 + 0.5) * each - half;
        let wood = shade(WOOD, 0.85 + 0.06 * ((board * 2) % 5) as f32);
        push_box(
            mesh,
            Vec3::new(x, bed - 0.02, 0.0),
            Vec3::new(each - 0.012, 0.04, l),
            wood,
        );
    }
    for side in [-1.0_f32, 1.0] {
        let x = side * (half + 0.02);
        push_box(
            mesh,
            Vec3::new(x, bed - 0.05, 0.0),
            Vec3::new(0.05, 0.12, l),
            color,
        );
        // The rails of its sides, on their posts.
        for up in [0.5, 1.0] {
            let y = bed + (top - bed) * up - 0.02;
            push_box(mesh, Vec3::new(x, y, 0.0), Vec3::new(0.035, 0.04, l), color);
        }
        for post in 0..4_u8 {
            let z = (f32::from(post) / 3.0 - 0.5) * (l - 0.05);
            let middle = Vec3::new(x, (bed + top) * 0.5, z);
            push_box(mesh, middle, Vec3::new(0.035, top - bed, 0.04), steel);
        }
        let (radius, thick) = WHEEL_M;
        let out = side * (w * 0.5 - thick * 0.5);
        for axle in [-AXLE, AXLE] {
            let hub = Vec3::new(out, floor + radius, axle * l);
            push_wheel(mesh, hub, radius, thick, TYRE);
            let face = hub + Vec3::X * (side * thick * 0.42);
            push_wheel(mesh, face, radius * 0.55, 0.04, RIM);
        }
        // One mudguard over both wheels, its ends bent down.
        let over = floor + radius * 2.0 + 0.05;
        let ends = AXLE * l + radius + 0.06;
        let guard = Vec3::new(w * 0.5 - half - 0.045, 0.03, ends * 1.3);
        let middle = Vec3::new(side * (half + 0.045 + guard.x * 0.5), over, 0.0);
        push_box(mesh, middle, guard, color);
        for end in [-1.0_f32, 1.0] {
            let from = Vec3::new(middle.x, over, end * ends * 0.63);
            let to = Vec3::new(middle.x, over - 0.24, end * ends);
            push_line(mesh, 0.05, (from, to), color);
        }
        let lamp = Vec3::new(side * (half - 0.09), bed - 0.06, l * 0.5 + 0.02);
        push_box(mesh, lamp, Vec3::new(0.15, 0.09, 0.03), TAIL);
        let blinker = lamp - Vec3::X * (side * 0.13);
        push_box(mesh, blinker, Vec3::new(0.08, 0.09, 0.03), BLINKER);
        // The two beams that meet at the ball.
        let from = Vec3::new(side * half * 0.8, bed - 0.09, -l * 0.5 + 0.1);
        let to = Vec3::new(0.0, bed - 0.09, -l * 0.5 - DRAWBAR_M + 0.12);
        push_line(mesh, 0.075, (from, to), color);
    }
    // The rail ahead, the gate behind, the axles, the coupling and its little wheel.
    for (z, thick) in [(-l * 0.5 + 0.02, 0.035), (l * 0.5 - 0.02, 0.03)] {
        for up in [0.5, 1.0] {
            let y = bed + (top - bed) * up - 0.02;
            push_box(
                mesh,
                Vec3::new(0.0, y, z),
                Vec3::new(wide, 0.04, thick),
                color,
            );
        }
    }
    for x in [-0.33, 0.0, 0.33] {
        let middle = Vec3::new(x * wide, (bed + top) * 0.5, l * 0.5 - 0.02);
        push_box(mesh, middle, Vec3::new(0.03, top - bed, 0.03), steel);
    }
    for axle in [-AXLE, AXLE] {
        let middle = Vec3::new(0.0, floor + WHEEL_M.0, axle * l);
        push_box(mesh, middle, Vec3::new(w * 0.86, 0.06, 0.06), steel);
    }
    let eye = Vec3::new(0.0, bed - 0.07, -l * 0.5 - DRAWBAR_M);
    push_box(
        mesh,
        eye + Vec3::Z * 0.06,
        Vec3::new(0.12, 0.1, 0.26),
        steel,
    );
    let jack = eye + Vec3::new(0.12, 0.0, 0.3);
    push_line(
        mesh,
        0.045,
        (jack + Vec3::Y * 0.22, jack - Vec3::Y * 0.16),
        RIM,
    );
    let plate = Vec3::new(0.0, bed - 0.07, l * 0.5 + 0.02);
    push_box(mesh, plate, Vec3::new(0.3, 0.13, 0.012), PLATE);
}
