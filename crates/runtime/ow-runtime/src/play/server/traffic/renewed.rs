//! What works leave behind: a stretch of new asphalt, which is dark at first and pales week by
//! week until nobody can tell it from the rest of the road.
//!
//! Which roads had works in a week follows from its number, so nothing of it has to be kept:
//! whoever comes back to a world finds the same stretches, as old as they are by then.

use super::emergency::LaneKey;
use super::works::{Closure, TAPER_M, nearest_m, on_lane};
use super::{APPEAR_WITHIN_M, Lane};
use crate::play::server::PlayServer;
use crate::{ServerContext, spawn_replicated};
use ow_entity::{Entity, World};
use ow_geo::LocalFrame;
use ow_math::{DQuat, DVec3, Transform, Vec3};
use ow_session::{Appearance, PrimitiveShape};
use std::collections::BTreeMap;

/// The colour of asphalt when it is laid, and of a road that has lain in the sun for years, as
/// linear red, green and blue.
const NEW: [f32; 3] = [0.018, 0.018, 0.02];
const OLD: [f32; 3] = [0.1, 0.098, 0.095];
/// How long each of the pieces is that follow the road, how many there are, and how far the
/// first is from the end of the slanting row of cones, in metres.
const PIECE_M: f64 = 4.0;
const PIECES: u32 = 5;
const BEGINS_M: f64 = 1.0;
/// How far it stays inside the lane, how thick a piece is and how far it stands out of the road,
/// in metres. What is laid while the works go on lies over it.
const INSIDE_M: f64 = 0.45;
const THICK_M: f64 = 0.04;
const UP_M: f64 = 0.01;
/// How near a player none comes or goes while they play, and how far off it is taken away, in
/// metres.
const UNSEEN_BEYOND_M: f64 = 90.0;
const VANISH_BEYOND_M: f64 = APPEAR_WITHIN_M + 60.0;

/// The stretches that have been laid: in which lane and week, where, and what shows them.
#[derive(Default)]
pub(super) struct Renewed {
    laid: BTreeMap<(LaneKey, i64), Stretch>,
}

struct Stretch {
    middle: DVec3,
    pieces: Vec<Entity>,
}

impl Renewed {
    pub(super) fn middles(&self) -> impl Iterator<Item = (DVec3, usize)> + '_ {
        self.laid
            .values()
            .map(|stretch| (stretch.middle, stretch.pieces.len()))
    }
}

/// How pale asphalt is by now that was laid `age` weeks ago and is as old as the rest after
/// `weeks`, 0 for new to 1.
fn pales(age: i64, weeks: f64) -> f32 {
    (age as f64 / weeks.max(1.0)).clamp(0.0, 1.0) as f32
}

/// One piece of it, `gone_m` metres from where the lane starts.
fn piece(lane: &Lane, gone_m: f64, pale: f32) -> Option<(Transform, Appearance)> {
    let (from, way_rad) = on_lane(lane, gone_m, 0.0)?;
    let (to, _) = on_lane(lane, gone_m + PIECE_M, 0.0)?;
    let pitch = ((to.height_m - from.height_m) / PIECE_M).atan();
    let roll = lane.leans_right_rad(lane.gone_m(gone_m + PIECE_M * 0.5), 0.0);
    let frame = LocalFrame::at(from);
    let middle = (from.to_ecef() + to.to_ecef()) * 0.5 + frame.up * (UP_M - THICK_M * 0.5);
    let turn = DQuat::from_rotation_y(-way_rad)
        * DQuat::from_rotation_x(pitch)
        * DQuat::from_rotation_z(-roll);
    let wide_m = (lane.half_wide_m - INSIDE_M) * 2.0;
    let [red, green, blue] = [0, 1, 2].map(|at: usize| NEW[at] + (OLD[at] - NEW[at]) * pale);
    Some((
        Transform::from_translation(middle).with_rotation((frame.orientation() * turn).as_quat()),
        Appearance::Primitive {
            shape: PrimitiveShape::Cuboid,
            // Each reaches a little under the next, so that no gap opens where the road bends.
            size: Vec3::new(wide_m as f32, THICK_M as f32, PIECE_M as f32 + 0.1),
            color: [red, green, blue, 1.0],
        },
    ))
}

impl PlayServer {
    /// Lays the new asphalt that earlier works near the players have left, and takes up what
    /// nobody is near or has grown old.
    pub(super) fn step_renewed(
        &mut self,
        week: i64,
        players: &[DVec3],
        context: &mut ServerContext<'_>,
    ) {
        let rules = self.works.rules;
        let weeks = rules.new_weeks.clamp(0.0, 52.0);
        let is_on = rules.enabled >= 0.5 && weeks >= 1.0 && !self.scenario_brings_its_own();
        let lanes = &self.traffic.lanes;
        self.works.renewed.laid.retain(|(lane, laid), stretch| {
            let near_m = nearest_m(players, stretch.middle);
            let is_old = !is_on || (week - *laid) as f64 > weeks || *laid >= week;
            let stays = near_m < VANISH_BEYOND_M
                && !(is_old && near_m > UNSEEN_BEYOND_M)
                && lanes.contains_key(&lane.0);
            if !stays {
                take_up(stretch, context.world);
            }
            stays
        });
        if !is_on {
            return;
        }
        for age in 1..=weeks as i64 {
            let pale = pales(age, weeks);
            for closure in self.traffic.closures_near(&rules, week - age, players) {
                let key = (closure.lane, week - age);
                let near_m = nearest_m(players, closure.middle);
                let is_seen = self.works.has_begun && near_m < UNSEEN_BEYOND_M;
                let is_known = self.works.renewed.laid.contains_key(&key);
                if is_known || is_seen || Self::is_ceded(&self.ceded, closure.middle) {
                    continue;
                }
                // Where there have been works twice the later ones are seen.
                let is_under = (self.works.renewed.laid)
                    .iter()
                    .any(|((lane, laid), other)| {
                        *lane == closure.lane
                            && *laid > week - age
                            && other.middle.distance(closure.middle)
                                < f64::from(PIECES + 1) * PIECE_M
                    });
                if !is_under {
                    self.lay(key, &closure, pale, context.world);
                }
            }
        }
    }

    fn lay(&mut self, key: (LaneKey, i64), closure: &Closure, pale: f32, world: &mut World) {
        let lanes = &self.traffic.lanes;
        let lane = lanes
            .get(&closure.lane.0)
            .and_then(|list| list.get(closure.lane.1));
        let Some(lane) = lane else { return };
        let from_m = closure.from_m + TAPER_M + BEGINS_M;
        let pieces = (0..PIECES)
            .map(|number| from_m + f64::from(number) * PIECE_M)
            // A hole that has opened since is not covered up.
            .filter(|gone_m| !lane.has_hole_between(*gone_m, gone_m + PIECE_M))
            .filter_map(|gone_m| piece(lane, gone_m, pale))
            .map(|(place, look)| spawn_replicated(world, place, look).0)
            .collect();
        let middle = closure.middle;
        (self.works.renewed.laid).insert(key, Stretch { middle, pieces });
    }
}

fn take_up(stretch: &mut Stretch, world: &mut World) {
    for entity in stretch.pieces.drain(..) {
        world.despawn(entity);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_asphalt_pales_until_it_is_like_the_rest() {
        assert!(pales(1, 10.0) < 0.2);
        assert!(pales(2, 10.0) > pales(1, 10.0));
        assert_eq!(pales(10, 10.0), 1.0);
        assert_eq!(pales(30, 10.0), 1.0);
    }
}
