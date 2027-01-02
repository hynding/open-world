//! How a golf cart is drawn: a short nose, a bench for two under a roof on thin posts, and a
//! place for bags behind.

use crate::car_mesh::{LAMP, TAIL, push_line};
use crate::primitives::{push_box, push_wheel, shade};
use ow_math::Vec3;
use ow_port_render::MeshData;

const DARK: [f32; 4] = [0.035, 0.035, 0.04, 1.0];
const RIM: [f32; 4] = [0.55, 0.55, 0.57, 1.0];
const BENCH: [f32; 4] = [0.42, 0.36, 0.27, 1.0];
const ROOF: [f32; 4] = [0.82, 0.82, 0.78, 1.0];
const BAG: [f32; 4] = [0.05, 0.09, 0.2, 1.0];
/// The radius and the width of a wheel, in metres, and where the axles are along the length
/// from the middle, as shares of it.
const WHEEL_M: (f32, f32) = (0.232, 0.2);
const AXLES: (f32, f32) = (-0.35, 0.31);
/// How high the bench is, and where its middle is along the length, as shares.
pub(crate) const BENCH_UP: f32 = 0.42;
pub(crate) const BENCH_BACK: f32 = 0.07;
/// How far to either side of the middle the two on it sit, as a share of the width.
pub(crate) const BENCH_ASIDE: f32 = 0.24;

/// Adds a golf cart so many metres wide, high and long that stands on `floor`, facing -Z.
pub(crate) fn push_golf_cart(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    let (w, h, l) = (size.x, size.y, size.z);
    let at = |x: f32, y: f32, z: f32| Vec3::new(x * w, floor + y * h, z * l);
    let mut part = |place: Vec3, size: Vec3, color: [f32; 4]| push_box(mesh, place, size, color);
    // The floor for the feet, the nose in two steps, and the body under the bench.
    part(
        at(0.0, 0.155, -0.08),
        Vec3::new(w * 0.92, 0.05, l * 0.5),
        DARK,
    );
    part(
        at(0.0, 0.235, -0.41),
        Vec3::new(w * 0.72, h * 0.13, l * 0.17),
        color,
    );
    part(
        at(0.0, 0.31, -0.355),
        Vec3::new(w * 0.86, h * 0.1, l * 0.13),
        color,
    );
    part(
        at(0.0, 0.39, -0.315),
        Vec3::new(w * 0.8, h * 0.09, l * 0.05),
        shade(color, 0.85),
    );
    part(
        at(0.0, 0.45, -0.29),
        Vec3::new(w * 0.78, h * 0.035, l * 0.07),
        DARK,
    );
    part(
        at(0.0, 0.265, 0.12),
        Vec3::new(w * 0.9, h * 0.2, l * 0.26),
        color,
    );
    part(
        at(0.0, 0.265, 0.36),
        Vec3::new(w * 0.7, h * 0.16, l * 0.24),
        color,
    );
    part(at(0.0, 0.18, 0.485), Vec3::new(w * 0.7, 0.09, 0.05), DARK);
    part(at(0.0, 0.18, -0.49), Vec3::new(w * 0.66, 0.09, 0.05), DARK);
    // The bench and its back.
    part(
        at(0.0, BENCH_UP - 0.03, BENCH_BACK),
        Vec3::new(w * 0.86, h * 0.06, l * 0.2),
        BENCH,
    );
    part(
        at(0.0, 0.57, 0.185),
        Vec3::new(w * 0.84, h * 0.16, 0.07),
        BENCH,
    );
    part(
        at(0.0, 0.975, 0.04),
        Vec3::new(w * 0.98, h * 0.03, l * 0.66),
        ROOF,
    );
    // Two bags of clubs behind.
    for x in [-0.17, 0.17] {
        part(at(x, 0.47, 0.37), Vec3::new(0.2, h * 0.32, 0.2), BAG);
        for club in 0..4_u8 {
            let (across, back) = (f32::from(club % 2) * 0.1 - 0.05, f32::from(club / 2) * 0.1);
            let head = at(x, 0.66, 0.37) + Vec3::new(across, 0.0, back - 0.05);
            part(head, Vec3::new(0.05, 0.08, 0.03), RIM);
        }
    }
    for side in [-1.0_f32, 1.0] {
        part(
            at(side * 0.3, 0.3, -0.424),
            Vec3::new(w * 0.13, h * 0.045, 0.03),
            LAMP,
        );
        part(
            at(side * 0.28, 0.3, 0.483),
            Vec3::new(w * 0.1, h * 0.04, 0.03),
            TAIL,
        );
        // The guards over the wheels.
        for (axle, long) in [(AXLES.0, 0.2), (AXLES.1, 0.24)] {
            let over = Vec3::new(0.2, 0.035, l * long);
            let mut place = at(side * 0.5, 0.0, axle);
            place.x -= side * 0.1;
            place.y = floor + WHEEL_M.0 * 2.0 + 0.05;
            part(place, over, color);
        }
        part(
            at(side * 0.47, 0.44, 0.09),
            Vec3::new(0.03, 0.03, l * 0.2),
            RIM,
        );
    }
    for side in [-1.0_f32, 1.0] {
        for (from, to) in [((0.44, -0.3), (0.95, -0.26)), ((0.34, 0.24), (0.95, 0.3))] {
            let (from, to) = (at(side * 0.43, from.0, from.1), at(side * 0.43, to.0, to.1));
            push_line(mesh, 0.03, (from, to), DARK);
        }
        for axle in [AXLES.0, AXLES.1] {
            let (radius, thick) = WHEEL_M;
            let mut hub = at(side * 0.5, 0.0, axle);
            (hub.x, hub.y) = (hub.x - side * thick * 0.5, floor + radius);
            push_wheel(mesh, hub, radius, thick, DARK);
            push_wheel(
                mesh,
                hub + Vec3::X * (side * 0.09),
                radius * 0.55,
                0.04,
                RIM,
            );
        }
    }
    // The steering wheel, before the seat on the left.
    let middle = at(-BENCH_ASIDE, 0.55, -0.16);
    let (up, across) = (Vec3::new(0.0, 0.15, -0.09), Vec3::X * 0.17);
    push_line(mesh, 0.035, (at(-BENCH_ASIDE, 0.42, -0.29), middle), DARK);
    let round = [up, across, up * -1.0, across * -1.0];
    for (index, from) in round.iter().enumerate() {
        let to = round[(index + 1) % round.len()];
        let corner = (*from + to) * 0.72;
        push_line(mesh, 0.028, (middle + *from, middle + corner), DARK);
        push_line(mesh, 0.028, (middle + corner, middle + to), DARK);
    }
}
