//! The camera that films a vehicle from beside its way.
//!
//! It stands still ahead of the vehicle, turns to follow it as it goes by, and moves on to
//! the next place once it has gone too far or something stands between them.

use super::client::CameraRoom;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::DVec3;

/// How far ahead the camera is set up, in seconds of the vehicle's way, and at least and
/// at most, in metres.
const AHEAD_S: f64 = 3.0;
const AHEAD_M: (f64, f64) = (7.0, 90.0);
/// How far beside the way it stands and how high over the ground, in metres: one after the
/// other.
const STANDS: [(f64, f64); 6] = [
    (5.0, 1.1),
    (-7.0, 2.6),
    (9.0, 6.0),
    (-4.5, 0.7),
    (12.0, 3.4),
    (-10.0, 9.0),
];
/// How far away the vehicle may get, in seconds of its way beyond a least distance in
/// metres.
const LEAVES_AFTER_S: f64 = 3.5;
const LEAVES_AT_M: f64 = 30.0;
/// How long one picture lasts at most and how long it lasts at least, in seconds.
const LONGEST_S: f64 = 9.0;
const SHORTEST_S: f64 = 1.2;
/// How long something may stand between before the camera moves on, in seconds.
const HIDDEN_S: f64 = 0.4;
/// The slowest that counts as going somewhere, in metres per second.
const GOES_M_S: f64 = 1.0;
/// How far one frame may take the vehicle, in metres: farther, and it was put elsewhere.
const JUMPS_M: f64 = 60.0;
/// How long the camera takes to believe most of a change of speed, in seconds.
const BELIEVES_S: f64 = 0.3;

/// One place the camera stands.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Shot {
    at: Geodetic,
    age_s: f64,
    hidden_s: f64,
}

/// A camera that films from beside the way.
#[derive(Debug, Clone, PartialEq, Default)]
pub(super) struct Film {
    shot: Option<Shot>,
    /// Where the vehicle was, in Earth-centred metres.
    last: Option<DVec3>,
    /// How it moves, in metres per second.
    velocity: DVec3,
    /// How many places have been tried.
    tried: usize,
}

impl Film {
    /// Forgets the place it stands.
    pub fn stop(&mut self) {
        *self = Self {
            tried: self.tried,
            ..Self::default()
        };
    }

    /// Where the camera is, with the heading and the pitch it looks at, in radians, to
    /// film what is at `focus` and points along `ahead`, a unit vector in the world's
    /// axes. `None` when there is nowhere to stand.
    pub fn view(
        &mut self,
        focus: Geodetic,
        ahead: DVec3,
        room: &CameraRoom<'_>,
    ) -> Option<(Geodetic, f64, f64)> {
        let here = focus.to_ecef();
        let elapsed_s = room.elapsed_s.max(0.0);
        let moved = self.last.map_or(DVec3::ZERO, |last| here - last);
        self.last = Some(here);
        if moved.length() > JUMPS_M {
            self.shot = None;
            self.velocity = DVec3::ZERO;
        } else if elapsed_s > 0.0 {
            let share = 1.0 - (-elapsed_s / BELIEVES_S).exp();
            self.velocity = self.velocity + (moved * (1.0 / elapsed_s) - self.velocity) * share;
        }
        let speed_m_s = self.velocity.length();
        if let Some(shot) = &mut self.shot {
            shot.age_s += elapsed_s;
            let is_hidden = (room.wall_m)(focus, shot.at).is_some();
            shot.hidden_s = if is_hidden {
                shot.hidden_s + elapsed_s
            } else {
                0.0
            };
            let to = shot.at.to_ecef() - here;
            let is_far = to.length() > LEAVES_AT_M + speed_m_s * LEAVES_AFTER_S;
            let is_left = to.dot(self.velocity) < 0.0 && is_far;
            let is_over = shot.age_s > LONGEST_S && speed_m_s > GOES_M_S;
            if shot.age_s > SHORTEST_S && (is_left || is_over || shot.hidden_s > HIDDEN_S) {
                self.shot = None;
            }
        }
        if self.shot.is_none() {
            let toward = if speed_m_s > GOES_M_S {
                self.velocity * (1.0 / speed_m_s)
            } else {
                ahead
            };
            self.shot = self.set_up(focus, toward, speed_m_s, room);
        }
        let shot = self.shot?;
        let frame = LocalFrame::at(shot.at);
        let to = frame.to_local(here);
        let level_m = to.x.hypot(to.z);
        Some((shot.at, to.x.atan2(-to.z), to.y.atan2(level_m)))
    }

    /// Finds a place beside the way of something at `focus` that goes `toward`.
    fn set_up(
        &mut self,
        focus: Geodetic,
        toward: DVec3,
        speed_m_s: f64,
        room: &CameraRoom<'_>,
    ) -> Option<Shot> {
        let frame = LocalFrame::at(focus);
        let toward = frame.direction_to_local(toward);
        let toward = DVec3::new(toward.x, 0.0, toward.z).normalize_or(DVec3::new(0.0, 0.0, -1.0));
        let right = DVec3::new(-toward.z, 0.0, toward.x);
        let ahead_m = (speed_m_s * AHEAD_S).clamp(AHEAD_M.0, AHEAD_M.1);
        (0..STANDS.len()).find_map(|_| {
            let (beside_m, over_m) = STANDS[self.tried % STANDS.len()];
            self.tried += 1;
            let local = toward * ahead_m + right * beside_m;
            let place = Geodetic::from_ecef(frame.to_world(local));
            let ground_m = (room.ground_m)(place.latitude_rad, place.longitude_rad)?;
            // Something in the air is filmed from nearer its own height.
            let low_m = ground_m.max(focus.height_m - ahead_m * 0.5);
            let at = Geodetic::new(place.latitude_rad, place.longitude_rad, low_m + over_m);
            (room.wall_m)(focus, at).is_none().then_some(Shot {
                at,
                age_s: 0.0,
                hidden_s: 0.0,
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NORTH: DVec3 = DVec3::new(0.0, 0.0, -1.0);

    fn room<'a>(
        wall_m: &'a dyn Fn(Geodetic, Geodetic) -> Option<f64>,
        elapsed_s: f64,
    ) -> CameraRoom<'a> {
        CameraRoom {
            ground_m: &|_, _| Some(30.0),
            wall_m,
            elapsed_s,
            looks_past: false,
            low_m: 0.0,
            towed_m: 0.0,
            leans: 0.0,
            is_beneath: false,
        }
    }

    #[test]
    fn it_stands_still_ahead_turns_with_the_car_and_moves_on() {
        let frame = LocalFrame::at(Geodetic::from_degrees(34.01, -118.49, 31.0));
        let north = frame.direction_to_world(NORTH);
        let mut film = Film::default();
        let mut stood: Vec<Geodetic> = Vec::new();
        for step in 0..600 {
            // North at 20 m/s for 20 seconds.
            let car = DVec3::new(0.0, 0.0, -20.0 * f64::from(step) / 30.0);
            let focus = Geodetic::from_ecef(frame.to_world(car));
            let (at, heading_rad, pitch_rad) = film
                .view(focus, north, &room(&|_, _| None, 1.0 / 30.0))
                .unwrap();
            assert!(at.height_m > 30.5);
            // It looks at the car.
            let to = LocalFrame::at(at).to_local(focus.to_ecef());
            let level = pitch_rad.cos();
            let looks = DVec3::new(
                heading_rad.sin() * level,
                pitch_rad.sin(),
                -heading_rad.cos() * level,
            );
            assert!(looks.dot(to.normalize_or(DVec3::Y)) > 0.999);
            if stood.last() != Some(&at) {
                stood.push(at);
            }
        }
        assert!((3..=8).contains(&stood.len()), "{} places", stood.len());
    }

    #[test]
    fn it_keeps_out_of_walls_and_gives_up_where_there_are_only_walls() {
        let place = Geodetic::from_degrees(34.01, -118.49, 31.0);
        let frame = LocalFrame::at(place);
        let north = frame.direction_to_world(NORTH);
        // A wall all along the east side.
        let wall =
            |_: Geodetic, to: Geodetic| (to.longitude_rad > place.longitude_rad).then_some(1.0);
        let mut film = Film::default();
        for _ in 0..4 {
            let (at, ..) = film.view(place, north, &room(&wall, 0.1)).unwrap();
            assert!(at.longitude_rad < place.longitude_rad);
            film.stop();
        }
        let mut film = Film::default();
        assert!(
            film.view(place, north, &room(&|_, _| Some(1.0), 0.1))
                .is_none()
        );
    }
}
