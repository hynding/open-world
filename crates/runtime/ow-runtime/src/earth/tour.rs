//! A scripted camera path, for demonstrations and for repeatable captures.

use crate::earth::CameraPose;
use ow_geo::Geodetic;
use ow_math::{smoothstep, wrap_angle};

/// The lowest height a tour keeps the camera at, in metres, so that heights
/// can be blended by ratio.
const MIN_TOUR_HEIGHT_M: f64 = 1.0;

/// One place a tour passes through.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TourStop {
    /// When the camera is exactly here, in seconds from the start of the tour.
    pub at_seconds: f64,
    /// Where the camera is and which way it looks.
    pub pose: CameraPose,
}

/// A camera path through a list of stops. Between stops the camera eases
/// from one pose to the next; heights are blended by ratio, so a descent
/// from orbit slows as the ground comes close.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Tour {
    stops: Vec<TourStop>,
}

impl Tour {
    /// A tour through `stops`, which are put in time order.
    pub fn new(mut stops: Vec<TourStop>) -> Self {
        stops.retain(|stop| stop.at_seconds.is_finite());
        stops.sort_by(|a, b| a.at_seconds.total_cmp(&b.at_seconds));
        Self { stops }
    }

    /// True when the tour has no stops.
    pub fn is_empty(&self) -> bool {
        self.stops.is_empty()
    }

    /// The time of the last stop, in seconds.
    pub fn duration_seconds(&self) -> f64 {
        self.stops.last().map_or(0.0, |stop| stop.at_seconds)
    }

    /// The pose at `seconds` from the start. Before the first stop and after
    /// the last the camera rests at that stop. `None` for an empty tour.
    pub fn pose_at(&self, seconds: f64) -> Option<CameraPose> {
        let first = self.stops.first()?;
        if seconds <= first.at_seconds {
            return Some(first.pose);
        }
        for pair in self.stops.windows(2) {
            let [from, to] = pair else { continue };
            if seconds <= to.at_seconds {
                let t = smoothstep(from.at_seconds, to.at_seconds, seconds);
                return Some(blend(&from.pose, &to.pose, t));
            }
        }
        self.stops.last().map(|stop| stop.pose)
    }
}

/// The pose a fraction `t` of the way from `a` to `b`.
fn blend(a: &CameraPose, b: &CameraPose, t: f64) -> CameraPose {
    let turn = |from: f64, to: f64| from + wrap_angle(to - from) * t;
    let low = a.position.height_m.max(MIN_TOUR_HEIGHT_M);
    let high = b.position.height_m.max(MIN_TOUR_HEIGHT_M);
    CameraPose {
        position: Geodetic::new(
            a.position.latitude_rad + (b.position.latitude_rad - a.position.latitude_rad) * t,
            turn(a.position.longitude_rad, b.position.longitude_rad),
            low * (high / low).powf(t),
        ),
        heading_rad: turn(a.heading_rad, b.heading_rad),
        pitch_rad: a.pitch_rad + (b.pitch_rad - a.pitch_rad) * t,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stop(at_seconds: f64, longitude_deg: f64, height_m: f64, heading_deg: f64) -> TourStop {
        TourStop {
            at_seconds,
            pose: CameraPose {
                position: Geodetic::from_degrees(34.0, longitude_deg, height_m),
                heading_rad: heading_deg.to_radians(),
                pitch_rad: -0.5,
            },
        }
    }

    #[test]
    fn the_camera_rests_at_the_ends_and_eases_between() {
        let tour = Tour::new(vec![
            stop(10.0, -118.0, 100.0, 0.0),
            stop(0.0, -120.0, 1_000_000.0, 0.0),
        ]);
        assert_eq!(tour.duration_seconds(), 10.0);
        let start = tour.pose_at(-5.0).unwrap();
        assert!((start.position.longitude_deg() + 120.0).abs() < 1e-9);
        let end = tour.pose_at(99.0).unwrap();
        assert!((end.position.height_m - 100.0).abs() < 1e-9);
        let middle = tour.pose_at(5.0).unwrap();
        assert!((middle.position.longitude_deg() + 119.0).abs() < 1e-9);
        // Heights blend by ratio: half way between a million and a hundred.
        assert!((middle.position.height_m - 10_000.0).abs() < 1e-6);
    }

    #[test]
    fn headings_and_longitudes_turn_the_short_way() {
        let tour = Tour::new(vec![
            stop(0.0, 179.0, 500.0, 350.0),
            stop(2.0, -179.0, 500.0, 10.0),
        ]);
        let middle = tour.pose_at(1.0).unwrap();
        assert!((wrap_angle(middle.heading_rad)).abs() < 1e-9);
        assert!((middle.position.longitude_deg().abs() - 180.0).abs() < 1e-9);
    }

    #[test]
    fn an_empty_tour_has_no_pose() {
        assert!(Tour::default().is_empty());
        assert_eq!(Tour::default().pose_at(1.0), None);
    }
}
