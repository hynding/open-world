//! What blows make of the car that is drawn: its metal pushed in, its glass cracked and
//! its lamps out.

use crate::car_mesh::{LAMP, TAIL, is_glass};
use ow_math::Vec3;
use ow_port_render::MeshData;
use ow_session::Dents;

/// How far a side is pushed in when it is dented, bent and crushed, in metres: the front
/// and the back, and the left and the right.
const ENDS_M: [f32; 4] = [0.0, 0.1, 0.27, 0.5];
const SIDES_M: [f32; 4] = [0.0, 0.05, 0.13, 0.22];
/// How much of a car's length gives way at an end, and along a side.
const END_SHARE: f32 = 0.3;
const SIDE_SHARE: f32 = 0.36;
/// How much the metal crumples, as a share of how far it is pushed in.
const CRUMPLES: f32 = 0.55;
/// How far a bonnet buckles up, as a share of how far it is pushed in.
const BUCKLES: f32 = 0.45;
/// How dark scraped paint is, as a share of what it was.
const SCRAPED: f32 = 0.55;
/// From which dent on glass is cracked and lamps are out.
const CRACKS_FROM: u8 = 2;
/// The colour of a crack in glass, and of a lamp that is out, linear.
const CRACK: [f32; 4] = [0.62, 0.68, 0.7, 1.0];
const OUT: [f32; 4] = [0.1, 0.1, 0.1, 1.0];
/// How many cracks run from where a pane was struck, how wide each is there, and how
/// far off the glass it is drawn, in metres.
const CRACKS: u32 = 11;
const CRACK_M: f32 = 0.022;
const OFF_GLASS_M: f32 = 0.006;

/// How rough the metal is at a place, from -1 to 1, much the same a little way on.
fn rough(at: Vec3, from: f32) -> f32 {
    (at.x * 6.1 + at.z * 3.7 + from).sin() * (at.y * 8.3 - at.z * 9.1 + from * 2.0).cos()
}

/// Knocks in a car so many metres wide, high and long that stands on `floor`, facing
/// -Z, whose vertices are the whole of `mesh`.
pub(crate) fn knock_in(mesh: &mut MeshData, size: Vec3, floor: f32, dents: Dents) {
    if dents.sides() == [0; 4] {
        return;
    }
    let levels = dents.sides().map(usize::from);
    let [front, back, left, right] = levels;
    let half = Vec3::new(size.x * 0.5, size.y, size.z * 0.5);
    crack(mesh, dents);
    for (position, color) in mesh.positions.iter_mut().zip(&mut mesh.colors) {
        let was = Vec3::from_array(*position);
        let mut at = was;
        let mut scrape = 0.0_f32;
        let high = ((was.y - floor) / size.y).clamp(0.0, 1.0);
        // The wheels stay round.
        let gives = (high * 3.0 - 0.6).clamp(0.0, 1.0);
        for (level, towards) in [(front, 1.0), (back, -1.0)] {
            let deep = ENDS_M.get(level).copied().unwrap_or(0.0);
            let from_end = half.z + was.z * towards;
            let share = (1.0 - from_end / (size.z * END_SHARE)).clamp(0.0, 1.0);
            if deep == 0.0 || share == 0.0 {
                continue;
            }
            let folds = deep * share * CRUMPLES * gives;
            at.z += towards * (deep * share + folds * rough(was, 0.4));
            at.x += folds * rough(was, 2.1) * 0.6;
            at.y += folds * rough(was, 4.4) * 0.5;
            // The lid stands up where it folds.
            let fold = (share * std::f32::consts::PI).sin();
            at.y += deep * BUCKLES * fold * (high * 4.0 - 1.4).clamp(0.0, 1.0);
            scrape = scrape.max(share * level as f32 / f32::from(Dents::WORST));
            let lamp = *color == LAMP || *color == TAIL;
            if lamp && level >= usize::from(CRACKS_FROM) && share > 0.5 {
                *color = OUT;
            }
        }
        for (level, towards) in [(left, 1.0), (right, -1.0)] {
            let deep = SIDES_M.get(level).copied().unwrap_or(0.0);
            let out = (-was.x * towards / half.x).clamp(0.0, 1.0);
            let along = (1.0 - (was.z / (size.z * SIDE_SHARE)).abs()).clamp(0.0, 1.0);
            let share = along.sqrt() * out;
            if deep == 0.0 || share == 0.0 {
                continue;
            }
            at.x += towards * deep * share * (1.0 + CRUMPLES * rough(was, 5.7) * gives);
            scrape = scrape.max(share * level as f32 / f32::from(Dents::WORST));
        }
        if !is_glass(*color) && *color != CRACK {
            let keeps = 1.0 - (1.0 - SCRAPED) * scrape * (0.6 + 0.4 * rough(was, 7.9));
            for channel in color.iter_mut().take(3) {
                *channel *= keeps;
            }
        }
        *position = at.to_array();
    }
    face_anew(mesh);
}

/// The panes of glass, each as the flat pieces it is made of from side to side, and those
/// as their corners.
fn panes_of(mesh: &MeshData) -> Vec<Vec<[Vec3; 4]>> {
    let mut panes: Vec<Vec<[Vec3; 4]>> = Vec::new();
    let mut last: Option<[u32; 4]> = None;
    for piece in mesh.indices.as_chunks::<3>().0.windows(2) {
        let [[a, b, c], [again, across, d]] = *piece else {
            continue;
        };
        let of_glass = |index: &u32| {
            let color = mesh.colors.get(*index as usize);
            color.copied().is_some_and(is_glass)
        };
        // Two triangles that share the line between two corners.
        if a != again || c != across || ![a, b, c, d].iter().all(of_glass) {
            continue;
        }
        let corner = |index: u32| {
            let at = mesh.positions.get(index as usize);
            at.map_or(Vec3::ZERO, |at| Vec3::from_array(*at))
        };
        let corners = [a, b, c, d].map(corner);
        let touches = last.is_some_and(|last| last.contains(&a) || last.contains(&b));
        match panes.last_mut().filter(|_| touches) {
            Some(pane) => pane.push(corners),
            None => panes.push(vec![corners]),
        }
        last = Some([a, b, c, d]);
    }
    panes
}

/// Draws cracks over the panes of the sides that were struck hard enough.
fn crack(mesh: &mut MeshData, dents: Dents) {
    let [front, back, left, right] = dents.sides().map(|level| level >= CRACKS_FROM);
    let mut panes = Vec::new();
    for facets in panes_of(mesh) {
        // A curved pane is cracked in the middle.
        let Some([a, b, c, d]) = facets.get(facets.len() / 2).copied() else {
            continue;
        };
        let normal = (c - a).cross(d - b).normalize_or(Vec3::ZERO);
        let struck = if normal.z.abs() > normal.x.abs() {
            (normal.z < 0.0 && front) || (normal.z > 0.0 && back)
        } else {
            (normal.x < 0.0 && left) || (normal.x > 0.0 && right)
        };
        if struck {
            panes.push(([a, b, c, d], normal));
        }
    }
    for ([a, b, c, d], normal) in panes {
        let at = |u: f32, v: f32| a.lerp(b, u).lerp(d.lerp(c, u), v) + normal * OFF_GLASS_M;
        let (u, v) = (0.36, 0.42);
        let middle = at(u, v);
        for number in 0..CRACKS {
            let turn = (number as f32 + 0.35 * rough(middle, number as f32)) / CRACKS as f32
                * std::f32::consts::TAU;
            let (sin, cos) = turn.sin_cos();
            // As far as the edge of the pane, or not quite.
            let edge = |from: f32, way: f32| {
                if way > 0.0 {
                    (0.97 - from) / way
                } else if way < 0.0 {
                    (0.03 - from) / way
                } else {
                    f32::MAX
                }
            };
            let far = edge(u, cos).min(edge(v, sin)) * (0.8 + 0.2 * rough(middle, turn));
            let tip = at(u + cos * far, v + sin * far);
            let across = (tip - middle).cross(normal).normalize_or(Vec3::ZERO) * CRACK_M * 0.5;
            let base = mesh.positions.len() as u32;
            for corner in [middle - across, tip, middle + across] {
                mesh.positions.push(corner.to_array());
                mesh.normals.push(normal.to_array());
                mesh.colors.push(CRACK);
            }
            let up = (tip - middle + across).cross(across * 2.0).dot(normal) > 0.0;
            mesh.indices.extend(if up {
                [base, base + 1, base + 2]
            } else {
                [base, base + 2, base + 1]
            });
        }
    }
}

/// Works out again which way every face looks.
fn face_anew(mesh: &mut MeshData) {
    let mut sums = vec![Vec3::ZERO; mesh.positions.len()];
    for triangle in mesh.indices.as_chunks::<3>().0 {
        let [a, b, c] = triangle.map(|index| {
            let index = index as usize;
            let at = mesh.positions.get(index);
            (index, at.map_or(Vec3::ZERO, |at| Vec3::from_array(*at)))
        });
        let normal = (b.1 - a.1).cross(c.1 - a.1);
        for (index, _) in [a, b, c] {
            if let Some(sum) = sums.get_mut(index) {
                *sum += normal;
            }
        }
    }
    for (normal, sum) in mesh.normals.iter_mut().zip(sums) {
        *normal = sum.normalize_or(Vec3::from_array(*normal)).to_array();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apart::Marks;
    use crate::car_mesh::push_car;
    use ow_vehicles::Parts;

    const SIZE: Vec3 = Vec3::new(1.8, 1.45, 4.4);

    fn car(gone: f64, blows: [f64; 4]) -> MeshData {
        let mut mesh = MeshData::default();
        let mut marks = Marks::new(Parts::WHOLE);
        push_car(
            &mut mesh,
            (SIZE, -0.52, 0.52),
            [0.5, 0.1, 0.1, 1.0],
            &mut marks,
        );
        knock_in(&mut mesh, SIZE, -0.52, Dents::of(gone, blows));
        mesh
    }

    fn reach(mesh: &MeshData, axis: usize) -> (f32, f32) {
        mesh.positions.iter().fold((0.0, 0.0), |(low, high), at| {
            (f32::min(low, at[axis]), f32::max(high, at[axis]))
        })
    }

    #[test]
    fn the_side_that_was_struck_is_pushed_in_and_the_others_are_not() {
        let whole = car(0.0, [1.0, 0.0, 0.0, 0.0]);
        let mut shorter = reach(&whole, 2).0;
        for gone in [0.1, 0.4, 0.9] {
            let front = car(gone, [1.0, 0.0, 0.0, 0.0]);
            assert_eq!(front.validate(), Ok(()));
            assert!(
                reach(&front, 2).0 > shorter,
                "{gone}: {:?}",
                reach(&front, 2)
            );
            shorter = reach(&front, 2).0;
            assert_eq!(reach(&front, 2).1, reach(&whole, 2).1);
        }
        let left = car(0.9, [0.0, 0.0, 1.0, 0.0]);
        assert!(reach(&left, 0).0 > reach(&whole, 0).0);
        assert_eq!(reach(&left, 0).1, reach(&whole, 0).1);
    }

    #[test]
    fn a_hard_blow_cracks_the_glass_on_its_side_and_puts_the_lamps_out() {
        let count = |mesh: &MeshData, what: [f32; 4]| {
            mesh.colors.iter().filter(|color| **color == what).count()
        };
        let (light, hard) = (
            car(0.1, [1.0, 0.0, 0.0, 0.0]),
            car(0.8, [1.0, 0.0, 0.0, 0.0]),
        );
        assert_eq!(count(&light, CRACK), 0);
        assert_eq!(count(&hard, CRACK), CRACKS as usize * 3);
        assert_eq!(count(&hard, LAMP), 0);
        assert!(count(&hard, TAIL) > 0);
    }
}
