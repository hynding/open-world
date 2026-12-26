//! Escalators under those who walk.

use super::Around;
use ow_built::Escalator;
use ow_math::DVec3;

/// How far above or below the slope feet may be to stand on it, in metres: about a step.
pub(super) const STEP_M: f64 = 0.35;

/// The escalator over or under a place in the frame of `around`, and how far above the
/// place its slope is, in metres.
pub(super) fn under<'a>(around: &Around<'a>, at: DVec3) -> Option<(&'a Escalator, f64)> {
    let (escalators, _) = around.escalators;
    if escalators.is_empty() {
        return None;
    }
    let here = around.frame.to_world(at);
    escalators
        .iter()
        .find_map(|escalator| Some((escalator, escalator.over_m(here)?)))
}
