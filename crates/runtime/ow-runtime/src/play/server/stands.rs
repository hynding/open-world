//! Standing on what moves: the roof of a car, a bus or a tram.
//!
//! It is looked which solid body is under somebody's feet, and where that body was. At
//! the next step they go along by as much as the spot they stand on has moved, however
//! the body got there: driven, on rails or turned about.

use super::Around;
use ow_math::{DVec3, Transform};
use ow_port_physics::{BodyId, PhysicsPort};

/// Lower than this above the ground nobody stands on anything, in metres.
const ABOVE_GROUND_M: f64 = 0.15;
/// How far under the feet a body may be, in metres.
const UNDER_FEET_M: f64 = 0.4;
/// How far above the feet the look down begins, in metres.
const FROM_ABOVE_M: f64 = 0.3;
/// What moves farther than this in one tick was put elsewhere, in metres: it does not
/// take anybody with it.
const PUT_ELSEWHERE_M: f64 = 2.0;

/// What somebody stands on that is not the ground.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(super) struct Stands {
    /// The body under their feet, and where it was.
    on: Option<(BodyId, Transform)>,
    /// The tick this was looked at.
    tick: u64,
}

impl Stands {
    /// Whether they were not on their own feet at the tick before `tick`.
    pub(super) fn is_new_at(&self, tick: u64) -> bool {
        self.tick + 1 < tick
    }

    /// How far the spot at `feet`, in Earth-centred metres, has gone with what is
    /// under them since it was looked at, in metres.
    pub(super) fn moved(&self, feet: DVec3, physics: &dyn PhysicsPort) -> DVec3 {
        let Some((body, was)) = self.on else {
            return DVec3::ZERO;
        };
        let Ok(state) = physics.body_state(body) else {
            return DVec3::ZERO;
        };
        let spot = was.rotation.inverse() * (feet - was.translation).as_vec3();
        let is = state.transform;
        let moved = is.translation + (is.rotation * spot).as_dvec3() - feet;
        if moved.length() < PUT_ELSEWHERE_M {
            moved
        } else {
            DVec3::ZERO
        }
    }
}

impl Around<'_> {
    /// What is under somebody's feet, in metres in the frame, at a tick.
    pub(super) fn stands_on(&self, feet: DVec3, on_foot: bool, tick: u64) -> Stands {
        let look = || {
            if !on_foot || !self.physics.capabilities().collisions {
                return None;
            }
            let at = self.geodetic(feet.x, feet.z);
            let ground_m = self.ground.height_m(at.latitude_rad, at.longitude_rad)?;
            if (feet.y - ground_m).abs() < ABOVE_GROUND_M {
                return None;
            }
            let hit = self.physics.raycast(
                self.frame
                    .to_world(feet + DVec3::new(0.0, FROM_ABOVE_M, 0.0)),
                (self.frame.up * -1.0).as_vec3(),
                FROM_ABOVE_M + UNDER_FEET_M,
                self.ignore,
            )?;
            let state = self.physics.body_state(hit.body).ok()?;
            Some((hit.body, state.transform))
        };
        Stands { on: look(), tick }
    }
}
