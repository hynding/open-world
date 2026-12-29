//! A carousel: a round deck that turns, with mounts that rise and fall.
//!
//! It stands to let people on and off, turns a whole number of times and
//! stands again, so it always stops as it started. How far it has turned
//! follows from the time alone, as a train's place on its track does.

use crate::{Bearing, Piece};
use ow_math::{Quat, Vec3};
use std::f32::consts::TAU;
use std::fmt;

/// Something on a carousel to ride: a horse on its pole, or a chariot.
///
/// Its own axes have Y up, -Z the way the deck turns and +X out from the
/// middle. The deck turns anticlockwise seen from above.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Mount {
    /// What it is made of, from the deck under it, in metres.
    pub pieces: Vec<Piece>,
    /// How far it is from the middle of the deck, in metres.
    pub out_m: f32,
    /// Where it is round the deck, in radians anticlockwise from +X.
    pub around_rad: f32,
    /// How far it rises and falls, in metres; 0 for what stands still.
    pub rises_m: f32,
    /// Where in its rise it is when the deck stands, in radians: 0 at the
    /// bottom, pi at the top.
    pub phase_rad: f32,
    /// Where the feet of each rider are, by its own axes, in metres.
    pub seats: Vec<Vec3>,
    /// Where on the deck someone stands to get on, and is put on getting
    /// off, by its own axes, in metres. This does not rise and fall.
    pub door: Vec3,
}

/// What a carousel is made from.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CarouselShape {
    /// The pieces of the deck and all that turns with it, from the middle
    /// of the deck, in metres.
    pub deck: Vec<Piece>,
    /// The deck's inner and outer edge, as metres from the middle.
    pub deck_m: (f32, f32),
    /// The middle of the top of the deck on the landmark, in metres.
    pub middle: Vec3,
    /// What is ridden.
    pub mounts: Vec<Mount>,
    /// How many times it turns in one ride.
    pub turns: u16,
    /// How long one turn takes at full speed, in seconds.
    pub turn_s: f32,
    /// How long it takes to reach that speed, and to stop from it, in
    /// seconds.
    pub gathers_s: f32,
    /// How long it stands between rides, in seconds.
    pub stands_s: f32,
    /// How many times a mount rises and falls in one turn.
    pub rises_in_turn: u16,
    /// The way on foot that townspeople come and go by, from its far end to
    /// the edge of the deck, on the landmark, in metres. With none of it, none
    /// ride.
    pub way: Vec<Vec3>,
}

/// Why a shape makes no carousel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CarouselError {
    /// It never turns, or a time is not one it can turn in.
    BadTimes,
    /// The deck has no width.
    BadDeck,
}

impl fmt::Display for CarouselError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadTimes => write!(f, "the carousel cannot turn in these times"),
            Self::BadDeck => write!(f, "the deck of the carousel has no width"),
        }
    }
}

impl std::error::Error for CarouselError {}

/// A carousel that can run.
#[derive(Debug, Clone, PartialEq)]
pub struct Carousel {
    shape: CarouselShape,
}

impl Carousel {
    /// Builds a carousel, if its times and its deck make sense.
    pub fn new(shape: CarouselShape) -> Result<Self, CarouselError> {
        let usable = |value: f32| value.is_finite() && value > 0.0;
        if shape.turns == 0
            || !usable(shape.turn_s)
            || !usable(shape.gathers_s)
            || !(0.0..=3_600.0).contains(&shape.stands_s)
            || shape.gathers_s > f32::from(shape.turns) * shape.turn_s
        {
            return Err(CarouselError::BadTimes);
        }
        let (inner, outer) = shape.deck_m;
        if !(usable(outer) && (0.0..outer).contains(&inner)) {
            return Err(CarouselError::BadDeck);
        }
        Ok(Self { shape })
    }

    /// What it was built from.
    pub fn shape(&self) -> &CarouselShape {
        &self.shape
    }

    /// How far it turns in one ride, in radians.
    pub fn ride_rad(&self) -> f32 {
        f32::from(self.shape.turns) * TAU
    }

    /// How long it turns for in one ride, in seconds.
    fn turns_for_s(&self) -> f32 {
        f32::from(self.shape.turns) * self.shape.turn_s + self.shape.gathers_s
    }

    /// How long one ride and the stand after it take, in seconds.
    pub fn lap_s(&self) -> f32 {
        self.turns_for_s() + self.shape.stands_s
    }

    /// How long until it stops, in seconds, and 0 while it stands. The time
    /// is in seconds from any moment at which it set off.
    pub fn back_in_s(&self, seconds: f64) -> f64 {
        let into = seconds.rem_euclid(f64::from(self.lap_s()));
        (f64::from(self.turns_for_s()) - into).max(0.0)
    }

    /// How far it has turned since it last set off, in radians. The time is
    /// as in [`Self::back_in_s`].
    pub fn turned_rad(&self, seconds: f64) -> f32 {
        let into = seconds.rem_euclid(f64::from(self.lap_s())) as f32;
        let (whole, gathers) = (self.turns_for_s(), self.shape.gathers_s);
        let rate = TAU / self.shape.turn_s;
        let gathering = |for_s: f32| rate * for_s * for_s / (2.0 * gathers);
        if into >= whole {
            self.ride_rad()
        } else if into < gathers {
            gathering(into)
        } else if into > whole - gathers {
            self.ride_rad() - gathering(whole - into)
        } else {
            rate * (into - gathers * 0.5)
        }
    }

    /// Where the deck is when it has turned this far, in radians.
    pub fn deck_at(&self, turned_rad: f32) -> Bearing {
        Bearing {
            at: self.shape.middle,
            rotation: Quat::from_rotation_y(turned_rad),
        }
    }

    /// Where the deck under a mount is, when it has turned this far.
    fn under(&self, mount: &Mount, turned_rad: f32) -> Bearing {
        let rotation = Quat::from_rotation_y(turned_rad + mount.around_rad);
        Bearing {
            at: self.shape.middle + rotation.rotate(Vec3::X * mount.out_m),
            rotation,
        }
    }

    /// Where a mount is when the deck has turned this far, in radians.
    pub fn mount_at(&self, mount: &Mount, turned_rad: f32) -> Bearing {
        let under = self.under(mount, turned_rad);
        let turn = turned_rad * f32::from(self.shape.rises_in_turn) + mount.phase_rad;
        Bearing {
            at: under.at + Vec3::Y * (mount.rises_m * 0.5 * (1.0 - turn.cos())),
            ..under
        }
    }

    /// Where someone gets on a mount when the deck has turned this far, on
    /// the landmark, in metres.
    pub fn door_at(&self, mount: &Mount, turned_rad: f32) -> Vec3 {
        let under = self.under(mount, turned_rad);
        under.at + under.rotation.rotate(mount.door)
    }

    /// Whether someone whose feet are here on the landmark, in metres,
    /// stands on the deck and goes round with it.
    pub fn carries(&self, feet: Vec3) -> bool {
        /// How far over or under the deck feet may be and still be on it.
        const ON_IT_M: f32 = 0.25;
        let from = feet - self.shape.middle;
        let (inner, outer) = self.shape.deck_m;
        from.y.abs() < ON_IT_M && (inner..outer).contains(&from.x.hypot(from.z))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::PI;

    fn shape() -> CarouselShape {
        CarouselShape {
            deck_m: (2.0, 7.0),
            middle: Vec3::new(1.0, 0.3, -2.0),
            mounts: vec![
                Mount {
                    out_m: 6.0,
                    rises_m: 0.4,
                    seats: vec![Vec3::Y],
                    door: Vec3::X * 0.8,
                    ..Mount::default()
                },
                Mount {
                    out_m: 4.0,
                    around_rad: PI,
                    ..Mount::default()
                },
            ],
            turns: 5,
            turn_s: 11.0,
            gathers_s: 6.0,
            stands_s: 20.0,
            rises_in_turn: 4,
            ..CarouselShape::default()
        }
    }

    #[test]
    fn it_turns_smoothly_and_stops_as_it_started() {
        let carousel = Carousel::new(shape()).unwrap();
        let lap = f64::from(carousel.lap_s());
        assert!((lap - 81.0).abs() < 1e-3);
        let dt = 1.0 / 60.0;
        let fastest = TAU / 11.0;
        let mut last = 0.0;
        for step in 1..(lap / dt) as usize {
            let now = carousel.turned_rad(step as f64 * dt);
            let rate = (now - last) / dt as f32;
            assert!((-1e-3..fastest * 1.01).contains(&rate), "{rate} at {step}");
            last = now;
        }
        assert!((last - carousel.ride_rad()).abs() < 1e-3);
        assert!((carousel.back_in_s(1.0) - 60.0).abs() < 1e-3);
        assert!(carousel.back_in_s(70.0).abs() < 1e-6);
        let mount = &carousel.shape().mounts[0];
        let (before, after) = (
            carousel.mount_at(mount, 0.0),
            carousel.mount_at(mount, last),
        );
        assert!(before.at.distance(after.at) < 1e-3);
    }

    #[test]
    fn mounts_go_forward_round_the_middle_and_up_and_down() {
        let carousel = Carousel::new(shape()).unwrap();
        let mount = &carousel.shape().mounts[0];
        let here = carousel.mount_at(mount, 0.0);
        assert!(here.at.distance(Vec3::new(7.0, 0.3, -2.0)) < 1e-5);
        let next = carousel.mount_at(mount, 0.01);
        let went = (next.at - here.at).normalize_or(Vec3::ZERO);
        assert!(went.dot(here.rotation.rotate(-Vec3::Z)) > 0.95, "{went:?}");
        // A quarter of the way to the next low is an eighth of a turn.
        let top = carousel.mount_at(mount, PI / 4.0);
        assert!((top.at.y - 0.7).abs() < 1e-4, "{top:?}");
        // The place to get on stays on the deck.
        let door = carousel.door_at(mount, PI / 4.0);
        assert!((door.y - 0.3).abs() < 1e-5);
        assert!(carousel.carries(door));
    }

    #[test]
    fn only_who_is_on_the_deck_is_carried() {
        let carousel = Carousel::new(shape()).unwrap();
        let middle = carousel.shape().middle;
        assert!(carousel.carries(middle + Vec3::X * 3.0));
        assert!(!carousel.carries(middle + Vec3::X * 1.0));
        assert!(!carousel.carries(middle + Vec3::X * 7.5));
        assert!(!carousel.carries(middle + Vec3::new(3.0, 1.0, 0.0)));
    }

    #[test]
    fn what_cannot_turn_is_refused() {
        let with = |change: fn(&mut CarouselShape)| {
            let mut shape = shape();
            change(&mut shape);
            Carousel::new(shape).err()
        };
        assert_eq!(with(|it| it.turns = 0), Some(CarouselError::BadTimes));
        assert_eq!(with(|it| it.turn_s = 0.0), Some(CarouselError::BadTimes));
        assert_eq!(
            with(|it| it.gathers_s = 60.0),
            Some(CarouselError::BadTimes)
        );
        assert_eq!(
            with(|it| it.deck_m = (3.0, 3.0)),
            Some(CarouselError::BadDeck)
        );
    }
}
