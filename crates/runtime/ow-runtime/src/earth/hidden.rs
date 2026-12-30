//! Which names of places are hidden by walls from somebody in a street.
//!
//! Looking along a street through every building near it takes time, so what was found is
//! kept for a few frames, and the names are looked at again in turns.

use ow_built::LabelKind;
use ow_geo::Geodetic;
use std::collections::BTreeMap;

/// How many frames what was found of a name holds, and over how many more the names take
/// turns.
const HOLDS_FRAMES: u64 = 10;
const TURNS: u64 = 8;
/// How many frames later a name that is not asked for any more is forgotten.
const FORGOTTEN_FRAMES: u64 = 600;
/// The parts of a degree that places are told apart by.
const PER_DEGREE: f64 = 100_000.0;
/// How far short of a place a wall may be met without hiding its name, in metres: a landmark
/// is often in the middle of its own building, a street lies between walls, and the sign of
/// a shop hangs right on one.
const LANDMARK_M: f64 = 90.0;
const STREET_M: f64 = 12.0;
const SIGN_M: f64 = 2.5;

/// How far short of a name's place a wall may be met that does not hide it, in metres.
pub(super) fn may_be_short_m(kind: Option<LabelKind>) -> f64 {
    match kind {
        Some(LabelKind::Road) => STREET_M,
        Some(_) => LANDMARK_M,
        None => SIGN_M,
    }
}

/// What was found of each name.
#[derive(Debug, Default)]
pub(super) struct Hidden {
    frame: u64,
    found: BTreeMap<(i64, i64), (bool, u64)>,
}

impl Hidden {
    /// Begins another frame.
    pub(super) fn next_frame(&mut self) {
        self.frame += 1;
        if self.frame.is_multiple_of(FORGOTTEN_FRAMES) {
            let since = self.frame - FORGOTTEN_FRAMES;
            self.found.retain(|_, (_, looked)| *looked > since);
        }
    }

    /// Whether a name at a place is seen from an eye. `wall_m` says how far from one place
    /// towards another the first wall is, in metres.
    pub(super) fn sees(
        &mut self,
        (eye, at): (Geodetic, Geodetic),
        short_m: f64,
        wall_m: &dyn Fn(Geodetic, Geodetic) -> Option<f64>,
    ) -> bool {
        let part = |rad: f64| (rad.to_degrees() * PER_DEGREE).round() as i64;
        let key = (part(at.latitude_rad), part(at.longitude_rad));
        let turn = key.0.wrapping_add(key.1).unsigned_abs() % TURNS;
        if let Some((seen, looked)) = self.found.get(&key)
            && self.frame < looked + HOLDS_FRAMES + turn
        {
            return *seen;
        }
        let away_m = eye.to_ecef().distance(at.to_ecef());
        let seen = wall_m(eye, at).is_none_or(|met_m| met_m >= away_m - short_m);
        self.found.insert(key, (seen, self.frame));
        seen
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn a_wall_hides_the_name_of_what_is_well_behind_it_and_is_looked_for_in_turns() {
        let eye = Geodetic::from_degrees(34.0, -118.5, 2.0);
        let at = Geodetic::from_degrees(34.001, -118.5, 2.0);
        let looks = Cell::new(0);
        let wall_m = Cell::new(Some(50.0));
        let wall = |_: Geodetic, _: Geodetic| {
            looks.set(looks.get() + 1);
            wall_m.get()
        };
        let mut sight = Hidden::default();
        let short_m = may_be_short_m(Some(LabelKind::Road));
        assert!(!sight.sees((eye, at), short_m, &wall));
        wall_m.set(None);
        sight.next_frame();
        assert!(!sight.sees((eye, at), short_m, &wall), "still as found");
        assert_eq!(looks.get(), 1);
        (0..HOLDS_FRAMES + TURNS).for_each(|_| sight.next_frame());
        assert!(sight.sees((eye, at), short_m, &wall));
        // The place is 111 m away: its own building does not hide a landmark.
        let mut sight = Hidden::default();
        wall_m.set(Some(50.0));
        let short_m = may_be_short_m(Some(LabelKind::Landmark));
        assert!(sight.sees((eye, at), short_m, &wall));
    }
}
