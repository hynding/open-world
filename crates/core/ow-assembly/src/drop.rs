//! A drop tower: seats round a mast that are drawn up, held there and let go.
//!
//! What they do in one ride is a list of [`DropLeg`]s, each up or down to a
//! height. How far they have gone on them all together follows from the time
//! alone, as a train's place on its track does.

use crate::{Bearing, Piece};
use ow_math::{Quat, Vec3};
use std::f32::consts::TAU;
use std::fmt;

/// One way up or down of the seats of a drop tower.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DropLeg {
    /// How high over where they stand it takes the seats, in metres.
    pub to_m: f32,
    /// How quickly they gain speed, in metres per second each second.
    pub gathers_m_s2: f32,
    /// The fastest they go, in metres per second.
    pub most_m_s: f32,
    /// How hard they are stopped, in metres per second each second.
    pub brakes_m_s2: f32,
    /// How long they are held there, in seconds.
    pub waits_s: f32,
}

impl DropLeg {
    /// The speed it reaches on its way of `long_m` metres, in metres per
    /// second.
    fn reaches_m_s(&self, long_m: f32) -> f32 {
        let (up, down) = (self.gathers_m_s2, self.brakes_m_s2);
        self.most_m_s
            .min((2.0 * long_m * up * down / (up + down)).sqrt())
    }

    /// How long its way of `long_m` metres takes, in seconds.
    fn goes_for_s(&self, long_m: f32) -> f32 {
        let fast = self.reaches_m_s(long_m);
        let (gathers_s, brakes_s) = (fast / self.gathers_m_s2, fast / self.brakes_m_s2);
        let steady_m = long_m - fast * (gathers_s + brakes_s) * 0.5;
        gathers_s + brakes_s + steady_m.max(0.0) / fast
    }

    /// How far along its way of `long_m` metres it is after so many seconds,
    /// in metres.
    fn gone_m(&self, long_m: f32, seconds: f32) -> f32 {
        let fast = self.reaches_m_s(long_m);
        let whole_s = self.goes_for_s(long_m);
        let left_s = whole_s - seconds;
        let gone_m = if left_s <= 0.0 {
            long_m
        } else if seconds < fast / self.gathers_m_s2 {
            self.gathers_m_s2 * seconds * seconds * 0.5
        } else if left_s < fast / self.brakes_m_s2 {
            long_m - self.brakes_m_s2 * left_s * left_s * 0.5
        } else {
            fast * (seconds - fast / self.gathers_m_s2 * 0.5)
        };
        gone_m.clamp(0.0, long_m)
    }
}

/// What a drop tower is made from: all of it but the mast, which stands
/// still.
///
/// The seats are on a number of sides that are alike. The axes of a side have
/// their middle in that of the mast, Y up and -Z out from the mast.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DropShape {
    /// Where the middle of the mast is on the landmark, at the height that
    /// the pieces and seats are given from while they stand, in metres.
    pub middle: Vec3,
    /// How many sides there are.
    pub sides: u8,
    /// What one side is made of, by its own axes, in metres.
    pub side: Vec<Piece>,
    /// Where the feet of each rider of a side are, by its own axes, in metres.
    pub seats: Vec<Vec3>,
    /// Where someone gets on and off a side, by its own axes, in metres. This
    /// does not go up.
    pub door: Vec3,
    /// What the seats do in one ride. The last leg ends where the first began,
    /// at 0.
    pub legs: Vec<DropLeg>,
    /// How long they stand between rides, in seconds.
    pub stands_s: f32,
    /// The way on foot that townspeople come and go by, from its far end, on
    /// the landmark, in metres. With none of it, none ride.
    pub way: Vec<Vec3>,
}

/// Why a shape makes no drop tower.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DropError {
    /// It has no side to sit on.
    NoSides,
    /// A leg goes nowhere, or not in any time that can be told.
    BadLeg,
    /// The last leg does not end where the first began.
    NotBack,
}

impl fmt::Display for DropError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSides => write!(f, "the drop tower has no side to sit on"),
            Self::BadLeg => write!(f, "the drop tower cannot go up and down like that"),
            Self::NotBack => write!(f, "the drop tower does not come back down"),
        }
    }
}

impl std::error::Error for DropError {}

/// A drop tower that can run.
#[derive(Debug, Clone, PartialEq)]
pub struct DropTower {
    shape: DropShape,
}

impl DropTower {
    /// Builds a drop tower, if its seats go somewhere and come back.
    pub fn new(shape: DropShape) -> Result<Self, DropError> {
        let usable = |value: f32| value.is_finite() && value > 0.0;
        let waits = |seconds: f32| (0.0..=3_600.0).contains(&seconds);
        if shape.sides == 0 {
            return Err(DropError::NoSides);
        }
        let mut from_m = 0.0;
        for leg in &shape.legs {
            let is_sound = leg.to_m.is_finite()
                && usable((leg.to_m - from_m).abs())
                && usable(leg.gathers_m_s2)
                && usable(leg.most_m_s)
                && usable(leg.brakes_m_s2)
                && waits(leg.waits_s);
            if !is_sound {
                return Err(DropError::BadLeg);
            }
            from_m = leg.to_m;
        }
        if shape.legs.is_empty() || !waits(shape.stands_s) {
            return Err(DropError::BadLeg);
        }
        if from_m != 0.0 {
            return Err(DropError::NotBack);
        }
        Ok(Self { shape })
    }

    /// What it was built from.
    pub fn shape(&self) -> &DropShape {
        &self.shape
    }

    /// Each leg with the height it starts at and how long its way is, in
    /// metres.
    fn legs(&self) -> impl Iterator<Item = (&DropLeg, f32, f32)> {
        let mut from_m = 0.0;
        self.shape.legs.iter().map(move |leg| {
            let start_m = std::mem::replace(&mut from_m, leg.to_m);
            (leg, start_m, (leg.to_m - start_m).abs())
        })
    }

    /// How far the seats go up and down in one ride together, in metres.
    pub fn way_m(&self) -> f32 {
        self.legs().map(|(_, _, long_m)| long_m).sum()
    }

    /// How long one ride takes, in seconds.
    fn goes_for_s(&self) -> f32 {
        self.legs()
            .map(|(leg, _, long_m)| leg.goes_for_s(long_m) + leg.waits_s)
            .sum()
    }

    /// How long one ride and the stand after it take, in seconds.
    pub fn lap_s(&self) -> f32 {
        self.goes_for_s() + self.shape.stands_s
    }

    /// How long until the seats are down again, in seconds, and 0 while they
    /// stand. The time is in seconds from any moment at which they set off.
    pub fn back_in_s(&self, seconds: f64) -> f64 {
        let into = seconds.rem_euclid(f64::from(self.lap_s()));
        (f64::from(self.goes_for_s()) - into).max(0.0)
    }

    /// How far the seats have gone up and down since they last set off, in
    /// metres. The time is as in [`Self::back_in_s`].
    pub fn gone_m(&self, seconds: f64) -> f32 {
        let mut into = seconds.rem_euclid(f64::from(self.lap_s())) as f32;
        let mut gone_m = 0.0;
        for (leg, _, long_m) in self.legs() {
            let takes_s = leg.goes_for_s(long_m) + leg.waits_s;
            if into < takes_s {
                return gone_m + leg.gone_m(long_m, into);
            }
            into -= takes_s;
            gone_m += long_m;
        }
        gone_m
    }

    /// How high the seats are over where they stand when they have gone this
    /// far, in metres.
    pub fn height_m(&self, gone_m: f32) -> f32 {
        let mut left_m = gone_m.max(0.0);
        for (leg, start_m, long_m) in self.legs() {
            if left_m < long_m {
                return start_m + (leg.to_m - start_m).signum() * left_m;
            }
            left_m -= long_m;
        }
        0.0
    }

    /// Where a side is when the seats have gone this far, in metres.
    pub fn side_at(&self, side: usize, gone_m: f32) -> Option<Bearing> {
        let sides = usize::from(self.shape.sides);
        (side < sides).then(|| Bearing {
            at: self.shape.middle + Vec3::Y * self.height_m(gone_m),
            rotation: Quat::from_rotation_y(side as f32 / sides as f32 * TAU),
        })
    }

    /// Where someone gets on a side, on the landmark, in metres.
    pub fn door_at(&self, side: usize) -> Option<Vec3> {
        let stands = self.side_at(side, 0.0)?;
        Some(stands.at + stands.rotation.rotate(self.shape.door))
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn shape() -> DropShape {
        let leg = |to_m: f32, gathers_m_s2: f32, most_m_s: f32, waits_s: f32| DropLeg {
            to_m,
            gathers_m_s2,
            most_m_s,
            brakes_m_s2: 14.0,
            waits_s,
        };
        DropShape {
            middle: Vec3::new(1.0, 0.5, -2.0),
            sides: 4,
            side: Vec::new(),
            seats: vec![Vec3::new(-0.6, 0.0, -1.0), Vec3::new(0.6, 0.0, -1.0)],
            door: Vec3::new(0.0, -0.5, -2.0),
            legs: vec![
                leg(15.0, 1.0, 2.5, 3.0),
                leg(4.0, 9.5, 30.0, 0.5),
                leg(8.0, 4.0, 5.0, 0.0),
                leg(0.0, 9.5, 3.0, 0.0),
            ],
            stands_s: 20.0,
            way: Vec::new(),
        }
    }

    #[test]
    fn the_seats_go_up_slowly_fall_and_come_back() {
        let tower = DropTower::new(shape()).unwrap();
        let lap = f64::from(tower.lap_s());
        assert!((tower.way_m() - 38.0).abs() < 1e-4);
        let dt = 1.0 / 120.0;
        let (mut last, mut last_m) = (0.0_f32, 0.0_f32);
        let (mut highest_m, mut fastest_up, mut fastest_down) = (0.0_f32, 0.0_f32, 0.0_f32);
        for step in 1..(lap / dt) as usize {
            let gone = tower.gone_m(step as f64 * dt);
            assert!(gone >= last - 1e-4, "it goes back at {step}");
            let high_m = tower.height_m(gone);
            let speed = (high_m - last_m) / dt as f32;
            highest_m = highest_m.max(high_m);
            fastest_up = fastest_up.max(speed);
            fastest_down = fastest_down.max(-speed);
            (last, last_m) = (gone, high_m);
        }
        assert!((highest_m - 15.0).abs() < 1e-2);
        assert!((4.0..5.2).contains(&fastest_up), "{fastest_up}");
        assert!((10.0..13.0).contains(&fastest_down), "{fastest_down}");
        assert!((last - tower.way_m()).abs() < 1e-4 && last_m.abs() < 1e-4);
        assert!(tower.back_in_s(lap - 19.0).abs() < 1e-9);
        assert!((tower.back_in_s(1.0) - (lap - 21.0)).abs() < 1e-3);
    }

    #[test]
    fn a_fall_is_about_as_quick_as_a_stone() {
        let tower = DropTower::new(shape()).unwrap();
        let (leg, _, long_m) = tower.legs().nth(1).unwrap();
        // The brakes take the last of it.
        let fell_m = leg.gone_m(long_m, 1.0);
        assert!((fell_m - 4.75).abs() < 1e-3, "{fell_m}");
    }

    #[test]
    fn the_sides_look_out_from_the_mast_and_doors_stay_down() {
        let tower = DropTower::new(shape()).unwrap();
        let up = tower.side_at(1, 10.0).unwrap();
        assert!((up.at.y - 10.5).abs() < 1e-4);
        // The first quarter turn takes -Z to -X.
        assert!(up.rotation.rotate(-Vec3::Z).distance(-Vec3::X) < 1e-5);
        let door = tower.door_at(1).unwrap();
        assert!(door.distance(Vec3::new(-1.0, 0.0, -2.0)) < 1e-5, "{door:?}");
        assert!(tower.side_at(4, 0.0).is_none());
    }

    #[test]
    fn what_cannot_run_is_refused() {
        let with = |change: fn(&mut DropShape)| {
            let mut shape = shape();
            change(&mut shape);
            DropTower::new(shape).err()
        };
        assert_eq!(with(|it| it.sides = 0), Some(DropError::NoSides));
        assert_eq!(with(|it| it.legs.clear()), Some(DropError::BadLeg));
        assert_eq!(with(|it| it.legs[1].to_m = 15.0), Some(DropError::BadLeg));
        assert_eq!(
            with(|it| it.legs[2].most_m_s = 0.0),
            Some(DropError::BadLeg)
        );
        assert_eq!(
            with(|it| it.legs.truncate(3)),
            Some(DropError::NotBack),
            "it stays up"
        );
    }
}
