//! Walls in the way of what moves by its own arithmetic.

use crate::play::server::Around;
use ow_character::{Blocked, heading_vector};
use ow_geo::LocalFrame;
use ow_math::{DQuat, DVec3};
use ow_port_physics::{BodyId, Shape};
use std::collections::HashSet;

/// How far short of something solid a body in the air or a hull stops, in
/// metres, so that it is free to move along it.
const WALL_SKIN_M: f64 = 0.02;
/// A surface that faces up or down more than this, as the Y part of its
/// unit normal, is a floor or a roof: it is landed on and not run into.
const WALL_NORMAL_Y: f64 = 0.7;
/// How far short of something upright a hull stops, in metres: enough for its
/// corners to be clear of it as it turns.
const HULL_SKIN_M: f64 = 0.15;
/// The radius of a hull's corners, in metres.
const HULL_CORNER_M: f64 = 0.25;
/// How much smaller than the hull the box swept for it is on each side, in
/// metres, so that the box lies within the rounded corners.
const HULL_TRIM_M: f64 = 0.1;

/// How a move that meets a wall comes out.
#[derive(Debug, Clone, Copy)]
pub(super) struct Met {
    /// How far it gets, along the wall once it is reached, in metres.
    pub(super) moved: DVec3,
    /// The unit normal of the wall.
    pub(super) normal: DVec3,
}

/// Moves a person's body from `feet` by `motion` past whatever solid is in
/// the way. `None` when nothing upright is.
pub(super) fn against_walls(around: &Around<'_>, feet: DVec3, motion: DVec3) -> Option<Met> {
    slide(feet, motion, WALL_SKIN_M, |from, motion| {
        around.sweep_solid(from, motion)
    })
}

/// The same for an aircraft, which goes on over the light things in `loose` that lie about:
/// what came off it above all.
pub(super) fn against_walls_but(
    around: &Around<'_>,
    feet: DVec3,
    motion: DVec3,
    loose: &HashSet<BodyId>,
) -> Option<Met> {
    slide(feet, motion, WALL_SKIN_M, |from, motion| {
        around
            .sweep_body(from, motion)
            .filter(|(_, body)| !loose.contains(body))
            .map(|(blocked, _)| blocked)
    })
}

/// The wall that `sweep` finds in the way of `motion` from a place, as how
/// far off it is in metres and its unit normal.
fn upright(
    from: DVec3,
    motion: DVec3,
    sweep: impl Fn(DVec3, DVec3) -> Option<Blocked>,
) -> Option<(f64, DVec3)> {
    sweep(from, motion)
        .map(|hit| (hit.distance_m, hit.normal.as_dvec3()))
        .filter(|(distance_m, normal)| {
            *distance_m < motion.length()
                && normal.y.abs() < WALL_NORMAL_Y
                && motion.dot(*normal) < 0.0
        })
}

/// Moves something as far as the first wall `sweep` finds, stopping `skin_m`
/// short of it, and then along it.
fn slide(
    feet: DVec3,
    motion: DVec3,
    skin_m: f64,
    sweep: impl Fn(DVec3, DVec3) -> Option<Blocked>,
) -> Option<Met> {
    let wall = |from: DVec3, motion: DVec3| upright(from, motion, &sweep);
    let up_to = |motion: DVec3, distance_m: f64| {
        motion.normalize_or(DVec3::ZERO) * (distance_m - skin_m).max(0.0)
    };
    let (distance_m, normal) = wall(feet, motion)?;
    let reached = up_to(motion, distance_m);
    let left = motion - reached;
    let along = left - normal * left.dot(normal);
    let slid = match wall(feet + reached, along) {
        Some((distance_m, _)) => up_to(along, distance_m),
        None => along,
    };
    Some(Met {
        moved: reached + slid,
        normal,
    })
}

/// The part of a hull that can run into something, in metres. It is swept as
/// a box, and its corners, which are rounded, are swept when it turns.
#[derive(Debug, Clone, Copy)]
pub(super) struct Hull {
    pub(super) length_m: f64,
    pub(super) width_m: f64,
    pub(super) height_m: f64,
}

impl Hull {
    /// What a hull is turned by to face `heading_rad`.
    pub(super) fn rotation(frame: &LocalFrame, heading_rad: f64) -> DQuat {
        frame.orientation() * DQuat::from_rotation_y(-heading_rad)
    }

    /// Whether something upright is in the way of its corners as it turns
    /// about `middle` from one heading to another.
    pub(super) fn cannot_turn(
        &self,
        around: &Around<'_>,
        middle: DVec3,
        (from_rad, to_rad): (f64, f64),
        carries: Option<BodyId>,
    ) -> bool {
        let corner = Shape::Sphere {
            radius_m: HULL_CORNER_M as f32,
        };
        let (long, wide) = (
            self.length_m * 0.5 - HULL_CORNER_M,
            self.width_m * 0.5 - HULL_CORNER_M,
        );
        let at = |heading_rad: f64, along: f64, aside: f64| {
            let ahead = heading_vector(heading_rad);
            ahead * along + DVec3::new(-ahead.z, 0.0, ahead.x) * aside
        };
        [(long, wide), (long, -wide), (-long, wide), (-long, -wide)]
            .into_iter()
            .any(|(along, aside)| {
                let before = at(from_rad, along, aside);
                let motion = at(to_rad, along, aside) - before;
                upright(middle + before, motion, |from, motion| {
                    around
                        .sweep_shape(&corner, from, around.frame.orientation(), motion)
                        .filter(|(_, body)| carries != Some(*body))
                        .map(|(blocked, _)| blocked)
                })
                .is_some()
            })
    }

    /// Moves it level from `middle` by `motion`, past whatever upright is in
    /// the way but what it `carries`. `None` when nothing is.
    pub(super) fn against_walls(
        &self,
        around: &Around<'_>,
        middle: DVec3,
        heading_rad: f64,
        motion: DVec3,
        carries: Option<BodyId>,
    ) -> Option<Met> {
        let half = |size_m: f64, trim_m: f64| (size_m * 0.5 - trim_m).max(0.05) as f32;
        let shape = Shape::Cuboid {
            half_extents_m: ow_math::Vec3::new(
                half(self.width_m, HULL_TRIM_M),
                half(self.height_m, 0.0),
                half(self.length_m, HULL_TRIM_M),
            ),
        };
        let rotation = Self::rotation(&around.frame, heading_rad);
        slide(middle, motion, HULL_SKIN_M, |from, motion| {
            around
                .sweep_shape(&shape, from, rotation, motion)
                .filter(|(_, body)| carries != Some(*body))
                .map(|(blocked, _)| blocked)
        })
    }
}
