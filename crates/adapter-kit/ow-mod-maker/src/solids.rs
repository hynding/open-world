//! What is solid of a shape that is only triangles.
//!
//! A server bumps nobody into the triangles of a file: it knows of the solids in
//! the text of a mod and of nothing else. Here a shape is laid out in cells, what
//! nothing from outside gets to is filled, and the cells are gathered into as few
//! boxes as will do.

use ow_math::Vec3;
use std::f32::consts::FRAC_PI_2;

/// The finest cells there are, in metres, and the most along the longest side.
const FINEST_M: f32 = 0.1;
const MOST_CELLS: f32 = 56.0;
/// How much larger the cells become each time there are too many boxes.
const COARSER: f32 = 1.3;
/// How many ways a wall may face within a quarter of a turn are told apart.
const WAYS: usize = 90;
/// The thinnest a box may be, in metres.
const THINNEST_M: f32 = 0.05;

/// A box, upright and turned about the vertical.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SolidBox {
    /// Its middle, in metres by the axes of the shape.
    pub middle: Vec3,
    /// Its width, height and length, in metres.
    pub size: Vec3,
    /// How far it is turned clockwise seen from above, in radians.
    pub turned_rad: f32,
}

impl SolidBox {
    /// The box as several that are each at most `longest` metres long, wide and high.
    pub fn cut(&self, longest: f32) -> Vec<Self> {
        let parts = self
            .size
            .to_array()
            .map(|it| (it / longest).ceil().clamp(1.0, 64.0));
        let [across, up, along] = parts.map(|it| it as usize);
        let size = Vec3::new(
            self.size.x / parts[0],
            self.size.y / parts[1],
            self.size.z / parts[2],
        );
        let at =
            |part: usize, parts: usize, size: f32| (part as f32 + 0.5 - parts as f32 * 0.5) * size;
        let mut cut = Vec::with_capacity(across * up * along);
        for x in 0..across {
            for y in 0..up {
                for z in 0..along {
                    let from = Vec3::new(
                        at(x, across, size.x),
                        at(y, up, size.y),
                        at(z, along, size.z),
                    );
                    cut.push(Self {
                        middle: self.middle + turned(from, -self.turned_rad),
                        size,
                        ..*self
                    });
                }
            }
        }
        cut
    }
}

/// Turns a point counter-clockwise seen from above.
fn turned(at: Vec3, rad: f32) -> Vec3 {
    let (sin, cos) = rad.sin_cos();
    Vec3::new(at.x * cos + at.z * sin, at.y, at.z * cos - at.x * sin)
}

/// How far most walls are turned from the axes, clockwise from above, in radians up to a
/// quarter of a turn.
fn lie_of(triangles: &[[Vec3; 3]]) -> f32 {
    let mut ways = [0.0_f32; WAYS];
    for [a, b, c] in triangles {
        let across = (*b - *a).cross(*c - *a);
        let level = across.x.hypot(across.z);
        // Only walls: what lies flat faces nowhere.
        if level.is_finite() && level > across.y.abs() {
            let way = across.x.atan2(-across.z).rem_euclid(FRAC_PI_2) / FRAC_PI_2;
            let way = (way * WAYS as f32).round() as usize % WAYS;
            if let Some(sum) = ways.get_mut(way) {
                *sum += level;
            }
        }
    }
    let most = (ways.iter().enumerate()).max_by(|(_, a), (_, b)| a.total_cmp(b));
    most.map_or(0.0, |(way, _)| way as f32 / WAYS as f32 * FRAC_PI_2)
}

/// A shape in cells.
struct Cells {
    cell_m: f32,
    low: Vec3,
    many: [usize; 3],
    solid: Vec<bool>,
    /// The box round the points of the shape in each cell.
    points: Vec<Option<(Vec3, Vec3)>>,
}

impl Cells {
    fn at(&self, [x, y, z]: [usize; 3]) -> usize {
        let [wide, high, _] = self.many;
        x + wide * (y + high * z)
    }

    fn is_solid(&self, at: [usize; 3]) -> bool {
        self.solid.get(self.at(at)).copied().unwrap_or(false)
    }

    /// Lays triangles out, and fills what is shut in.
    fn of(triangles: &[[Vec3; 3]], (low, high): (Vec3, Vec3), cell_m: f32) -> Self {
        let across = high - low;
        // One more on every side, for the outside to go round it.
        let many = [across.x, across.y, across.z].map(|m| (m / cell_m).ceil() as usize + 2);
        let count = many.iter().product();
        let mut cells = Self {
            cell_m,
            low: low - Vec3::splat(cell_m),
            many,
            solid: vec![false; count],
            points: vec![None; count],
        };
        for [a, b, c] in triangles {
            let longest = (*b - *a).length().max((*c - *a).length());
            let steps = (longest / (cell_m * 0.45))
                .ceil()
                .clamp(1.0, 4.0 * MOST_CELLS) as usize;
            for i in 0..=steps {
                for j in 0..=steps - i {
                    let (u, v) = (i as f32 / steps as f32, j as f32 / steps as f32);
                    cells.mark(*a + (*b - *a) * u + (*c - *a) * v);
                }
            }
        }
        cells.fill();
        cells
    }

    fn mark(&mut self, point: Vec3) {
        let at = (point - self.low) * (1.0 / self.cell_m);
        let [wide, high, deep] = self.many;
        // The box ends at the last point, which is still in the last cell.
        let along = |at: f32, many: usize| (at as usize).clamp(1, many.saturating_sub(2).max(1));
        let at = self.at([along(at.x, wide), along(at.y, high), along(at.z, deep)]);
        if let (Some(solid), Some(points)) = (self.solid.get_mut(at), self.points.get_mut(at)) {
            *solid = true;
            let (low, high) = points.unwrap_or((point, point));
            *points = Some((low.min(point), high.max(point)));
        }
    }

    /// Makes solid whatever cannot be reached from outside. Nobody comes in from below, so what
    /// stands on the ground without a floor is shut in too.
    fn fill(&mut self) {
        let [wide, high, deep] = self.many;
        let mut outside = vec![false; self.solid.len()];
        let mut waiting = vec![[0, high.saturating_sub(1), 0]];
        while let Some([x, y, z]) = waiting.pop() {
            let at = self.at([x, y, z]);
            match outside.get_mut(at) {
                Some(seen) if !*seen && !self.is_solid([x, y, z]) => *seen = true,
                _ => continue,
            }
            let mut go = |x: usize, y: usize, z: usize| {
                if x < wide && y >= 1 && y < high && z < deep {
                    waiting.push([x, y, z]);
                }
            };
            go(x + 1, y, z);
            go(x, y + 1, z);
            go(x, y, z + 1);
            go(x.wrapping_sub(1), y, z);
            go(x, y.wrapping_sub(1), z);
            go(x, y, z.wrapping_sub(1));
        }
        for z in 0..deep {
            for y in 1..high {
                for x in 0..wide {
                    let at = self.at([x, y, z]);
                    if let (Some(solid), Some(false)) = (self.solid.get_mut(at), outside.get(at)) {
                        *solid = true;
                    }
                }
            }
        }
    }

    /// Gathers the cells into boxes, or gives up at more than `most`.
    fn boxes(mut self, most: usize) -> Option<Vec<(Vec3, Vec3)>> {
        let mut boxes = Vec::new();
        let [wide, high, deep] = self.many;
        for y in 0..high {
            for z in 0..deep {
                for x in 0..wide {
                    let from = [x, y, z];
                    if !self.is_solid(from) {
                        continue;
                    }
                    if boxes.len() >= most {
                        return None;
                    }
                    // The largest that grows from here, whichever way it grows first.
                    let orders = [[0, 2, 1], [2, 0, 1], [1, 0, 2], [1, 2, 0]];
                    let grown = orders.map(|order| self.grown(from, order));
                    let size = |to: &[usize; 3]| -> usize {
                        (to.iter().zip(&from)).map(|(to, from)| to - from).product()
                    };
                    let to = grown.into_iter().max_by_key(size)?;
                    boxes.push(self.fitted(from, to));
                    self.take(from, to);
                }
            }
        }
        Some(boxes)
    }

    /// How far a box from a cell reaches that grows along each axis in this order.
    fn grown(&self, from: [usize; 3], order: [usize; 3]) -> [usize; 3] {
        let mut to = from.map(|at| at + 1);
        for axis in order {
            let end = self.many.get(axis).copied().unwrap_or(0);
            while to[axis] < end {
                let (mut low, mut high) = (from, to);
                low[axis] = to[axis];
                high[axis] = to[axis] + 1;
                if !self.all_solid(low, high) {
                    break;
                }
                to[axis] += 1;
            }
        }
        to
    }

    fn each(low: [usize; 3], high: [usize; 3]) -> impl Iterator<Item = [usize; 3]> {
        (low[2]..high[2]).flat_map(move |z| {
            (low[1]..high[1]).flat_map(move |y| (low[0]..high[0]).map(move |x| [x, y, z]))
        })
    }

    fn all_solid(&self, low: [usize; 3], high: [usize; 3]) -> bool {
        Self::each(low, high).all(|at| self.is_solid(at))
    }

    fn take(&mut self, low: [usize; 3], high: [usize; 3]) {
        for at in Self::each(low, high) {
            let at = self.at(at);
            if let Some(solid) = self.solid.get_mut(at) {
                *solid = false;
            }
        }
    }

    /// The corners of a box of cells, drawn in to where the shape is in its outermost ones.
    fn fitted(&self, from: [usize; 3], to: [usize; 3]) -> (Vec3, Vec3) {
        let corner = |at: [usize; 3]| {
            let at = at.map(|at| at as f32 * self.cell_m);
            (self.low + Vec3::from_array(at)).to_array()
        };
        let (mut low, mut high) = (corner(from), corner(to));
        for axis in 0..3 {
            let (mut last_of_first, mut first_of_last) = (to, from);
            last_of_first[axis] = from[axis] + 1;
            first_of_last[axis] = to[axis] - 1;
            let points =
                |low, high| Self::each(low, high).filter_map(|at| *self.points.get(self.at(at))?);
            let lowest = points(from, last_of_first).map(|(low, _)| low.to_array()[axis]);
            let highest = points(first_of_last, to).map(|(_, high)| high.to_array()[axis]);
            if let Some(lowest) = lowest.reduce(f32::min) {
                low[axis] = low[axis].max(lowest);
            }
            if let Some(highest) = highest.reduce(f32::max) {
                high[axis] = high[axis].min(highest);
            }
        }
        (Vec3::from_array(low), Vec3::from_array(high))
    }
}

/// At most `most` upright boxes that take up what the triangles enclose, as closely as so many
/// can. None of no triangles, or of some that are at no place.
pub fn solids_of(triangles: &[[Vec3; 3]], most: usize) -> Vec<SolidBox> {
    let is_somewhere = |corner: &Vec3| corner.is_finite();
    if triangles.is_empty() || most == 0 || !triangles.iter().flatten().all(is_somewhere) {
        return Vec::new();
    }
    let lies = lie_of(triangles);
    let laid: Vec<[Vec3; 3]> = (triangles.iter())
        .map(|triangle| triangle.map(|corner| turned(corner, lies)))
        .collect();
    let bounds = laid.iter().flatten().fold(
        (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)),
        |(low, high), corner| (low.min(*corner), high.max(*corner)),
    );
    let across = bounds.1 - bounds.0;
    let longest = across.x.max(across.y).max(across.z);
    let mut cell_m = (longest / MOST_CELLS).max(FINEST_M);
    let boxes = loop {
        // One box round everything is always few enough.
        if cell_m > longest {
            break vec![bounds];
        }
        if let Some(boxes) = Cells::of(&laid, bounds, cell_m).boxes(most) {
            break boxes;
        }
        cell_m *= COARSER;
    };
    let made = boxes.into_iter().map(|(low, high)| SolidBox {
        middle: turned((low + high) * 0.5, -lies),
        size: (high - low).max(Vec3::splat(THINNEST_M)),
        turned_rad: lies,
    });
    made.collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The sides of a box, turned clockwise from above.
    fn a_box(low: Vec3, high: Vec3, rad: f32) -> Vec<[Vec3; 3]> {
        let corner = |bits: usize| {
            let pick = |bit: usize, low: f32, high: f32| if bits & bit == 0 { low } else { high };
            let at = Vec3::new(
                pick(1, low.x, high.x),
                pick(2, low.y, high.y),
                pick(4, low.z, high.z),
            );
            turned(at, -rad)
        };
        [
            [0, 2, 3, 1],
            [4, 5, 7, 6],
            [0, 1, 5, 4],
            [2, 6, 7, 3],
            [0, 4, 6, 2],
            [1, 3, 7, 5],
        ]
        .into_iter()
        .flat_map(|side| {
            let [a, b, c, d] = side.map(corner);
            [[a, b, c], [a, c, d]]
        })
        .collect()
    }

    fn holds(boxes: &[SolidBox], at: Vec3) -> bool {
        boxes.iter().any(|it| {
            let from = turned(at - it.middle, it.turned_rad).abs();
            from.x <= it.size.x * 0.5 && from.y <= it.size.y * 0.5 && from.z <= it.size.z * 0.5
        })
    }

    #[test]
    fn a_turned_house_is_one_box_of_its_size() {
        let house = a_box(Vec3::new(3.0, 0.0, -4.0), Vec3::new(15.0, 7.0, 4.0), 0.4);
        let boxes = solids_of(&house, 20);
        assert_eq!(boxes.len(), 1, "{boxes:?}");
        let size = boxes[0].size;
        let off = |is: f32, was: f32| (is - was).abs() < 0.3;
        let (long, short) = (size.x.max(size.z), size.x.min(size.z));
        assert!(
            off(long, 12.0) && off(size.y, 7.0) && off(short, 8.0),
            "{size:?}"
        );
        assert!(holds(&boxes, turned(Vec3::new(9.0, 3.0, 0.0), -0.4)));
    }

    #[test]
    fn one_can_walk_through_an_arch() {
        let mut arch = a_box(Vec3::ZERO, Vec3::new(1.0, 4.0, 1.0), 0.0);
        arch.extend(a_box(
            Vec3::new(5.0, 0.0, 0.0),
            Vec3::new(6.0, 4.0, 1.0),
            0.0,
        ));
        arch.extend(a_box(
            Vec3::new(0.0, 4.0, 0.0),
            Vec3::new(6.0, 5.0, 1.0),
            0.0,
        ));
        let boxes = solids_of(&arch, 30);
        assert!(!holds(&boxes, Vec3::new(3.0, 1.0, 0.5)), "{boxes:?}");
        for solid in [(0.5, 2.0), (5.5, 2.0), (3.0, 4.5)] {
            assert!(holds(&boxes, Vec3::new(solid.0, solid.1, 0.5)), "{solid:?}");
        }
    }

    #[test]
    fn there_are_never_more_than_asked_for() {
        // Stairs of 40 steps.
        let stairs: Vec<[Vec3; 3]> = (0..40)
            .flat_map(|step| {
                let at = step as f32 * 0.3;
                a_box(
                    Vec3::new(0.0, at, at),
                    Vec3::new(2.0, at + 0.3, at + 0.3),
                    0.0,
                )
            })
            .collect();
        for most in [1, 7, 60] {
            let boxes = solids_of(&stairs, most);
            assert!((1..=most).contains(&boxes.len()), "{most}: {}", boxes.len());
        }
        assert!(solids_of(&[], 5).is_empty());
        assert!(solids_of(&[[Vec3::splat(f32::NAN); 3]], 5).is_empty());
        // A single point, and something flat.
        assert_eq!(solids_of(&[[Vec3::ONE; 3]], 5).len(), 1);
        let flat = [[Vec3::ZERO, Vec3::X * 9.0, Vec3::Z * 9.0]];
        assert!(!solids_of(&flat, 50).is_empty());
    }
}
