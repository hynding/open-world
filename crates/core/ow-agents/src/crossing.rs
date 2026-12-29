//! Crossing a road on foot.
use ow_math::hypot;

/// How near a moving car's middle may come to someone crossing for them to
/// set off all the same, in metres: half a car's length and a pace.
const CLEAR_M: f64 = 4.0;
/// The speed below which a car is taken to be standing, in metres per
/// second.
const STANDING_M_S: f64 = 0.3;

/// Something on wheels, seen by someone about to cross.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Oncoming {
    /// Where its middle is, in metres east and north.
    pub at: (f64, f64),
    /// Its velocity, in metres per second east and north.
    pub velocity: (f64, f64),
}

/// Someone at the edge of a road who means to be on the other side of it,
/// or who is on the way there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Crossing {
    /// Where they step off, in metres east and north.
    pub from: (f64, f64),
    /// Where they step up again, in metres east and north.
    pub to: (f64, f64),
    /// How far across they are, in metres.
    pub across_m: f64,
    /// How long they have stood at the edge, in seconds.
    pub waited_s: f64,
    /// True once they have set off.
    pub walking: bool,
}

impl Crossing {
    /// Someone at the edge at `from` who means to go to `to`, both in
    /// metres east and north.
    pub fn new(from: (f64, f64), to: (f64, f64)) -> Self {
        Self {
            from,
            to,
            across_m: 0.0,
            waited_s: 0.0,
            walking: false,
        }
    }

    /// How far it is across, in metres.
    pub fn length_m(&self) -> f64 {
        hypot(self.to.0 - self.from.0, self.to.1 - self.from.1)
    }

    /// The way across as a unit vector east and north.
    fn way(&self) -> (f64, f64) {
        let length = self.length_m().max(1e-9);
        (
            (self.to.0 - self.from.0) / length,
            (self.to.1 - self.from.1) / length,
        )
    }

    /// The compass direction across, in radians clockwise from north.
    pub fn heading_rad(&self) -> f64 {
        let way = self.way();
        way.0.atan2(way.1)
    }

    /// Where they will be `ahead_m` metres farther on, in metres east and
    /// north. Never past the far edge.
    pub fn place(&self, ahead_m: f64) -> (f64, f64) {
        let (way, at) = (self.way(), (self.across_m + ahead_m).min(self.length_m()));
        (self.from.0 + way.0 * at, self.from.1 + way.1 * at)
    }

    /// Whether they could cross at `speed_m_s` metres per second with
    /// nothing in `cars` coming near them, if every car holds its speed
    /// and direction. A car that stands is no hindrance: its driver sees
    /// who is in front of it.
    pub fn is_clear(&self, speed_m_s: f64, cars: &[Oncoming]) -> bool {
        let speed = speed_m_s.max(0.1);
        let (way, takes_s) = (self.way(), self.length_m() / speed);
        !cars.iter().any(|car| {
            if hypot(car.velocity.0, car.velocity.1) < STANDING_M_S {
                return false;
            }
            // The car as seen by the walker: where it is and how it moves.
            let at = (car.at.0 - self.from.0, car.at.1 - self.from.1);
            let by = (
                car.velocity.0 - way.0 * speed,
                car.velocity.1 - way.1 * speed,
            );
            let square = by.0 * by.0 + by.1 * by.1;
            let nearest_s = if square > 1e-9 {
                (-(at.0 * by.0 + at.1 * by.1) / square).clamp(0.0, takes_s)
            } else {
                0.0
            };
            hypot(at.0 + by.0 * nearest_s, at.1 + by.1 * nearest_s) < CLEAR_M
        })
    }

    /// Walks on for `dt` seconds at `speed_m_s` metres per second. Returns
    /// whether they have reached the other side.
    pub fn step(&mut self, dt: f64, speed_m_s: f64) -> bool {
        self.across_m = (self.across_m + speed_m_s.max(0.0) * dt.max(0.0)).min(self.length_m());
        self.across_m >= self.length_m() - 1e-9
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::FRAC_PI_2;

    /// Ten metres to the east.
    fn road() -> Crossing {
        Crossing::new((0.0, 0.0), (10.0, 0.0))
    }

    fn car(at: (f64, f64), velocity: (f64, f64)) -> Oncoming {
        Oncoming { at, velocity }
    }

    #[test]
    fn a_walker_reaches_the_other_side() {
        let mut crossing = road();
        assert!((crossing.heading_rad() - FRAC_PI_2).abs() < 1e-9);
        assert!(!crossing.step(5.0, 1.4));
        assert!((crossing.place(0.0).0 - 7.0).abs() < 1e-9);
        assert_eq!(crossing.place(50.0), (10.0, 0.0));
        assert!(crossing.step(5.0, 1.4));
    }

    #[test]
    fn a_walker_waits_for_a_car_that_would_meet_them_and_no_other() {
        let crossing = road();
        assert!(crossing.is_clear(1.4, &[]));
        // Comes north up the middle and is there when they are.
        assert!(!crossing.is_clear(1.4, &[car((5.0, -43.0), (0.0, 12.0))]));
        // Far off, gone past, or standing.
        assert!(crossing.is_clear(1.4, &[car((5.0, -200.0), (0.0, 12.0))]));
        assert!(crossing.is_clear(1.4, &[car((5.0, 12.0), (0.0, 12.0))]));
        assert!(crossing.is_clear(1.4, &[car((5.0, -5.0), (0.0, 0.0))]));
    }
}
