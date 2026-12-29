//! Moving a camera as a hand moves a globe.

use crate::pose::{CameraPose, MAX_PITCH_RAD, local_way, meet};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, wrap_angle};

/// The flattest a camera looks at what it circles, in radians. Flatter than this
/// what it circles is lost behind what stands before it.
pub const PIVOT_LOWEST_RAD: f64 = -0.035;
/// How often the camera is moved nearer to where the ground held lies under the
/// pointer. Each time leaves a small part of what was left.
const PULLS: u32 = 12;
/// How near is near enough, in radians of latitude and longitude: a millimetre.
const PULLED_WITHIN_RAD: f64 = 2.0e-10;
/// How near a pole a camera is brought by dragging, in radians from the equator.
const MOST_LATITUDE_RAD: f64 = 1.55;
/// The most the globe is turned by one pull, in radians. The ground near the edge
/// of the globe runs away under a pointer.
const MOST_PULL_RAD: f64 = 0.35;

/// The camera at `pose` moved over the ground until the place `held` lies on the
/// line along the unit vector `way`, which goes from the camera through the
/// pointer. It keeps its height and goes on looking the same way by the compass,
/// so north stays where it is on the screen. `way` is Earth-centred and is what
/// the pointer shows from `pose`. `None` where the line passes the Earth by.
pub fn dragged(pose: &CameraPose, held: Geodetic, way: DVec3) -> Option<CameraPose> {
    let frame = LocalFrame::at(pose.position);
    let way = frame.direction_to_local(way);
    let mut moved = *pose;
    let mut left_before = f64::INFINITY;
    for _ in 0..PULLS {
        let frame = LocalFrame::at(moved.position);
        let under = meet(
            moved.position.to_ecef(),
            frame.direction_to_world(way),
            held.height_m,
        );
        let Some(under) = under.map(Geodetic::from_ecef) else {
            // The first line has to meet the ground; a later one that does not
            // was pulled too far, and the camera stays where it was before.
            return (left_before.is_finite()).then_some(moved);
        };
        let north = held.latitude_rad - under.latitude_rad;
        let east = wrap_angle(held.longitude_rad - under.longitude_rad);
        let left = north.abs().max(east.abs());
        if left < PULLED_WITHIN_RAD {
            break;
        }
        let share = (MOST_PULL_RAD / left).min(1.0);
        left_before = left;
        moved.position = Geodetic::new(
            (moved.position.latitude_rad + north * share)
                .clamp(-MOST_LATITUDE_RAD, MOST_LATITUDE_RAD),
            wrap_angle(moved.position.longitude_rad + east * share),
            moved.position.height_m,
        );
    }
    Some(moved)
}

/// The camera at `pose` brought to `share` of its height over `held`, a place on
/// the ground that stays under the pointer: `way` is the unit vector from the
/// camera through it. The camera goes no lower than `lowest_m` and no higher than
/// `highest_m`, in metres above the ellipsoid.
pub fn zoomed(
    pose: &CameraPose,
    held: Geodetic,
    way: DVec3,
    share: f64,
    (lowest_m, highest_m): (f64, f64),
) -> CameraPose {
    let above_m = pose.position.height_m - held.height_m;
    let height_m = (held.height_m + above_m * share).clamp(lowest_m, highest_m.max(lowest_m));
    let nearer = CameraPose {
        position: Geodetic::new(
            pose.position.latitude_rad,
            pose.position.longitude_rad,
            height_m,
        ),
        ..*pose
    };
    // The frame at the new height is the same, so the pointer shows the same way.
    dragged(&nearer, held, way).unwrap_or(nearer)
}

/// The camera at `pose` led round `pivot`, a place on the ground it looks at, by
/// `turn_rad` clockwise by the compass and tilted up by `tilt_rad`. It stays as
/// far from the place and goes on looking straight at it.
pub fn orbited(pose: &CameraPose, pivot: Geodetic, turn_rad: f64, tilt_rad: f64) -> CameraPose {
    let middle = pivot.to_ecef();
    let away_m = pose.position.to_ecef().distance(middle);
    let around = LocalFrame::at(pivot);
    // How it looks is told in the frame of the place, which is turned against
    // that of a camera far away.
    let looks = around.direction_to_local(pose.forward());
    let pitch = looks.y.clamp(-1.0, 1.0).asin();
    // Straight down has no compass direction of its own.
    let heading = if looks.x.hypot(looks.z) > 0.03 {
        looks.x.atan2(-looks.z)
    } else {
        pose.heading_rad
    };
    let looks = local_way(
        heading + turn_rad,
        (pitch + tilt_rad).clamp(-MAX_PITCH_RAD, PIVOT_LOWEST_RAD),
    );
    let forward = around.direction_to_world(looks);
    let position = Geodetic::from_ecef(middle - forward * away_m);
    let seen = LocalFrame::at(position).direction_to_local(forward);
    let level = seen.x.hypot(seen.z);
    CameraPose {
        position,
        heading_rad: if level > 0.01 {
            wrap_angle(seen.x.atan2(-seen.z))
        } else {
            wrap_angle(pose.heading_rad + turn_rad)
        },
        pitch_rad: seen
            .y
            .clamp(-1.0, 1.0)
            .asin()
            .clamp(-MAX_PITCH_RAD, MAX_PITCH_RAD),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ground_at;
    use ow_geo::great_circle_distance_m;

    /// A line from a camera a little to the right of and below what it looks at.
    fn aside(pose: &CameraPose) -> DVec3 {
        let forward = pose.forward();
        let up = LocalFrame::at(pose.position).up;
        let right = forward.cross(up).try_normalize().unwrap();
        (forward + right * 0.2 - right.cross(forward) * 0.15)
            .try_normalize()
            .unwrap()
    }

    fn seen(pose: &CameraPose) -> Geodetic {
        ground_at(pose.position.to_ecef(), aside(pose), &|_, _| None).unwrap()
    }

    #[test]
    fn ground_that_is_held_follows_the_pointer_from_a_roof_to_space() {
        for (height_m, pitch_deg, off_deg) in [
            (300.0, -40.0, 0.002),
            (9_000.0, -25.0, 0.1),
            (600_000.0, -70.0, 2.0),
            (12_000_000.0, -89.0, 25.0),
        ] {
            let pose = CameraPose::from_degrees(34.0, -118.5, height_m, 30.0, pitch_deg);
            let at = seen(&pose);
            let held = Geodetic::from_degrees(
                at.latitude_deg() - off_deg,
                at.longitude_deg() + off_deg,
                0.0,
            );
            let moved = dragged(&pose, held, aside(&pose)).unwrap();
            let off_m = great_circle_distance_m(seen(&moved), held);
            assert!(off_m < height_m * 1e-3, "{height_m}: {off_m} m off");
            assert_eq!(moved.heading_rad, pose.heading_rad);
            assert_eq!(moved.position.height_m, height_m);
        }
    }

    #[test]
    fn a_pointer_in_the_sky_holds_nothing() {
        let pose = CameraPose::from_degrees(34.0, -118.5, 300.0, 0.0, 20.0);
        let held = Geodetic::from_degrees(34.0, -118.4, 0.0);
        assert!(dragged(&pose, held, pose.forward()).is_none());
    }

    #[test]
    fn coming_nearer_keeps_what_is_under_the_pointer_there() {
        let pose = CameraPose::from_degrees(10.0, 179.9, 4_000_000.0, 0.0, -89.0);
        let held = seen(&pose);
        let nearer = zoomed(&pose, held, aside(&pose), 0.5, (2.0, 4.0e7));
        assert!((nearer.position.height_m - 2_000_000.0).abs() < 1.0);
        assert!(great_circle_distance_m(seen(&nearer), held) < 1_000.0);
        // And it stops above the ground.
        let down = zoomed(&pose, held, aside(&pose), 0.0, (2.0, 4.0e7));
        assert_eq!(down.position.height_m, 2.0);
    }

    #[test]
    fn a_camera_led_round_a_place_goes_on_looking_at_it_from_as_far() {
        for height_m in [500.0, 80_000.0, 9_000_000.0] {
            let pose = CameraPose::from_degrees(34.0, -118.5, height_m, 0.0, -60.0);
            let Some(pivot) = ground_at(pose.position.to_ecef(), pose.forward(), &|_, _| None)
            else {
                continue;
            };
            let away_m = pose.position.to_ecef().distance(pivot.to_ecef());
            let led = orbited(&pose, pivot, 1.0, 0.3);
            let led_away_m = led.position.to_ecef().distance(pivot.to_ecef());
            assert!((led_away_m - away_m).abs() < away_m * 1e-9);
            let looks_at = ground_at(led.position.to_ecef(), led.forward(), &|_, _| None).unwrap();
            assert!(great_circle_distance_m(looks_at, pivot) < away_m * 1e-3);
            // Back again is where it was.
            let back = orbited(&led, pivot, -1.0, -0.3);
            assert!(great_circle_distance_m(back.position, pose.position) < away_m * 1e-6);
        }
    }

    #[test]
    fn it_never_goes_under_the_level_of_what_it_circles() {
        let pose = CameraPose::from_degrees(34.0, -118.5, 500.0, 0.0, -20.0);
        let pivot = ground_at(pose.position.to_ecef(), pose.forward(), &|_, _| None).unwrap();
        let low = orbited(&pose, pivot, 0.0, 2.0);
        assert!(low.position.height_m > 0.0 && low.pitch_rad < 0.0);
        let steep = orbited(&pose, pivot, 0.0, -5.0);
        assert!(steep.pitch_rad < -1.5);
    }
}
