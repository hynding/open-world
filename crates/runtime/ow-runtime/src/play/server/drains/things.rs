//! What lies and grows in the storm drains: rubbish the rain has left, roots from the trees above,
//! a fish that somebody painted on the wall.
//!
//! It follows from the number of the cover, so the same lies there each time. It stops nobody.

use super::Net;
use crate::play::server::PlayServer;
use crate::spawn_replicated;
use ow_built::{CHAMBER_M, DRAIN_WIDE_M};
use ow_entity::World;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, hypot, wrap_angle};
use ow_props::Prop;
use ow_session::{Appearance, PrimitiveShape};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// A model, its main colour and how high its foot is over the floor, in metres.
type Thing = (Prop, [f32; 4], f64);

/// What there is by the walls of chambers.
const IN_CHAMBERS: &[Thing] = &[
    (Prop::WashedUpRubbish, [0.5, 0.36, 0.2, 1.0], 0.0),
    (Prop::CartInTheDrain, [0.5, 0.52, 0.54, 1.0], 0.0),
    (Prop::CandlesByABlanket, [0.4, 0.12, 0.1, 1.0], 0.0),
    (Prop::RootsFromAbove, [0.24, 0.15, 0.08, 1.0], 1.3),
    (Prop::FishPaintedOnTheWall, [0.06, 0.36, 0.5, 1.0], 1.0),
    (Prop::NameOnTheWall, [0.75, 0.12, 0.4, 1.0], 1.05),
    (Prop::PipeWithAWheel, [0.5, 0.18, 0.06, 1.0], 0.35),
    (Prop::RatsNestInAPipe, [0.3, 0.24, 0.2, 1.0], 0.0),
    (Prop::MushroomsInTheDamp, [0.8, 0.74, 0.6, 1.0], 0.0),
    (Prop::SkateboardSomebodyLost, [0.1, 0.3, 0.36, 1.0], 0.0),
];
/// What there is by the walls of the drains between them: nothing of it is in the way.
const IN_DRAINS: &[Thing] = &[
    (Prop::SkateboardSomebodyLost, [0.1, 0.3, 0.36, 1.0], 0.0),
    (Prop::MushroomsInTheDamp, [0.8, 0.74, 0.6, 1.0], 0.0),
    (Prop::PipeWithAWheel, [0.5, 0.18, 0.06, 1.0], 0.3),
];
/// How many things there are in a chamber at most, and the share of drains that have one.
const MOST: usize = 2;
const SHARE: f64 = 0.6;
/// How many ways from the middle of a chamber are tried.
const WAYS: u32 = 24;
/// How much of the wall is left free beside the way into a drain, beside the rungs, beside what
/// lies there to be picked up, and beside another thing, in radians from the middle of each.
const FROM_DRAIN_RAD: f64 = 1.05;
const FROM_RUNGS_RAD: f64 = 0.75;
const FROM_FIND_RAD: f64 = 0.65;
const FROM_EACH_OTHER_RAD: f64 = 0.85;
/// How far things are from the wall, in metres.
const OFF_WALL_M: f64 = 0.02;
/// The shortest drain with a thing in it, in metres.
const LEAST_LONG_M: f64 = 9.0;
/// Sets them apart from what else follows from the number of a cover.
const SEED: u64 = 0xD2A1_0009;

/// Puts a thing with the middle of its foot at a place, its front that way.
fn put(
    world: &mut World,
    (prop, color, up_m): Thing,
    at: Geodetic,
    front_rad: f64,
) -> ow_entity::Entity {
    let size = prop.size_m();
    let middle = super::lifted(at, up_m + f64::from(size.y) * 0.5);
    let look = Appearance::Primitive {
        shape: PrimitiveShape::Prop(prop),
        size,
        color,
    };
    spawn_replicated(world, PlayServer::person_transform(middle, front_rad), look).0
}

/// The ways from the middle of a chamber where things are: clear of the drains that go off that
/// way, of the rungs and of a find.
fn free_ways(legs: &[f64], rungs_rad: f64, find_rad: Option<f64>, rng: &mut SeededRng) -> Vec<f64> {
    let first = rng.index(WAYS as usize) as u32;
    let apart = |a: f64, b: f64| wrap_angle(a - b).abs();
    let mut found: Vec<f64> = Vec::new();
    for number in 0..WAYS {
        let way = f64::from((first + number) % WAYS) / f64::from(WAYS) * TAU;
        let is_free = legs.iter().all(|leg| apart(*leg, way) > FROM_DRAIN_RAD)
            && apart(rungs_rad, way) > FROM_RUNGS_RAD
            && find_rad.is_none_or(|find| apart(find, way) > FROM_FIND_RAD)
            && found
                .iter()
                .all(|other| apart(*other, way) > FROM_EACH_OTHER_RAD);
        if is_free && found.len() < MOST {
            found.push(way);
        }
    }
    found
}

impl Net {
    /// Puts what lies and grows there into its chambers and drains.
    pub(super) fn put_things(&mut self, world: &mut World) {
        for (index, shaft) in self.laid.shafts.iter().enumerate() {
            let mut rng = SeededRng::new(SEED ^ shaft.cover as u64);
            let legs = Self::goes_off(&self.laid, index);
            let rungs_rad = self.rungs_rad.get(index).copied().unwrap_or(0.0);
            let floor = shaft.floor();
            let find = self.finds.get(&index);
            let find = find.map(|(_, lies, _)| super::heading_to(floor, *lies));
            let frame = LocalFrame::at(floor);
            let mut next = rng.index(IN_CHAMBERS.len());
            for way in free_ways(&legs, rungs_rad, find, &mut rng) {
                let thing = IN_CHAMBERS[next % IN_CHAMBERS.len()];
                next += 1 + rng.index(3);
                let size = thing.0.size_m();
                // The wall is round: a wide thing stands farther in.
                let half_m = f64::from(size.x) * 0.5;
                let wall_m = (CHAMBER_M * CHAMBER_M - half_m * half_m).max(0.0).sqrt();
                let out_m = wall_m - f64::from(size.z) * 0.5 - OFF_WALL_M;
                let at = frame.to_world(ow_character::heading_vector(way) * out_m);
                let at = Geodetic::from_ecef(at);
                self.parts.push(put(world, thing, at, way + PI));
            }
        }
        for leg in &self.laid.legs {
            let Some((from, to)) = self.laid.ends(*leg) else {
                continue;
            };
            let mut rng = SeededRng::new(SEED ^ leg.from as u64 ^ (leg.to as u64) << 16);
            let frame = LocalFrame::at(from);
            let way = frame.to_local(to.to_ecef());
            let long_m = hypot(way.x, way.z);
            let (is_wanted, share) = (rng.chance(SHARE), rng.range(0.35, 0.65));
            let thing = IN_DRAINS[rng.index(IN_DRAINS.len())];
            if !is_wanted || long_m < LEAST_LONG_M {
                continue;
            }
            let heading = super::heading_to(from, to);
            let side = heading + FRAC_PI_2 * if rng.chance(0.5) { 1.0 } else { -1.0 };
            let aside_m = DRAIN_WIDE_M * 0.5 - f64::from(thing.0.size_m().z) * 0.5 - OFF_WALL_M;
            let at: DVec3 = way * share + ow_character::heading_vector(side) * aside_m;
            let at = Geodetic::from_ecef(frame.to_world(at));
            self.parts.push(put(world, thing, at, side + PI));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_in_the_way_to_a_drain_or_before_the_rungs() {
        let mut count = 0;
        for seed in 0..200 {
            let mut rng = SeededRng::new(seed);
            let first = rng.range(0.0, TAU);
            let legs = [first, first + rng.range(1.5, 4.5)];
            let (rungs, find) = (first + 5.4, first - 1.9);
            let ways = free_ways(&legs, rungs, Some(find), &mut rng);
            count += ways.len();
            for way in ways {
                for (other, least) in [(legs[0], 1.0), (legs[1], 1.0), (rungs, 0.7), (find, 0.6)] {
                    assert!(wrap_angle(other - way).abs() > least);
                }
            }
        }
        assert!(count > 100, "{count}");
    }
}
