//! The surf: breakers running in to a beach, and riding them.
//!
//! The open sea of [`Ocean`](crate::Ocean) is one thing and the surf
//! zone another. Here a breaker is a straight crest that travels
//! toward one compass direction at one speed, one every period, the
//! same on every machine. How tall its face stands depends on the
//! depth of water under it: nothing far out, tallest where it breaks,
//! and dying away up the beach. A surfer who is paddling its way when
//! a crest reaches them is picked up and carried with it, and can trim
//! along the face to either side, until the water is too shallow or
//! they come off.
//!
//! Places are in metres east and north on the sea's flat map.

use ow_rules::rule_struct;

/// A breaker breaks in water this many times as deep as its face is
/// tall.
const BREAK_DEPTH_PER_HEIGHT: f64 = 1.28;

rule_struct! {
    /// The surf and how it is ridden.
    pub struct SurfRules under "surf" {
        /// 1 has breakers run in and lets them be ridden; 0 leaves the
        /// sea without surf.
        enabled: 1.0,
        /// The compass direction the breakers travel toward, in degrees
        /// clockwise from north. The default runs onto the beaches of
        /// Santa Monica Bay, which face south-west.
        toward_deg: 40.0,
        /// The time between one breaker and the next, in seconds.
        period_s: 12.0,
        /// How fast a breaker travels, in metres per second.
        speed_m_s: 5.0,
        /// How tall the face of a breaker stands where it breaks, in
        /// metres.
        height_m: 1.2,
        /// The deepest water a breaker can be caught in, in metres.
        catch_depth_m: 3.0,
        /// The shallowest water a ride goes on in, in metres.
        end_depth_m: 0.5,
        /// How near a crest a surfer must be to catch it, in metres.
        catch_within_m: 3.0,
        /// How far from the breaker's own direction a surfer may be
        /// paddling and still catch it, in degrees.
        catch_within_deg: 50.0,
        /// How fast a surfer trims along the face, in metres per second.
        trim_m_s: 4.0,
        /// How much faster someone with a board paddles than they
        /// swim, as a multiple.
        paddle_times: 1.6,
    }
}

impl SurfRules {
    /// The direction the breakers travel, as a unit vector east and north.
    pub fn toward(&self) -> (f64, f64) {
        let (sin, cos) = self.toward_deg.to_radians().sin_cos();
        (sin, cos)
    }

    /// The distance from one crest to the next, in metres.
    pub fn spacing_m(&self) -> f64 {
        (self.speed_m_s.max(0.1) * self.period_s.max(0.1)).max(1.0)
    }

    /// How far along the breakers' direction of travel a place is, and
    /// how far to the right of it, in metres.
    pub fn along_across_m(&self, east_m: f64, north_m: f64) -> (f64, f64) {
        let (sin, cos) = self.toward();
        (east_m * sin + north_m * cos, east_m * cos - north_m * sin)
    }

    /// The place a distance along and across is, in metres east and north.
    pub fn place_m(&self, along_m: f64, across_m: f64) -> (f64, f64) {
        let (sin, cos) = self.toward();
        (
            along_m * sin + across_m * cos,
            along_m * cos - across_m * sin,
        )
    }

    /// The number of the crest nearest a distance along at a time.
    /// Crests are numbered in the order they arrive.
    pub fn nearest_crest(&self, along_m: f64, seconds: f64) -> i64 {
        ((self.speed_m_s.max(0.1) * seconds - along_m) / self.spacing_m()).round() as i64
    }

    /// How far along a numbered crest is at a time, in metres.
    pub fn crest_along_m(&self, number: i64, seconds: f64) -> f64 {
        self.speed_m_s.max(0.1) * seconds - number as f64 * self.spacing_m()
    }

    /// How tall the face of a breaker stands over water of a depth, in
    /// metres: nothing in water deeper than can be caught in, tallest
    /// where it breaks, nothing on dry sand.
    pub fn face_m(&self, depth_m: f64) -> f64 {
        if self.enabled < 0.5 || depth_m.is_nan() || depth_m <= 0.0 {
            return 0.0;
        }
        let tallest = self.height_m.max(0.0);
        let breaks_at = (tallest * BREAK_DEPTH_PER_HEIGHT).max(0.05);
        let far_out = self.catch_depth_m.max(breaks_at) * 1.5;
        if depth_m >= far_out {
            0.0
        } else if depth_m >= breaks_at {
            tallest * (far_out - depth_m) / (far_out - breaks_at).max(1e-6)
        } else {
            tallest * depth_m / breaks_at
        }
    }

    /// How far a breaker lifts what floats over it, in metres, and how steeply the water
    /// rises there, in metres a metre along the way the breakers go. The place is so far
    /// along that way, in metres, over water of a depth in metres, and the crest reaches
    /// `half_thick_m` metres to either side.
    pub fn lifts(&self, along_m: f64, depth_m: f64, half_thick_m: f64, seconds: f64) -> (f64, f64) {
        let crest_m = self.crest_along_m(self.nearest_crest(along_m, seconds), seconds);
        let off = (along_m - crest_m) / half_thick_m.max(0.1);
        if off.abs() >= 1.0 {
            return (0.0, 0.0);
        }
        let (face_m, turn) = (self.face_m(depth_m), off * std::f64::consts::PI);
        (
            face_m * (0.5 + 0.5 * turn.cos()),
            -face_m * 0.5 * turn.sin() * std::f64::consts::PI / half_thick_m.max(0.1),
        )
    }

    /// How much of a breaker over water of a depth in metres has turned to
    /// white water: none until it breaks, and all of it in half the depth it
    /// broke in.
    pub fn white_share(&self, depth_m: f64) -> f64 {
        let breaks_at = (self.height_m.max(0.0) * BREAK_DEPTH_PER_HEIGHT).max(0.05);
        ((breaks_at - depth_m) / (breaks_at * 0.5)).clamp(0.0, 1.0)
    }

    /// The crest a surfer at a place catches at a time, if they do:
    /// one is within reach, the water is neither too deep nor too
    /// shallow, and they are paddling `heading_rad` (clockwise from
    /// north) with it.
    pub fn catches(
        &self,
        east_m: f64,
        north_m: f64,
        depth_m: f64,
        heading_rad: f64,
        seconds: f64,
    ) -> Option<Ride> {
        if self.enabled < 0.5
            || depth_m.is_nan()
            || depth_m > self.catch_depth_m
            || depth_m <= self.end_depth_m
        {
            return None;
        }
        let off = (heading_rad - self.toward_deg.to_radians()).cos();
        if off < self.catch_within_deg.clamp(0.0, 90.0).to_radians().cos() {
            return None;
        }
        let (along_m, across_m) = self.along_across_m(east_m, north_m);
        let number = self.nearest_crest(along_m, seconds);
        let apart = (self.crest_along_m(number, seconds) - along_m).abs();
        (apart <= self.catch_within_m.max(0.0)).then_some(Ride {
            number,
            across_m,
            ridden_m: 0.0,
        })
    }
}

/// A ride on one breaker.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ride {
    /// The number of the crest being ridden.
    pub number: i64,
    /// How far to the right of the breakers' line of travel the surfer
    /// is, in metres.
    pub across_m: f64,
    /// How far the ride has gone over the water, in metres.
    pub ridden_m: f64,
}

impl Ride {
    /// Carries the surfer for `dt` seconds to the time `seconds`,
    /// trimming right (positive `steer`, to 1) or left along the face.
    /// Returns where they now are, in metres east and north, and the
    /// compass direction they are travelling in radians.
    pub fn step(
        &mut self,
        dt: f64,
        steer: f64,
        seconds: f64,
        rules: &SurfRules,
    ) -> ((f64, f64), f64) {
        let dt = if dt.is_finite() { dt.max(0.0) } else { 0.0 };
        let steer = if steer.is_finite() {
            steer.clamp(-1.0, 1.0)
        } else {
            0.0
        };
        let aside_m_s = steer * rules.trim_m_s.max(0.0);
        self.across_m += aside_m_s * dt;
        self.ridden_m += rules.speed_m_s.max(0.1).hypot(aside_m_s) * dt;
        let along_m = rules.crest_along_m(self.number, seconds);
        let heading_rad = rules.toward_deg.to_radians() + aside_m_s.atan2(rules.speed_m_s.max(0.1));
        (rules.place_m(along_m, self.across_m), heading_rad)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_breaker_lifts_what_floats_and_lets_it_down_again() {
        let rules = SurfRules::default();
        let at = |along_m: f64| rules.lifts(along_m, 1.5, 5.0, 0.0);
        let (top_m, level) = at(0.0);
        assert!((top_m - rules.face_m(1.5)).abs() < 1e-9 && level.abs() < 1e-9);
        // Down ahead of the crest, up behind it, and level water beyond.
        assert!(at(2.5).0 < top_m && at(2.5).1 < 0.0 && at(-2.5).1 > 0.0);
        assert_eq!(at(6.0), (0.0, 0.0));
        let steep = (at(2.501).0 - at(2.499).0) / 0.002;
        assert!((steep - at(2.5).1).abs() < 1e-3);
    }

    #[test]
    fn breakers_arrive_one_a_period_and_travel_at_their_speed() {
        let rules = SurfRules {
            toward_deg: 0.0,
            ..SurfRules::default()
        };
        assert!((rules.spacing_m() - 60.0).abs() < 1e-9);
        // The crest nearest the map's zero at time zero is number 0,
        // and it is there.
        assert_eq!(rules.nearest_crest(0.0, 0.0), 0);
        assert!(rules.crest_along_m(0, 0.0).abs() < 1e-9);
        // Two seconds on it is 10 m further north; a period on, the
        // next crest is where it was.
        assert!((rules.crest_along_m(0, 2.0) - 10.0).abs() < 1e-9);
        assert_eq!(rules.nearest_crest(0.0, 12.0), 1);
        assert!(rules.crest_along_m(1, 12.0).abs() < 1e-9);
        // Along and across turn with the direction of travel.
        let east = SurfRules {
            toward_deg: 90.0,
            ..rules
        };
        let (along, across) = east.along_across_m(7.0, 3.0);
        assert!((along - 7.0).abs() < 1e-9 && (across + 3.0).abs() < 1e-9);
        let (e, n) = east.place_m(along, across);
        assert!((e - 7.0).abs() < 1e-9 && (n - 3.0).abs() < 1e-9);
    }

    #[test]
    fn the_face_is_tallest_where_the_wave_breaks() {
        let rules = SurfRules::default();
        let breaks_at = rules.height_m * BREAK_DEPTH_PER_HEIGHT;
        assert!((rules.face_m(breaks_at) - rules.height_m).abs() < 1e-9);
        assert!(rules.face_m(breaks_at * 0.5) < rules.height_m);
        assert!(rules.face_m(rules.catch_depth_m) < rules.height_m);
        assert!(rules.face_m(rules.catch_depth_m) > 0.0);
        assert_eq!(rules.face_m(20.0), 0.0);
        assert_eq!(rules.face_m(0.0), 0.0);
        assert_eq!(rules.face_m(-1.0), 0.0);
        assert_eq!(rules.white_share(breaks_at), 0.0);
        assert!((rules.white_share(breaks_at * 0.75) - 0.5).abs() < 1e-9);
        assert_eq!(rules.white_share(0.1), 1.0);
        let off = SurfRules {
            enabled: 0.0,
            ..rules
        };
        assert_eq!(off.face_m(breaks_at), 0.0);
    }

    #[test]
    fn a_wave_is_caught_only_near_its_crest_going_its_way_in_the_right_water() {
        let rules = SurfRules {
            toward_deg: 0.0,
            ..SurfRules::default()
        };
        // Crest 0 is at north 10 at two seconds.
        assert!(rules.catches(4.0, 9.0, 2.0, 0.0, 2.0).is_some());
        assert!(rules.catches(4.0, 9.0, 2.0, 0.6, 2.0).is_some());
        assert!(
            rules.catches(4.0, 20.0, 2.0, 0.0, 2.0).is_none(),
            "too far from the crest"
        );
        assert!(
            rules.catches(4.0, 9.0, 2.0, 1.6, 2.0).is_none(),
            "paddling across it"
        );
        assert!(
            rules.catches(4.0, 9.0, 2.0, 3.1, 2.0).is_none(),
            "paddling out to sea"
        );
        assert!(rules.catches(4.0, 9.0, 8.0, 0.0, 2.0).is_none(), "too deep");
        assert!(
            rules.catches(4.0, 9.0, 0.3, 0.0, 2.0).is_none(),
            "too shallow"
        );
        let off = SurfRules {
            enabled: 0.0,
            ..rules
        };
        assert!(off.catches(4.0, 9.0, 2.0, 0.0, 2.0).is_none());
    }

    #[test]
    fn a_ride_stays_on_its_crest_and_trims_along_the_face() {
        let rules = SurfRules {
            toward_deg: 0.0,
            ..SurfRules::default()
        };
        let mut ride = rules.catches(4.0, 9.0, 2.0, 0.0, 2.0).unwrap();
        let mut seconds = 2.0;
        let mut last = ((0.0, 0.0), 0.0);
        for _ in 0..30 {
            seconds += 0.1;
            last = ride.step(0.1, 1.0, seconds, &rules);
        }
        let ((east, north), heading) = last;
        // Three seconds: 15 m north with the crest and 12 m east along it.
        assert!((north - 25.0).abs() < 1e-6, "north {north}");
        assert!((east - 16.0).abs() < 1e-6, "east {east}");
        assert!(heading > 0.5 && heading < 0.8, "heading {heading}");
        assert!((ride.ridden_m - 3.0 * 5.0_f64.hypot(4.0)).abs() < 1e-6);
    }
}
