//! What of a model is solid: a few boxes that fill it as it is seen.
//!
//! A model is looked at as a grid of small cells. Those its surface goes through are solid, and
//! so is whatever lies behind them where nobody gets to: a gap too narrow for somebody's leg is
//! closed, and the room between the legs of a hoist stays open. A few boxes then cover the solid
//! cells, the largest first, each drawn in to what it holds. Leaves give way and are not solid.
//!
//! It is worked out from the model itself, so a new model needs nothing more.

use crate::{Color, Prop, Solid};
use ow_math::Vec3;
use std::sync::OnceLock;

/// The most boxes a model is solid as.
pub const MOST_BULKS: usize = 14;
/// How many cells there are along the longest side, and the least a cell is long, in metres.
const CELLS: f32 = 28.0;
const LEAST_CELL_M: f32 = 0.07;
/// What is narrower than twice this lets nothing through, in metres.
const CLOSES_M: f32 = 0.2;
/// The most cells that is, of a model that is very thin.
const MOST_CLOSED: f32 = 4.0;
/// How much of a further layer of cells must be solid for a box to take it in.
const LAYER_FULL: f32 = 0.8;
/// The boxes cover this share of what is solid, and none is added for less than that share.
const COVERED: f32 = 0.96;
const LEAST_GAIN: f32 = 0.01;
/// What is lower than this counts so many times as much as what is higher, in metres.
const LOW_M: f32 = 2.0;
const LOW_COUNTS: f32 = 4.0;
/// From how many cells a box is tried to be grown each time.
const SEEDS: usize = 5;
/// The least half a side of a box, in metres: thinner ones are passed through by what is fast.
const LEAST_HALF_M: f32 = 0.03;
/// A face this narrow and at least this long is of a wire, a string or a net, in metres.
const WIRE_M: (f32, f32) = (0.012, 0.25);
/// How much greener than red a leaf is at least, and how much redder than blue: green paint has
/// more blue in it.
const LEAF_GREENER: (f32, f32) = (1.12, 1.1);
/// A model of which this share is leaves is a plant, with nothing solid but its stem.
const MOSTLY_LEAVES: f32 = 0.6;
/// A colour that no model has of its own, to tell its main one.
const MAIN: Color = [0.13, 0.27, 0.61, 1.0];

/// A box that is solid, upright in the frame of its model.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bulk {
    /// Its middle, from the origin of the model, in metres.
    pub middle: Vec3,
    /// Half its size along each axis, in metres.
    pub half: Vec3,
}

/// Three numbers of cells, along each axis.
type Cell = [usize; 3];

/// The cells of a model, with a rim of empty ones at its sides and over it.
struct Grid {
    low: Vec3,
    cell: Vec3,
    count: Cell,
    /// The first cells and the last that the model itself reaches into, along each axis.
    model: (Cell, Cell),
    /// The corners of what of the surface is in each cell; the first is over the second where
    /// there is none of it.
    holds: Vec<(Vec3, Vec3)>,
}

const NOTHING: (Vec3, Vec3) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));

impl Grid {
    fn over(solid: &Solid, rim_m: f32) -> Self {
        let (low, high) = solid.bounds();
        let size = high - low;
        let side = (size.x.max(size.y).max(size.z) / CELLS).max(LEAST_CELL_M);
        let along = |long: f32| (long / side).ceil().max(1.0);
        let many = [along(size.x), along(size.y), along(size.z)];
        let cell = Vec3::new(size.x / many[0], size.y / many[1], size.z / many[2]);
        let cell = cell.max(Vec3::splat(1e-3));
        let rim = [cell.x, cell.y, cell.z].map(|long| (rim_m / long).min(MOST_CLOSED).ceil() + 1.0);
        // There is no way in from below.
        let low = low - Vec3::new(rim[0] * cell.x, 0.0, rim[2] * cell.z);
        let count = [
            (many[0] + rim[0] * 2.0) as usize,
            (many[1] + rim[1]) as usize,
            (many[2] + rim[2] * 2.0) as usize,
        ];
        Self {
            low,
            cell,
            count,
            model: (
                [rim[0] as usize, 0, rim[2] as usize],
                [
                    (rim[0] + many[0]) as usize - 1,
                    many[1] as usize - 1,
                    (rim[2] + many[2]) as usize - 1,
                ],
            ),
            holds: vec![NOTHING; count.iter().product()],
        }
    }

    fn at(&self, [x, y, z]: Cell) -> usize {
        (y * self.count[2] + z) * self.count[0] + x
    }

    fn cell_of(&self, index: usize) -> Cell {
        let [wide, _, long] = self.count;
        [index % wide, index / (wide * long), index / wide % long]
    }

    /// Notes that the surface goes through a place.
    fn mark(&mut self, place: Vec3) {
        let from = place - self.low;
        // What lies on the far side of the model is in its last cell, not in the rim.
        let (first, last) = self.model;
        let within = |at: f32, axis: usize| (at.max(0.0) as usize).clamp(first[axis], last[axis]);
        let index = self.at([
            within(from.x / self.cell.x, 0),
            within(from.y / self.cell.y, 1),
            within(from.z / self.cell.z, 2),
        ]);
        if let Some(held) = self.holds.get_mut(index) {
            *held = (held.0.min(place), held.1.max(place));
        }
    }

    /// Notes every cell a triangle goes through, unless it is of a wire.
    fn mark_face(&mut self, [a, b, c]: [Vec3; 3]) {
        // The longest side first, and then row by row up to the corner across from it.
        let sides = [(a, b, c), (b, c, a), (c, a, b)];
        let long = |(a, b, _): &(Vec3, Vec3, Vec3)| (*b - *a).length();
        let Some((a, b, c)) = sides.into_iter().max_by(|x, y| long(x).total_cmp(&long(y))) else {
            return;
        };
        let long_m = (b - a).length().max(1e-6);
        let high_m = (b - a).cross(c - a).length() / long_m;
        if high_m < WIRE_M.0 && long_m > WIRE_M.1 {
            return;
        }
        let step_m = self.cell.x.min(self.cell.y).min(self.cell.z) * 0.6;
        let rows = (high_m / step_m).ceil().clamp(1.0, 200.0) as u32;
        for row in 0..=rows {
            let up = row as f32 / rows as f32;
            let (from, to) = (a + (c - a) * up, b + (c - b) * up);
            let steps = ((to - from).length() / step_m).ceil().clamp(1.0, 400.0) as u32;
            for at in 0..=steps {
                self.mark(from + (to - from) * (at as f32 / steps as f32));
            }
        }
    }

    /// Spreads what is set by so many cells along each axis.
    fn spread(&self, set: &[bool], by: Cell) -> Vec<bool> {
        let mut now = set.to_vec();
        let strides = [1, self.count[0] * self.count[2], self.count[0]];
        for axis in 0..3 {
            let (stride, count) = (strides[axis], self.count[axis]);
            let mut next = now.clone();
            for index in (0..now.len()).filter(|index| now.get(*index) == Some(&true)) {
                let place = self.cell_of(index)[axis];
                for off in 1..=by[axis] {
                    if off <= place
                        && let Some(to) = next.get_mut(index - off * stride)
                    {
                        *to = true;
                    }
                    if place + off < count
                        && let Some(to) = next.get_mut(index + off * stride)
                    {
                        *to = true;
                    }
                }
            }
            now = next;
        }
        now
    }

    /// Which cells are solid: those of the surface and those behind it that nothing gets to.
    fn solid(&self) -> Vec<bool> {
        let surface: Vec<bool> = self.holds.iter().map(|(a, b)| a.x <= b.x).collect();
        let by = |long: f32| (CLOSES_M / long).min(MOST_CLOSED).round() as usize;
        let by = [by(self.cell.x), by(self.cell.y), by(self.cell.z)];
        let shut = self.spread(&surface, by);
        let mut open = vec![false; shut.len()];
        let mut next = Vec::new();
        let strides = [1, self.count[0] * self.count[2], self.count[0]];
        let first = self.at([0, self.count[1] - 1, 0]);
        next.push(first);
        if let Some(open) = open.get_mut(first) {
            *open = true;
        }
        while let Some(index) = next.pop() {
            let place = self.cell_of(index);
            for axis in 0..3 {
                let before = (place[axis] > 0).then(|| index - strides[axis]);
                let after = (place[axis] + 1 < self.count[axis]).then(|| index + strides[axis]);
                for to in before.into_iter().chain(after) {
                    if shut.get(to) == Some(&false)
                        && let Some(open) = open.get_mut(to)
                        && !*open
                    {
                        *open = true;
                        next.push(to);
                    }
                }
            }
        }
        let open = self.spread(&open, by);
        let both = surface.iter().zip(&open);
        both.map(|(surface, open)| *surface || !open).collect()
    }
}

/// Some cells in a block: the first and the last along each axis.
type Block = (Cell, Cell);

fn cells((from, to): Block) -> impl Iterator<Item = Cell> {
    (from[1]..=to[1]).flat_map(move |y| {
        (from[2]..=to[2]).flat_map(move |z| (from[0]..=to[0]).map(move |x| [x, y, z]))
    })
}

/// Grows a block from a cell, a layer at a time to each side in turn, over what is solid.
fn grown(grid: &Grid, solid: &[bool], from: Cell, axes: [usize; 3]) -> Block {
    let mut block = (from, from);
    // Which ways it may still grow: what was not solid once is not looked at again.
    let mut ways: Vec<(usize, bool)> = axes
        .into_iter()
        .flat_map(|axis| [(axis, true), (axis, false)])
        .collect();
    while !ways.is_empty() {
        ways.retain(|&(axis, up)| {
            let mut layer = block;
            let at = if up {
                block.1[axis] + 1
            } else if let Some(at) = block.0[axis].checked_sub(1) {
                at
            } else {
                return false;
            };
            if at >= grid.count[axis] {
                return false;
            }
            (layer.0[axis], layer.1[axis]) = (at, at);
            let mut hollow = 0.0;
            let all: usize = (0..3)
                .map(|axis| layer.1[axis] + 1 - layer.0[axis])
                .product();
            let most_hollow = all as f32 * (1.0 - LAYER_FULL);
            for cell in cells(layer) {
                if solid.get(grid.at(cell)) != Some(&true) {
                    hollow += 1.0;
                    if hollow > most_hollow {
                        return false;
                    }
                }
            }
            block.0[axis] = block.0[axis].min(at);
            block.1[axis] = block.1[axis].max(at);
            true
        });
    }
    block
}

/// A block drawn in to the surface it holds.
fn drawn_in(grid: &Grid, block: Block) -> Bulk {
    let side = |axis: usize, is_high: bool| {
        let mut layer = block;
        let at = if is_high { block.1 } else { block.0 }[axis];
        (layer.0[axis], layer.1[axis]) = (at, at);
        let edge = |it: Vec3| it.to_array()[axis];
        let held = cells(layer).filter_map(|cell| grid.holds.get(grid.at(cell)));
        let held = held.filter(|(low, high)| low.x <= high.x);
        let found = if is_high {
            held.map(|(_, high)| edge(*high)).reduce(f32::max)
        } else {
            held.map(|(low, _)| edge(*low)).reduce(f32::min)
        };
        let cell = (at + usize::from(is_high)) as f32 * edge(grid.cell);
        found.unwrap_or(edge(grid.low) + cell)
    };
    let low = Vec3::new(side(0, false), side(1, false), side(2, false));
    let high = Vec3::new(side(0, true), side(1, true), side(2, true));
    Bulk {
        middle: (low + high) * 0.5,
        half: ((high - low) * 0.5).max(Vec3::splat(LEAST_HALF_M)),
    }
}

fn is_leaf([red, green, blue, _]: Color) -> bool {
    green > red * LEAF_GREENER.0 && red > blue * LEAF_GREENER.1
}

/// The boxes that cover what of a mesh is solid; its main colour is [`MAIN`].
fn bulks_of(mesh: &Solid) -> Vec<Bulk> {
    let place = |index: &u32| {
        let at = mesh.positions.get(*index as usize).copied();
        at.map_or(Vec3::ZERO, Vec3::from_array)
    };
    let mut hard = Vec::new();
    let (mut all_m2, mut leaves_m2) = (0.0, 0.0);
    for face in mesh.indices.as_chunks::<3>().0 {
        let [a, b, c] = face.each_ref().map(place);
        let m2 = (b - a).cross(c - a).length() * 0.5;
        all_m2 += m2;
        let color = mesh.colors.get(face[0] as usize).copied();
        if color.is_some_and(is_leaf) {
            leaves_m2 += m2;
        } else {
            hard.push([a, b, c]);
        }
    }
    if all_m2 <= 0.0 || leaves_m2 > all_m2 * MOSTLY_LEAVES {
        return Vec::new();
    }
    let mut grid = Grid::over(mesh, CLOSES_M);
    for face in hard {
        grid.mark_face(face);
    }
    let solid = grid.solid();
    let mut left = solid.clone();
    // What people and cars come up against counts more than what is over their heads.
    let low_rows = ((LOW_M / grid.cell.y).ceil() as usize).max(1);
    let weight = |cell: Cell| if cell[1] < low_rows { LOW_COUNTS } else { 1.0 };
    let weigh = |found: &[bool]| -> f32 {
        let all = (0..found.len()).filter(|it| found.get(*it) == Some(&true));
        all.map(|it| weight(grid.cell_of(it))).sum()
    };
    let whole = weigh(&solid);
    let mut bulks = Vec::new();
    let mut tried: Vec<Block> = Vec::new();
    while bulks.len() < MOST_BULKS {
        let bare: Vec<usize> = (0..left.len())
            .filter(|it| left.get(*it) == Some(&true))
            .collect();
        if weigh(&left) <= whole * (1.0 - COVERED) {
            break;
        }
        let gain = |block: &Block| {
            let bare = cells(*block).filter(|cell| left.get(grid.at(*cell)) == Some(&true));
            bare.map(weight).sum::<f32>()
        };
        let every = bare.len().div_ceil(SEEDS);
        let seeds = bare.iter().skip(every / 2).step_by(every);
        tried.extend(seeds.flat_map(|seed| {
            let from = grid.cell_of(*seed);
            [[1, 0, 2], [0, 2, 1]].map(|axes| grown(&grid, &solid, from, axes))
        }));
        let best = tried
            .iter()
            .map(|block| (gain(block), *block))
            .max_by(|a, b| a.0.total_cmp(&b.0));
        let Some((gained, block)) = best else { break };
        if gained < whole * LEAST_GAIN {
            break;
        }
        for cell in cells(block) {
            if let Some(left) = left.get_mut(grid.at(cell)) {
                *left = false;
            }
        }
        bulks.push(drawn_in(&grid, block));
    }
    bulks
}

impl Prop {
    /// The boxes that are solid of it, as it is made, worked out once for each: at most
    /// [`MOST_BULKS`]. Empty for a plant, which is hard at its stem alone.
    pub fn bulks(self) -> &'static [Bulk] {
        static BULKS: [OnceLock<Vec<Bulk>>; Prop::ALL.len()] =
            [const { OnceLock::new() }; Prop::ALL.len()];
        let kept = BULKS.get(usize::from(self.number()));
        kept.map_or(&[], |kept| {
            kept.get_or_init(|| bulks_of(&self.solid(MAIN))).as_slice()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boxes_are_few_and_lie_within_the_model() {
        // All of them would take a minute without optimisation.
        for prop in Prop::ALL.iter().step_by(23) {
            let model = prop.measure();
            let bulks = prop.bulks();
            assert!(bulks.len() <= MOST_BULKS, "{prop:?}");
            for bulk in bulks {
                let (low, high) = (bulk.middle - bulk.half, bulk.middle + bulk.half);
                let over = (model.low - low).max(high - model.high);
                let most_m = over.x.max(over.y).max(over.z);
                assert!(most_m < LEAST_CELL_M + 0.01, "{prop:?} {bulk:?}");
                let half = bulk.half;
                assert!(half.x.min(half.y).min(half.z) > 0.0, "{prop:?} {bulk:?}");
            }
        }
    }
}
