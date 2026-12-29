//! The townspeople who ride: who sits where, and who is on the way there or
//! back.
//!
//! Like the ride itself they follow from the time alone, so none of them is
//! sent and every computer sees the same ones. Some seats are theirs and the
//! rest are the players', so that nobody is in the way of anybody.

use crate::{Ride, RideRun};
use ow_math::{SeededRng, Vec3};
use std::f32::consts::{PI, TAU};

/// How fast they walk, in metres per second.
const WALKS_M_S: f32 = 1.2;
/// How long getting on or off takes someone, in seconds.
const STEPS_S: f32 = 1.2;
/// When in the stand between two rides they get off and on, as shares of it.
const OFF_BETWEEN: (f64, f64) = (0.03, 0.3);
const ON_BETWEEN: (f64, f64) = (0.4, 0.85);
/// How long they stand waiting before that, in seconds.
const WAITS_S: (f64, f64) = (1.0, 14.0);
/// How far behind each other those who wait for one car stand, in metres.
const APART_M: f32 = 0.7;
/// How much of a turn round the ride one straight step of the way covers, in
/// radians.
const ROUND_STEP_RAD: f32 = 0.3;
/// Of the seats of a car, one in so many is the players', at least one.
const PLAYERS_ONE_IN: usize = 3;

/// When people come to ride and when the last have gone, in hours of the local
/// day, how long it takes to fill and to empty, in hours, and the share of
/// their seats that are taken in between.
const COME_FROM_H: f64 = 9.5;
const GONE_BY_H: f64 = 23.0;
const FILLS_H: f64 = 2.0;
const TAKEN: f32 = 0.75;

/// The share of their seats on rides that townspeople take at an hour of the
/// local day, 0 to 1.
pub fn riders_share(hour: f64) -> f32 {
    let inside_h = (hour - COME_FROM_H).min(GONE_BY_H - hour);
    TAKEN * (inside_h / FILLS_H).clamp(0.0, 1.0) as f32
}

/// Where one of the townspeople is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TownspersonAt {
    /// In a seat of a car, by their numbers.
    Seat {
        /// Which car.
        car: usize,
        /// Which of its seats.
        seat: usize,
    },
    /// On their feet, on the landmark.
    Foot {
        /// Where their feet are, in metres.
        at: Vec3,
        /// The way they face, about one metre long and level.
        ahead: Vec3,
    },
}

/// One of the townspeople at a ride.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Townsperson {
    /// A number of their own, which decides what they look like. It is the
    /// same for as long as they are there.
    pub who: u64,
    /// Where they are.
    pub at: TownspersonAt,
}

/// A way on foot.
struct Path {
    points: Vec<Vec3>,
    long_m: f32,
}

impl Path {
    fn new(points: Vec<Vec3>) -> Self {
        let long_m = points.windows(2).map(|two| two[0].distance(two[1])).sum();
        Self { points, long_m }
    }

    /// Where someone is who has gone this far along it, in metres, and which
    /// way it goes there.
    fn at(&self, gone_m: f32) -> (Vec3, Vec3) {
        let mut left_m = gone_m.max(0.0);
        let mut last = (self.points.first().copied().unwrap_or(Vec3::ZERO), -Vec3::Z);
        for two in self.points.windows(2) {
            let (from, to) = (two[0], two[1]);
            let long_m = from.distance(to);
            if long_m < 1e-4 {
                continue;
            }
            let ahead = Vec3::new(to.x - from.x, 0.0, to.z - from.z).normalize_or(last.1);
            if left_m <= long_m {
                return (from.lerp(to, left_m / long_m), ahead);
            }
            left_m -= long_m;
            last = (to, ahead);
        }
        last
    }
}

impl Ride {
    /// Whether a seat is one that townspeople take. The others are for
    /// players.
    pub fn is_townspeoples(&self, car: usize, seat: usize) -> bool {
        if self.way().is_empty() {
            return false;
        }
        match self.seats(car).len() {
            0 => false,
            // Of single seats, such as horses, every other one.
            1 => car % 2 == 1,
            count => seat >= count.div_ceil(PLAYERS_ONE_IN) && seat < count,
        }
    }

    /// The way on foot to a car whose door is at `door`.
    fn path_to(&self, door: Vec3) -> Path {
        let mut points = self.way().to_vec();
        if let (Some((middle, out_m)), Some(last)) = (self.walked_round(), points.last().copied()) {
            let around = |at: Vec3| (at.z - middle.z).atan2(at.x - middle.x);
            let from = around(last);
            let turn = (around(door) - from + PI).rem_euclid(TAU) - PI;
            let steps = (turn.abs() / ROUND_STEP_RAD).ceil() as u16;
            points.extend((0..=steps).map(|step| {
                let angle = from + turn * f32::from(step) / f32::from(steps.max(1));
                let (sin, cos) = angle.sin_cos();
                Vec3::new(middle.x + cos * out_m, last.y, middle.z + sin * out_m)
            }));
        }
        points.push(door);
        Path::new(points)
    }

    /// The townspeople on a ride and on their way to it and from it, at a time
    /// as in [`Ride::gone`]. `run` is how it runs then, and `share` how many of
    /// the seats they have are taken, 0 to 1. Rides with another `salt` have
    /// other people.
    pub fn townspeople(
        &self,
        run: &RideRun,
        seconds: f64,
        powered: bool,
        share: f32,
        salt: u64,
    ) -> Vec<Townsperson> {
        if self.way().is_empty() || share <= 0.0 {
            return Vec::new();
        }
        let lap_s = f64::from(self.lap_s());
        let round = (seconds / lap_s).floor();
        let into_s = seconds - round * lap_s;
        // Since setting off it stands from here on.
        let back_s = into_s + self.back_in_s(seconds);
        let is_out = self.back_in_s(seconds) > 0.0;
        let back_s = if is_out { back_s } else { self.back_in_s(0.0) };
        let stands_s = lap_s - back_s;
        // Those who rode last, those who ride and those who ride next.
        let rounds = [
            (-1.0, powered || !run.stood()),
            (0.0, if is_out { !run.waits() } else { !run.stood() }),
            (1.0, powered),
        ];
        let mut there = Vec::new();
        for (car, door) in self.doors(0.0) {
            let theirs = (0..self.seats(car).len()).filter(|seat| self.is_townspeoples(car, *seat));
            let mut path = None;
            for (place, seat) in theirs.enumerate() {
                for (which, _) in rounds.iter().filter(|(_, is_on)| *is_on) {
                    let number = (round + which) as i64 as u64;
                    let mut rng = SeededRng::new(salt)
                        .fork(number)
                        .fork((car as u64) << 16 | seat as u64);
                    if !rng.chance(f64::from(share)) {
                        continue;
                    }
                    let mut between = |(from, to): (f64, f64)| rng.range(from, to);
                    let on_s = which * lap_s - stands_s * (1.0 - between(ON_BETWEEN));
                    let off_s = which * lap_s + back_s + stands_s * between(OFF_BETWEEN);
                    let waits_from_s = on_s - between(WAITS_S);
                    let who = rng.next_u64();
                    let path = path.get_or_insert_with(|| self.path_to(door));
                    let at = Visit {
                        path,
                        stands_m: (path.long_m - place as f32 * APART_M).max(0.0),
                        waits_from_s,
                        on_s,
                        off_s,
                    }
                    .at(into_s, || self.seat_at(car, seat));
                    let at = match at {
                        Some(Spot::Seat) => TownspersonAt::Seat { car, seat },
                        Some(Spot::Foot(at, ahead)) => TownspersonAt::Foot { at, ahead },
                        None => continue,
                    };
                    there.push(Townsperson { who, at });
                }
            }
        }
        there
    }

    /// Where the feet of whoever is in a seat are while the ride stands, on
    /// the landmark, in metres.
    fn seat_at(&self, car: usize, seat: usize) -> Vec3 {
        let feet = self.seats(car).get(seat).copied().unwrap_or(Vec3::ZERO);
        self.car_at(car, 0.0)
            .map_or(feet, |car| car.at + car.rotation.rotate(feet))
    }
}

/// Where someone is on their visit.
enum Spot {
    Seat,
    Foot(Vec3, Vec3),
}

/// One ride of one of the townspeople, with times in seconds.
struct Visit<'a> {
    path: &'a Path,
    /// How far along the way they stand and wait, in metres.
    stands_m: f32,
    waits_from_s: f64,
    /// When they are in their seat, and when they begin to leave it.
    on_s: f64,
    off_s: f64,
}

impl Visit<'_> {
    /// Where they are at a time, if they are anywhere near. `seat` is where
    /// their seat is.
    fn at(&self, now_s: f64, seat: impl Fn() -> Vec3) -> Option<Spot> {
        let (beside, ahead) = self.path.at(self.stands_m);
        let step = |share: f32, ahead: Vec3| Spot::Foot(beside.lerp(seat(), share), ahead);
        let steps_s = f64::from(STEPS_S);
        let to_go_s = self.waits_from_s - now_s;
        let since_off_s = now_s - self.off_s;
        if to_go_s > 0.0 {
            let gone_m = self.stands_m - to_go_s as f32 * WALKS_M_S;
            (gone_m > 0.0).then(|| {
                let (at, ahead) = self.path.at(gone_m);
                Spot::Foot(at, ahead)
            })
        } else if now_s < self.on_s - steps_s {
            Some(Spot::Foot(beside, ahead))
        } else if now_s < self.on_s {
            Some(step(1.0 - ((self.on_s - now_s) / steps_s) as f32, ahead))
        } else if since_off_s < 0.0 {
            Some(Spot::Seat)
        } else if since_off_s < steps_s {
            Some(step(1.0 - (since_off_s / steps_s) as f32, -ahead))
        } else {
            let left_m = self.stands_m - (since_off_s - steps_s) as f32 * WALKS_M_S;
            (left_m > 0.0).then(|| {
                let (at, ahead) = self.path.at(left_m);
                Spot::Foot(at, -ahead)
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DropTower, Track, Train, track::tests::oval};

    fn train() -> Ride {
        Ride::Train(Train {
            track: Track::new(&oval()).unwrap(),
            cars: vec![Vec::new(); 3],
            spacing_m: 2.5,
            seats: vec![Vec3::Y; 6],
            door: Vec3::X * 1.5,
            way: vec![Vec3::new(30.0, 0.0, 9.0), Vec3::new(8.0, 0.0, 6.0)],
        })
    }

    fn tower() -> Ride {
        let mut shape = crate::drop::tests::shape();
        shape.seats = vec![Vec3::Y; 3];
        shape.way = vec![Vec3::new(20.0, 0.0, 0.0), Vec3::new(4.0, 0.0, 0.0)];
        Ride::Drop(DropTower::new(shape).unwrap())
    }

    fn sit(people: &[Townsperson]) -> usize {
        let seated = |it: &&Townsperson| matches!(it.at, TownspersonAt::Seat { .. });
        people.iter().filter(seated).count()
    }

    #[test]
    fn the_first_seats_are_the_players() {
        let ride = train();
        let theirs = |car| (0..7).filter(move |seat| train().is_townspeoples(car, *seat));
        assert_eq!(theirs(1).collect::<Vec<_>>(), [2, 3, 4, 5]);
        assert_eq!(theirs(3).count(), 0);
        assert!(ride.takes_people() && !tower().is_townspeoples(0, 0));
        assert!(tower().is_townspeoples(3, 1));
    }

    #[test]
    fn they_walk_there_ride_and_walk_away_without_a_jump() {
        for ride in [train(), tower()] {
            let mut run = RideRun::default();
            let lap = f64::from(ride.lap_s());
            let dt = 0.1;
            let mut before: Vec<Townsperson> = Vec::new();
            let (mut most, mut walked) = (0, 0);
            for step in 0..(lap * 3.0 / dt) as usize {
                let now = lap * 5.0 + step as f64 * dt;
                run.step(&ride, now, true);
                let people = ride.townspeople(&run, now, true, 1.0, 7);
                if ride.back_in_s(now) > 0.0 {
                    let seats = if ride.seats(0).len() == 6 { 12 } else { 8 };
                    assert_eq!(sit(&people), seats, "at {now}");
                }
                most = most.max(people.len());
                for person in &people {
                    let TownspersonAt::Foot { at, ahead } = person.at else {
                        continue;
                    };
                    assert!((ahead.length() - 1.0).abs() < 1e-3);
                    let was = before.iter().find(|it| it.who == person.who);
                    if let Some(TownspersonAt::Foot { at: was, .. }) = was.map(|it| it.at) {
                        walked += 1;
                        assert!(was.distance(at) < 0.7, "{was:?} to {at:?}");
                    }
                }
                before = people;
            }
            assert!(walked > 100 && most > 8, "{walked} {most}");
        }
    }

    #[test]
    fn nobody_rides_at_night() {
        assert_eq!((riders_share(4.0), riders_share(23.5)), (0.0, 0.0));
        assert_eq!(riders_share(15.0), TAKEN);
        assert!(riders_share(10.0) < riders_share(11.0));
    }

    #[test]
    fn they_are_the_same_for_everybody_and_fewer_when_it_is_quiet() {
        let ride = train();
        let run = RideRun::default();
        let at = |share: f32, salt: u64| ride.townspeople(&run, 900.0, true, share, salt);
        assert_eq!(at(0.8, 3), at(0.8, 3));
        assert_ne!(at(0.8, 3), at(0.8, 4));
        assert!(at(0.2, 3).len() < at(1.0, 3).len());
        assert!(at(0.0, 3).is_empty());
    }

    #[test]
    fn nobody_sits_in_a_train_that_waits_for_the_power() {
        let ride = train();
        let lap = f64::from(ride.lap_s());
        let mut run = RideRun::default();
        let mut at = |seconds: f64, powered: bool| {
            run.step(&ride, seconds, powered);
            sit(&ride.townspeople(&run, seconds, powered, 1.0, 7))
        };
        assert_eq!(at(5.0, true), 12);
        // It comes in, they get off and nobody else comes.
        assert_eq!(at(8.0, false), 12);
        assert_eq!(at(lap - 0.1, false), 0);
        assert_eq!(at(lap + 5.0, false), 0);
        assert_eq!(at(lap * 2.0 - 9.0, false), 0);
        // The next train has people in it again.
        at(lap * 2.0 - 0.1, true);
        assert_eq!(at(lap * 2.0 + 5.0, true), 12);
    }

    #[test]
    fn they_go_round_what_stands_in_the_middle() {
        let ride = tower();
        let (middle, out_m) = ride.walked_round().unwrap();
        let path = ride.path_to(ride.doors(0.0)[1].1);
        for step in 0..200 {
            let (at, _) = path.at(path.long_m * step as f32 / 200.0);
            let away = Vec3::new(at.x - middle.x, 0.0, at.z - middle.z).length();
            assert!(away > out_m - 0.1, "{at:?}");
        }
    }
}
