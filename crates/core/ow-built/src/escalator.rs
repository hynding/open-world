//! Escalators: the tall stairs of raised stations, which move.
//!
//! The map has no escalators. A stair of more steps than anyone likes to climb is
//! taken to be one. A station has such a stair at either end of its platform; the one
//! goes up and the other down, by the way it climbs, so that everybody who holds the
//! same tiles has the same ones.

use crate::mesh::{BuiltMesh, Site, linear, local_corners};
use crate::tile::{Building, BuiltTile, Roof};
use ow_math::{DVec3, length_2d};
use std::collections::BTreeSet;

/// How many steps a stair has at least to be an escalator: over three metres and a
/// half of them.
const STEPS_LEAST: usize = 15;
/// The depth and the height of a step of a stair to a platform, in metres.
pub const ESCALATOR_STEP_M: (f64, f64) = (0.4, 0.25);
/// How far from that one may be as the tile has it, in metres.
const SLACK_M: f64 = 0.06;
/// The narrowest and the widest a stair is, in metres.
const WIDE_M: (f64, f64) = (1.2, 2.6);
/// One that climbs this way, east and north, or less than a quarter turn from it, goes
/// up. Hardly any street or track runs square to it.
const UP_BY: (f64, f64) = (0.97, 0.24);
/// How high the sides of an escalator are over its steps, how far they go below them,
/// how thick they are, and how much wider the handrail is, in metres.
const SIDE_M: f64 = 0.92;
const SIDE_DOWN_M: f64 = 0.45;
const SIDE_THICK_M: f64 = 0.08;
const RAIL_M: f64 = 0.05;
/// How far the plate at its upper end goes on over the platform, in metres. The end of a
/// platform is seldom quite square to its stair, and the plate bridges the gap.
const PLATE_M: f64 = 0.4;
/// How far over the platform the plate lies, in metres.
const PLATE_OVER_M: f64 = 0.01;
/// Brushed steel and the black of the rail, as sRGB.
const STEEL: [u8; 3] = [168, 172, 174];
const RAIL: [u8; 3] = [28, 28, 30];

/// A stair that moves.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Escalator {
    /// The middle of its lower end, half a step above the ground, in Earth-centred
    /// metres.
    pub foot: DVec3,
    /// The middle of its upper end, half a step below the platform.
    pub head: DVec3,
    /// Up there, as a unit direction.
    pub up: DVec3,
    /// Half its width between the sides, in metres.
    pub half_wide_m: f64,
    /// How many steps it has.
    pub steps: u32,
    /// Whether it goes up.
    pub is_up: bool,
}

impl Escalator {
    /// The unit direction up the slope.
    pub fn slope(&self) -> DVec3 {
        (self.head - self.foot).normalize_or(self.up)
    }

    /// The level unit direction from its left side to its right as one goes up it.
    pub fn aside(&self) -> DVec3 {
        self.slope().cross(self.up).normalize_or(DVec3::ZERO)
    }

    /// How far above a place its slope, or the plate at its upper end, is, in metres, if
    /// the place is over or under it, given in Earth-centred metres.
    pub fn over_m(&self, at: DVec3) -> Option<f64> {
        let from = at - self.foot;
        let rise = self.head - self.foot;
        let level = rise - self.up * rise.dot(self.up);
        let run_m = level.length();
        let way = level.try_normalize()?;
        let along_m = from.dot(way);
        let within = (0.0..=run_m + PLATE_M).contains(&along_m)
            && from.dot(self.aside()).abs() <= self.half_wide_m;
        let floor_m = if along_m > run_m {
            rise.dot(self.up) + ESCALATOR_STEP_M.1 * 0.5
        } else {
            rise.dot(self.up) * along_m / run_m
        };
        within.then(|| floor_m - from.dot(self.up))
    }

    /// How its steps move at a speed along the slope in metres per second.
    pub fn moves_m_s(&self, speed_m_s: f64) -> DVec3 {
        self.slope() * if self.is_up { speed_m_s } else { -speed_m_s }
    }
}

/// One step of a stair, in metres east and north of the first of them.
struct Step {
    index: usize,
    middle: (f64, f64),
    top_m: f64,
    wide_m: f64,
}

impl Step {
    fn of(index: usize, building: &Building, site: &Site, from_m: f64) -> Option<Self> {
        if building.roof != Roof::Deck || building.footprint.len() != 4 {
            return None;
        }
        let corners = local_corners(building, site);
        let [a, b, c, d] = corners.as_slice() else {
            return None;
        };
        let sides = [
            length_2d(b.0 - a.0, b.1 - a.1),
            length_2d(c.0 - b.0, c.1 - b.1),
        ];
        let (deep_m, wide_m) = (sides[0].min(sides[1]), sides[0].max(sides[1]));
        let fits = (deep_m - ESCALATOR_STEP_M.0).abs() < SLACK_M
            && (WIDE_M.0..=WIDE_M.1).contains(&wide_m);
        fits.then(|| Self {
            index,
            middle: (
                (a.0 + b.0 + c.0 + d.0) * 0.25,
                (a.1 + b.1 + c.1 + d.1) * 0.25,
            ),
            top_m: f64::from(building.base_m) + f64::from(building.height_m) - from_m,
            wide_m,
        })
    }

    /// Whether another is the next one down.
    fn leads_to(&self, other: &Self) -> bool {
        let apart_m = length_2d(
            self.middle.0 - other.middle.0,
            self.middle.1 - other.middle.1,
        );
        (self.top_m - other.top_m - ESCALATOR_STEP_M.1).abs() < SLACK_M
            && (apart_m - ESCALATOR_STEP_M.0).abs() < SLACK_M
    }
}

/// The escalators of a tile, each with the places of its steps in the tile's list of
/// buildings.
fn found(tile: &BuiltTile) -> Vec<(Escalator, Vec<usize>)> {
    let Some((first, from_m)) = tile
        .buildings
        .iter()
        .find(|building| building.roof == Roof::Deck)
        .and_then(|deck| Some((*deck.footprint.first()?, f64::from(deck.base_m))))
    else {
        return Vec::new();
    };
    let site = Site::at(first, from_m);
    let mut steps: Vec<Step> = tile
        .buildings
        .iter()
        .enumerate()
        .filter_map(|(index, building)| Step::of(index, building, &site, from_m))
        .collect();
    steps.sort_by(|a, b| b.top_m.total_cmp(&a.top_m));
    let mut found = Vec::new();
    while !steps.is_empty() {
        let mut run = vec![steps.remove(0)];
        while let Some(next) = run
            .last()
            .and_then(|last| steps.iter().position(|step| last.leads_to(step)))
        {
            run.push(steps.remove(next));
        }
        let (Some(high), Some(low)) = (run.first(), run.last()) else {
            break;
        };
        let run_m = length_2d(high.middle.0 - low.middle.0, high.middle.1 - low.middle.1);
        if run.len() < STEPS_LEAST || run_m <= f64::EPSILON {
            continue;
        }
        let way = (
            (high.middle.0 - low.middle.0) / run_m,
            (high.middle.1 - low.middle.1) / run_m,
        );
        let end = |step: &Step, on: f64| {
            let (half_m, half_rise_m) =
                (ESCALATOR_STEP_M.0 * 0.5 * on, ESCALATOR_STEP_M.1 * 0.5 * on);
            site.world(
                step.middle.0 + way.0 * half_m,
                step.middle.1 + way.1 * half_m,
                step.top_m + half_rise_m,
            )
        };
        let middle = |up: f64| site.world(low.middle.0, low.middle.1, up);
        let escalator = Escalator {
            foot: end(low, -1.0),
            head: end(high, 1.0),
            up: middle(1.0) - middle(0.0),
            half_wide_m: low.wide_m * 0.5,
            steps: run.len() as u32,
            is_up: way.0 * UP_BY.0 + way.1 * UP_BY.1 > 0.0,
        };
        found.push((escalator, run.iter().map(|step| step.index).collect()));
    }
    found
}

/// The escalators of a tile.
pub fn escalators(tile: &BuiltTile) -> Vec<Escalator> {
    found(tile)
        .into_iter()
        .map(|(escalator, _)| escalator)
        .collect()
}

/// The places in a tile's list of buildings of the steps of its escalators that are drawn
/// as they move and not with the buildings: all but the first and the last, which those
/// that move come out of and go into.
pub(crate) fn moving_steps(tile: &BuiltTile) -> BTreeSet<usize> {
    found(tile)
        .iter()
        .filter_map(|(_, steps)| steps.get(1..steps.len().saturating_sub(1)))
        .flatten()
        .copied()
        .collect()
}

/// Adds the sides and handrails of a tile's escalators to its mesh.
pub(crate) fn add_escalators(mesh: &mut BuiltMesh, tile: &BuiltTile) {
    let (steel, rail) = (linear(STEEL, 1.0), linear(RAIL, 1.0));
    for escalator in escalators(tile) {
        let (up, aside) = (escalator.up, escalator.aside());
        // Out over the ends, for those who step on and off.
        let slope = escalator.slope();
        let past = (slope - up * slope.dot(up)).normalize_or(DVec3::ZERO) * PLATE_M;
        let ends = [
            escalator.foot - past,
            escalator.foot,
            escalator.head,
            escalator.head + past,
        ];
        let wide = aside * escalator.half_wide_m;
        let under = up * -SIDE_DOWN_M;
        let (foot, head) = (escalator.foot + under, escalator.head + under);
        let sheet = [foot - wide, foot + wide, head + wide, head - wide];
        let [a, b, c, d] = sheet;
        mesh.quad(sheet, steel);
        mesh.quad([d, c, b, a], steel);
        let near = escalator.head + up * (ESCALATOR_STEP_M.1 * 0.5 + PLATE_OVER_M);
        let far = near + past;
        mesh.quad([near - wide, near + wide, far + wide, far - wide], steel);
        for side in [-1.0, 1.0] {
            let inner = aside * (escalator.half_wide_m * side);
            let outer = aside * ((escalator.half_wide_m + SIDE_THICK_M) * side);
            for pair in ends.windows(2) {
                let &[from, to] = pair else { continue };
                let mut box_of =
                    |low_m: f64, high_m: f64, (inner, outer): (DVec3, DVec3), color| {
                        let at = |end: DVec3, across: DVec3, up_m: f64| end + across + up * up_m;
                        for quad in [
                            // Within, without, and on top.
                            [
                                at(from, inner, low_m),
                                at(to, inner, low_m),
                                at(to, inner, high_m),
                                at(from, inner, high_m),
                            ],
                            [
                                at(from, outer, low_m),
                                at(to, outer, low_m),
                                at(to, outer, high_m),
                                at(from, outer, high_m),
                            ],
                            [
                                at(from, inner, high_m),
                                at(to, inner, high_m),
                                at(to, outer, high_m),
                                at(from, outer, high_m),
                            ],
                            [
                                at(from, inner, low_m),
                                at(from, outer, low_m),
                                at(from, outer, high_m),
                                at(from, inner, high_m),
                            ],
                            [
                                at(to, inner, low_m),
                                at(to, outer, low_m),
                                at(to, outer, high_m),
                                at(to, inner, high_m),
                            ],
                        ] {
                            mesh.quad(quad, color);
                            let [a, b, c, d] = quad;
                            mesh.quad([d, c, b, a], color);
                        }
                    };
                box_of(-SIDE_DOWN_M, SIDE_M, (inner, outer), steel);
                let wide = aside * (RAIL_M * 0.5 * side);
                box_of(SIDE_M, SIDE_M + RAIL_M, (inner - wide, outer + wide), rail);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::GeoPoint;
    use ow_geo::TileId;

    /// A tile with a stair of so many steps going down from a platform to the west.
    fn stair(steps: usize) -> BuiltTile {
        let east_deg = |m: f64| m / (111_320.0 * 34f64.to_radians().cos());
        let north_deg = |m: f64| m / 111_320.0;
        let slab = |from: f64, to: f64, wide: f64, top_m: f64| Building {
            footprint: [(from, 0.0), (to, 0.0), (to, wide), (from, wide)]
                .map(|(x, y)| GeoPoint::new(-118.45 + east_deg(x), 34.0 + north_deg(y)))
                .to_vec(),
            base_m: 20.0,
            height_m: top_m as f32,
            roof: Roof::Deck,
            roof_height_m: 0.0,
            wall_color: [150; 3],
            roof_color: [150; 3],
            purpose: crate::Purpose::Other,
            style: crate::Style::Plain,
            ground_m: Vec::new(),
            courts: Vec::new(),
            stilts: None,
        };
        let mut buildings = vec![slab(0.0, 40.0, 4.0, 6.0)];
        for step in 0..steps {
            let on = step as f64;
            buildings.push(slab(
                -0.4 * (on + 1.0),
                -0.4 * on,
                2.0,
                6.0 - 0.25 * (on + 1.0),
            ));
        }
        BuiltTile {
            buildings,
            ..BuiltTile::empty(TileId::new(15, 0, 0).unwrap())
        }
    }

    #[test]
    fn a_tall_stair_is_an_escalator_and_a_short_one_is_not() {
        assert!(escalators(&stair(STEPS_LEAST - 1)).is_empty());
        let all = escalators(&stair(20));
        let [escalator] = all.as_slice() else {
            panic!("{all:?}");
        };
        assert_eq!(escalator.steps, 20);
        assert!(escalator.is_up, "it climbs to the east");
        let rise = (escalator.head - escalator.foot).dot(escalator.up);
        assert!((rise - 5.0).abs() < 0.05, "{rise}");
        assert_eq!(moving_steps(&stair(20)).len(), 18);
        assert!(escalator.moves_m_s(0.5).dot(escalator.up) > 0.2);
    }

    #[test]
    fn a_place_on_it_is_on_its_slope() {
        let tile = stair(20);
        let escalator = escalators(&tile)[0];
        let middle = (escalator.foot + escalator.head) * 0.5;
        assert!(escalator.over_m(middle).unwrap().abs() < 1e-6);
        assert!((escalator.over_m(middle - escalator.up).unwrap() - 1.0).abs() < 1e-6);
        assert_eq!(escalator.over_m(middle + escalator.aside() * 1.2), None);
        let plate = escalator.over_m(escalator.head + escalator.slope() * 0.2);
        assert!((plate.unwrap() - 0.02).abs() < 0.03, "{plate:?}");
        assert_eq!(escalator.over_m(escalator.head + escalator.slope()), None);
    }
}
