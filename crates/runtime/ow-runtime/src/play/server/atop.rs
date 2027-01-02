//! Landing on somebody's head: nobody stays there.
//!
//! People are solid, so whoever is thrown or falls onto somebody comes down on their head. They
//! slide off it to the side they are on already.

use ow_geo::LocalFrame;
use ow_math::DVec3;

/// How near over each other two people are for one to stand on the other, in metres.
const OVER_WITHIN_M: f64 = 0.75;
/// How far over somebody's feet the feet of whoever stands on them are, in shares of the height
/// of a person: from and to.
const OVER_SHARES: (f64, f64) = (0.6, 1.25);
/// How fast they slide off, in metres per second.
const SLIDES_M_S: f64 = 1.8;
/// Nearer than this to the middle of them it is not to be told to which side, in metres.
const RIGHT_OVER_M: f64 = 0.02;

/// How whoever is at the origin of `frame` with their feet `feet_m` above it slides, in metres
/// per second in the frame, if one of `others`, in Earth-centred metres, is under them.
/// `height_m` is how tall people are, and `facing_rad` the way they face.
pub(super) fn slides_off(
    (frame, feet_m): (&LocalFrame, f64),
    others: impl Iterator<Item = DVec3>,
    height_m: f64,
    facing_rad: f64,
) -> Option<DVec3> {
    // No farther off than the corner of what is looked at below, and a little more.
    let reach_m = feet_m.abs() + height_m * OVER_SHARES.1 + OVER_WITHIN_M + 0.1;
    let near = others.filter(|at| (*at - frame.origin).length_squared() < reach_m * reach_m);
    let under = near.map(|at| frame.to_local(at)).find(|at| {
        let over_m = feet_m - at.y;
        over_m > height_m * OVER_SHARES.0
            && over_m < height_m * OVER_SHARES.1
            && at.x.hypot(at.z) < OVER_WITHIN_M
    })?;
    let aside = DVec3::new(-under.x, 0.0, -under.z);
    let way = if aside.length() > RIGHT_OVER_M {
        aside / aside.length()
    } else {
        // Backwards, where they came from.
        ow_character::heading_vector(facing_rad) * -1.0
    };
    Some(way * SLIDES_M_S)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_geo::Geodetic;

    #[test]
    fn whoever_is_on_a_head_slides_to_the_side_they_are_on() {
        let frame = LocalFrame::at(Geodetic::from_degrees(34.0, -118.5, 0.0));
        let slides = |x: f64, y: f64, z: f64| {
            let other = frame.to_world(DVec3::new(x, y, z));
            slides_off((&frame, 11.8), std::iter::once(other), 1.8, 0.0)
        };
        let off = slides(0.3, 10.0, 0.0).unwrap();
        assert!(off.x < -1.0 && off.z.abs() < 1e-6, "{off:?}");
        // Right over them it is backwards: south for whoever faces north.
        assert!(slides(0.0, 10.0, 0.0).unwrap().z > 1.0);
        // Beside them, on the same ground, and on a roof they are under.
        assert!(slides(1.0, 10.0, 0.0).is_none());
        assert!(slides(0.3, 11.8, 0.0).is_none());
        assert!(slides(0.3, 8.0, 0.0).is_none());
    }
}
