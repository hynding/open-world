//! A closed track and the train that runs round it.
//!
//! The track is a smooth curve through the places it is given. A train is
//! drawn up the lift by a chain, and everywhere else gravity speeds and
//! slows it, less what friction takes, until the brakes bring it back into
//! the station. That gives its speed at every place, so where a train is
//! follows from the time alone: every computer that agrees on the time sees
//! it in the same place, and nothing has to be sent.

use crate::Piece;
use ow_math::{Quat, Vec3};
use ow_rules::rule_struct;
use std::fmt;

rule_struct! {
    /// How trains take riders.
    pub struct TrainRules under "train" {
        /// 1 lets people on; 0 has the trains run empty.
        enabled: 1.0,
        /// How near the place beside a car where one gets on someone must
        /// be, in metres.
        reach_m: 1.6,
    }
}

/// How far apart the places the track is measured at are, in metres.
const SAMPLE_M: f32 = 0.5;
/// How many steps each stretch between two given places is first cut into,
/// to measure it.
const FINE_STEPS: usize = 32;
/// Gravity, in metres per second squared.
const GRAVITY_M_S2: f32 = 9.81;
/// How many samples to each side the bank is smoothed over.
const BANK_SMOOTHED: usize = 8;

/// What a track is made from.
#[derive(Debug, Clone, PartialEq)]
pub struct TrackShape {
    /// The places the rails go through, in metres, in the order the train
    /// takes them. The last joins on to the first, where the station is.
    pub through: Vec<Vec3>,
    /// Which of those places the chain takes hold at, and which it lets go
    /// at.
    pub lift: (usize, usize),
    /// How fast the chain and the station's wheels move the train, in
    /// metres per second.
    pub lift_speed_m_s: f32,
    /// The share of its weight that rolling and the air hold a train back
    /// with.
    pub drag: f32,
    /// How hard the brakes slow it into the station, in metres per second
    /// squared.
    pub brake_m_s2: f32,
    /// How long it stands in the station, in seconds.
    pub stands_s: f32,
    /// The most the track banks, in radians.
    pub bank_most_rad: f32,
}

/// Why places do not make a track.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackError {
    /// There are fewer than four places, or two of them that follow each
    /// other are the same.
    TooShort,
    /// The chain takes hold or lets go at a place that is not there, or
    /// lets go before it takes hold.
    BadLift,
    /// A speed, brake or drag is not a number the train can run with.
    BadSpeed,
}

impl fmt::Display for TrackError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooShort => write!(f, "a track needs four places or more, all apart"),
            Self::BadLift => write!(f, "the lift is not between two places of the track"),
            Self::BadSpeed => write!(f, "the train cannot run at these speeds"),
        }
    }
}

impl std::error::Error for TrackError {}

/// Where something on the track is and how it is turned: -Z is the way the
/// train goes and Y is out of the rails.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bearing {
    /// Where it is, in metres.
    pub at: Vec3,
    /// How it is turned.
    pub rotation: Quat,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Sample {
    bearing: Bearing,
    speed_m_s: f32,
    /// When the front of a train that left the station at 0 gets here, in
    /// seconds.
    at_s: f32,
}

/// The colours and sizes of a track's steelwork.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrackLook {
    /// How far apart the rails are, in metres.
    pub gauge_m: f32,
    /// The colour of the rails and what ties them.
    pub rails: [f32; 4],
    /// The colour of the posts that hold them up.
    pub posts: [f32; 4],
    /// How far apart the posts are along the track, in metres.
    pub post_every_m: f32,
}

/// A closed track, measured every half metre or so.
#[derive(Debug, Clone, PartialEq)]
pub struct Track {
    samples: Vec<Sample>,
    /// How far apart the samples are, in metres.
    step_m: f32,
    lap_s: f32,
    /// How long a train stands in the station, in seconds.
    stands_s: f32,
}

/// The cars of a train and the track they are on.
#[derive(Debug, Clone, PartialEq)]
pub struct Train {
    /// The track.
    pub track: Track,
    /// What each car is made of, from the front, placed from the middle of
    /// the car on the rails, with -Z the way it goes.
    pub cars: Vec<Vec<Piece>>,
    /// How far each car is behind the one before it, in metres.
    pub spacing_m: f32,
    /// Where in a car the feet of each of its riders are, in metres, by the
    /// car's own axes. A train with none takes nobody.
    pub seats: Vec<Vec3>,
    /// Where beside a car someone stands to get on, and is put on getting
    /// off, by the car's own axes, in metres.
    pub door: Vec3,
}

/// A train as it runs, which stays in the station while there is no power.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TrainRun {
    waits: bool,
    stands: bool,
}

impl TrainRun {
    /// How far from the station the train is at a time, in metres. The time
    /// is as in [`Track::distance_m`]. A train that is out when the power
    /// goes comes in by its own weight and the lift's standby engine, and
    /// then stays there until it is due out with the power back.
    pub fn step(&mut self, track: &Track, seconds: f64, powered: bool) -> f32 {
        let wanted_m = track.distance_m(seconds);
        let due_in = wanted_m >= track.length_m() || wanted_m < 1e-3;
        if due_in {
            self.waits = !powered;
        }
        self.stands = due_in || self.waits;
        if self.waits { 0.0 } else { wanted_m }
    }

    /// Whether it stood in the station when it was last stepped.
    pub fn stands(&self) -> bool {
        self.stands
    }
}

impl Train {
    /// Where each car is when the front one has gone this far from the
    /// station, in metres.
    pub fn cars_at(&self, distance_m: f32) -> impl Iterator<Item = Bearing> {
        (0..self.cars.len()).map(move |car| self.track.at(distance_m - car as f32 * self.spacing_m))
    }
}

/// A place on the smooth curve through four, between the middle two.
fn curve(p: [Vec3; 4], t: f32) -> Vec3 {
    let [a, b, c, d] = p;
    let (t2, t3) = (t * t, t * t * t);
    (b * 2.0
        + (c - a) * t
        + (a * 2.0 - b * 5.0 + c * 4.0 - d) * t2
        + (b * 3.0 - a - c * 3.0 + d) * t3)
        * 0.5
}

impl Track {
    /// Lays a track through the places given and works out how a train runs
    /// on it.
    pub fn new(shape: &TrackShape) -> Result<Self, TrackError> {
        let through = &shape.through;
        let count = through.len();
        if count < 4
            || (0..count).any(|index| {
                let gap = through[index].distance(through[(index + 1) % count]);
                !gap.is_finite() || gap < 1e-3
            })
        {
            return Err(TrackError::TooShort);
        }
        let (hold, let_go) = shape.lift;
        if hold >= let_go || let_go >= count {
            return Err(TrackError::BadLift);
        }
        let usable = |value: f32| value.is_finite() && value > 0.0;
        if !usable(shape.lift_speed_m_s)
            || !usable(shape.brake_m_s2)
            || !(0.0..1.0).contains(&shape.drag)
            || !(0.0..=3_600.0).contains(&shape.stands_s)
            || !(0.0..=1.5).contains(&shape.bank_most_rad)
        {
            return Err(TrackError::BadSpeed);
        }

        // The curve in small steps, with how far along each is.
        let mut fine = vec![(0.0_f32, through[0])];
        let mut lift_m = (0.0, 0.0);
        for index in 0..count {
            let so_far = fine[fine.len() - 1].0;
            if index == hold {
                lift_m.0 = so_far;
            }
            if index == let_go {
                lift_m.1 = so_far;
            }
            let around = [count - 1, 0, 1, 2].map(|step| through[(index + step) % count]);
            for step in 1..=FINE_STEPS {
                let next = curve(around, step as f32 / FINE_STEPS as f32);
                let (along, last) = fine[fine.len() - 1];
                fine.push((along + last.distance(next), next));
            }
        }
        let length = fine[fine.len() - 1].0;
        let samples = ((length / SAMPLE_M).ceil() as usize).max(4);
        let step_m = length / samples as f32;
        let mut places = Vec::with_capacity(samples);
        let mut from = 0;
        for index in 0..samples {
            let wanted = index as f32 * step_m;
            while from + 2 < fine.len() && fine[from + 1].0 <= wanted {
                from += 1;
            }
            let ((a_m, a), (b_m, b)) = (fine[from], fine[from + 1]);
            places.push(a.lerp(b, (wanted - a_m) / (b_m - a_m).max(1e-6)));
        }

        let speeds = speeds(&places, step_m, lift_m, shape);
        let ups = ups(&places, step_m, &speeds, shape.bank_most_rad);
        let mut at_s = 0.0;
        let samples = (0..samples)
            .map(|index| {
                let next = (index + 1) % places.len();
                let sample = Sample {
                    bearing: Bearing {
                        at: places[index],
                        rotation: Quat::look_to(ahead(&places, index), ups[index]),
                    },
                    speed_m_s: speeds[index],
                    at_s,
                };
                at_s += step_m / ((speeds[index] + speeds[next]) * 0.5);
                sample
            })
            .collect();
        Ok(Self {
            samples,
            step_m,
            lap_s: at_s + shape.stands_s,
            stands_s: shape.stands_s,
        })
    }

    /// How long the track is, in metres.
    pub fn length_m(&self) -> f32 {
        self.step_m * self.samples.len() as f32
    }

    /// How long a train takes to go round and be ready to go again, in
    /// seconds.
    pub fn lap_s(&self) -> f32 {
        self.lap_s
    }

    /// How long until a train that is out is back in the station, in
    /// seconds, and 0 while it stands there. The time is as in
    /// [`Self::distance_m`].
    pub fn back_in_s(&self, seconds: f64) -> f64 {
        let lap = f64::from(self.lap_s);
        (lap - f64::from(self.stands_s) - seconds.rem_euclid(lap)).max(0.0)
    }

    /// The fastest a train goes, in metres per second.
    pub fn fastest_m_s(&self) -> f32 {
        self.samples
            .iter()
            .map(|sample| sample.speed_m_s)
            .fold(0.0, f32::max)
    }

    /// The place `distance_m` from the station the way the train goes, or
    /// behind it where that is negative.
    pub fn at(&self, distance_m: f32) -> Bearing {
        let along = distance_m.rem_euclid(self.length_m()) / self.step_m;
        let index = along as usize % self.samples.len();
        let (a, b) = (
            self.samples[index].bearing,
            self.samples[(index + 1) % self.samples.len()].bearing,
        );
        let share = along.fract();
        Bearing {
            at: a.at.lerp(b.at, share),
            rotation: a.rotation.slerp(b.rotation, share),
        }
    }

    /// How far from the station a train is at a time, in metres. The time
    /// is in seconds from any moment at which one stood there ready to go.
    pub fn distance_m(&self, seconds: f64) -> f32 {
        let lap = f64::from(self.lap_s);
        let into = seconds.rem_euclid(lap) as f32;
        let next = self.samples.partition_point(|sample| sample.at_s <= into);
        let index = next.saturating_sub(1);
        let from = &self.samples[index];
        let speed = match self.samples.get(next) {
            Some(to) => self.step_m / (to.at_s - from.at_s).max(1e-6),
            None => (from.speed_m_s + self.samples[0].speed_m_s) * 0.5,
        };
        // Past the last place it stands in the station, having come round.
        (index as f32 * self.step_m + (into - from.at_s) * speed.max(0.0)).min(self.length_m())
    }

    /// The rails, the ties between them and the posts under them, standing
    /// on the ground at height 0. A post that would come down on another
    /// part of the track is left out.
    pub fn pieces(&self, look: &TrackLook) -> Vec<Piece> {
        /// How thick a rail, a tie and a post are, in metres.
        const RAIL_M: f32 = 0.12;
        const TIE_M: f32 = 0.08;
        const POST_M: f32 = 0.26;
        /// How far apart places the rails are laid between are, in samples.
        const RAIL_SAMPLES: usize = 2;
        let mut pieces = Vec::new();
        let count = self.samples.len();
        let half = Vec3::X * (look.gauge_m * 0.5);
        for from in (0..count).step_by(RAIL_SAMPLES) {
            let to = if from + RAIL_SAMPLES >= count {
                0
            } else {
                from + RAIL_SAMPLES
            };
            let (a, b) = (self.samples[from].bearing, self.samples[to].bearing);
            for side in [-1.0, 1.0] {
                pieces.push(Piece::bar(
                    a.at + a.rotation.rotate(half * side),
                    b.at + b.rotation.rotate(half * side),
                    RAIL_M,
                    look.rails,
                ));
            }
            // The spine under them, and the tie to it.
            let below = Vec3::Y * -0.35;
            let spine = a.at + a.rotation.rotate(below);
            pieces.push(Piece::bar(
                spine,
                b.at + b.rotation.rotate(below),
                RAIL_M * 1.6,
                look.rails,
            ));
            for side in [-1.0, 1.0] {
                pieces.push(Piece::bar(
                    a.at + a.rotation.rotate(half * side),
                    spine,
                    TIE_M,
                    look.rails,
                ));
            }
        }
        let every = ((look.post_every_m / self.step_m) as usize).max(1);
        for index in (0..count).step_by(every) {
            let bearing = self.samples[index].bearing;
            let top = bearing.at + bearing.rotation.rotate(Vec3::Y * -0.4);
            if top.y < POST_M || self.is_over_itself(top, look.gauge_m) {
                continue;
            }
            pieces.push(Piece::drum(
                Vec3::new(top.x, top.y * 0.5, top.z),
                Vec3::new(POST_M, top.y, POST_M),
                1.0,
                look.posts,
            ));
        }
        pieces
    }

    /// Whether another part of the track passes under a place.
    fn is_over_itself(&self, top: Vec3, gauge_m: f32) -> bool {
        let clear = gauge_m * 0.5 + 0.6;
        self.samples.iter().any(|sample| {
            let at = sample.bearing.at;
            at.y < top.y - 1.0 && (at.x - top.x).hypot(at.z - top.z) < clear
        })
    }
}

/// The way the train goes at a place, a unit vector.
fn ahead(places: &[Vec3], index: usize) -> Vec3 {
    let count = places.len();
    (places[(index + 1) % count] - places[(index + count - 1) % count]).normalize_or(-Vec3::Z)
}

/// How fast a train goes at each place, in metres per second.
fn speeds(places: &[Vec3], step_m: f32, lift_m: (f32, f32), shape: &TrackShape) -> Vec<f32> {
    let crawl = shape.lift_speed_m_s;
    let length = places.len() as f32 * step_m;
    let mut speeds = vec![crawl; places.len()];
    for index in 1..places.len() {
        let along = index as f32 * step_m;
        if along <= lift_m.1 {
            continue;
        }
        let fell = places[index - 1].y - places[index].y;
        let gained = 2.0 * GRAVITY_M_S2 * (fell - shape.drag * step_m);
        let free = (speeds[index - 1].powi(2) + gained).max(0.0).sqrt();
        let braked = (crawl * crawl + 2.0 * shape.brake_m_s2 * (length - along)).sqrt();
        speeds[index] = free.min(braked).max(crawl);
    }
    speeds
}

/// Which way is out of the rails at each place: leaning into the turns as a
/// train at that speed would want, but no more than allowed.
fn ups(places: &[Vec3], step_m: f32, speeds: &[f32], most_rad: f32) -> Vec<Vec3> {
    let count = places.len();
    let banks: Vec<f32> = (0..count)
        .map(|index| {
            let (before, after) = (
                ahead(places, (index + count - 2) % count),
                ahead(places, (index + 2) % count),
            );
            let turning = (after - before) * (1.0 / (4.0 * step_m));
            let right = ahead(places, index).cross(Vec3::Y).normalize_or(Vec3::X);
            let sideways = turning.dot(right) * speeds[index].powi(2);
            (sideways / GRAVITY_M_S2).atan().clamp(-most_rad, most_rad)
        })
        .collect();
    (0..count)
        .map(|index| {
            let sum: f32 = (0..=BANK_SMOOTHED * 2)
                .map(|step| banks[(index + count + step - BANK_SMOOTHED) % count])
                .sum();
            let bank = sum / (BANK_SMOOTHED * 2 + 1) as f32;
            let forward = ahead(places, index);
            let right = forward.cross(Vec3::Y).normalize_or(Vec3::X);
            let up = right.cross(forward);
            up * bank.cos() + right * bank.sin()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An oval with a hill: up the long side by the chain, over the top and
    /// back down round the other.
    fn oval() -> TrackShape {
        TrackShape {
            through: vec![
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(10.0, 1.0, 0.0),
                Vec3::new(35.0, 16.0, 0.0),
                Vec3::new(45.0, 15.0, 8.0),
                Vec3::new(35.0, 8.0, 16.0),
                Vec3::new(10.0, 2.0, 16.0),
                Vec3::new(-10.0, 3.0, 16.0),
                Vec3::new(-20.0, 2.0, 8.0),
                Vec3::new(-10.0, 1.0, 0.0),
            ],
            lift: (1, 2),
            lift_speed_m_s: 2.0,
            drag: 0.02,
            brake_m_s2: 4.0,
            stands_s: 20.0,
            bank_most_rad: 0.9,
        }
    }

    #[test]
    fn a_train_goes_as_fast_as_the_drop_lets_it() {
        let track = Track::new(&oval()).unwrap();
        let most = (2.0 * GRAVITY_M_S2 * 15.5 + 4.0_f32).sqrt();
        assert!(track.fastest_m_s() < most);
        assert!(track.fastest_m_s() > most * 0.8, "{}", track.fastest_m_s());
        assert!((140.0..200.0).contains(&track.length_m()));
    }

    #[test]
    fn it_goes_round_without_a_jump_and_stands_in_the_station() {
        let track = Track::new(&oval()).unwrap();
        let lap = f64::from(track.lap_s());
        let mut last = track.at(track.distance_m(0.0)).at;
        assert!(last.distance(Vec3::new(0.0, 1.0, 0.0)) < 1e-3);
        let dt = 1.0 / 60.0;
        for step in 1..((lap * 1.5) / dt) as usize {
            let here = track.at(track.distance_m(step as f64 * dt)).at;
            let went = here.distance(last) / dt as f32;
            assert!(went < track.fastest_m_s() * 1.05, "{went} at {step}");
            last = here;
        }
        let station = track.at(track.distance_m(lap - 1.0)).at;
        assert!(station.distance(Vec3::new(0.0, 1.0, 0.0)) < 1e-2);
        // Much later it is still in step.
        let (a, b) = (track.distance_m(7.0), track.distance_m(7.0 + lap * 1_000.0));
        assert!((a - b).abs() < 0.05, "{a} {b}");
    }

    #[test]
    fn a_train_with_no_power_comes_in_and_stays() {
        let track = Track::new(&oval()).unwrap();
        let lap = f64::from(track.lap_s());
        let out_s = lap - 20.0;
        assert!((track.back_in_s(4.0) - (out_s - 4.0)).abs() < 1e-3);
        assert!(track.back_in_s(lap - 1.0) < 1e-6);
        let mut run = TrainRun::default();
        assert!(run.step(&track, 4.0, true) > 1.0 && !run.stands());
        assert!(run.step(&track, 6.0, false) > run.step(&track, 4.0, false));
        run.step(&track, lap - 1.0, false);
        assert!(run.stands());
        assert!(run.step(&track, lap + 8.0, true).abs() < 1e-6 && run.stands());
        run.step(&track, lap * 2.0 - 1.0, true);
        assert!(run.step(&track, lap * 2.0 + 8.0, true) > 1.0 && !run.stands());
    }

    #[test]
    fn it_leans_into_the_turns() {
        let track = Track::new(&oval()).unwrap();
        // The far turn goes round a middle at x 25, z 8.
        let turn = (0..track.samples.len())
            .map(|index| track.samples[index].bearing)
            .max_by(|a, b| a.at.x.total_cmp(&b.at.x))
            .unwrap();
        let up = turn.rotation.rotate(Vec3::Y);
        assert!(up.x < -0.05, "{up:?} at {:?}", turn.at);
        assert!(up.y > 0.5);
    }

    #[test]
    fn posts_stand_on_the_ground_and_not_on_the_track() {
        let track = Track::new(&oval()).unwrap();
        let look = TrackLook {
            gauge_m: 1.1,
            rails: [1.0; 4],
            posts: [0.5, 0.5, 0.5, 1.0],
            post_every_m: 6.0,
        };
        let posts: Vec<Piece> = track
            .pieces(&look)
            .into_iter()
            .filter(|piece| piece.color == look.posts)
            .collect();
        assert!(posts.len() > 10);
        for post in posts {
            assert!((post.center.y - post.size.y * 0.5).abs() < 1e-4);
        }
    }

    #[test]
    fn cars_follow_one_another() {
        let train = Train {
            track: Track::new(&oval()).unwrap(),
            cars: vec![Vec::new(); 3],
            spacing_m: 2.5,
            seats: Vec::new(),
            door: Vec3::ZERO,
        };
        let cars: Vec<Bearing> = train.cars_at(1.0).collect();
        assert_eq!(cars.len(), 3);
        for pair in cars.windows(2) {
            assert!((pair[0].at.distance(pair[1].at) - 2.5).abs() < 0.1);
        }
    }

    #[test]
    fn what_is_no_track_is_refused() {
        let with = |change: fn(&mut TrackShape)| {
            let mut shape = oval();
            change(&mut shape);
            Track::new(&shape).err()
        };
        assert_eq!(
            with(|shape| shape.through.truncate(3)),
            Some(TrackError::TooShort)
        );
        assert_eq!(
            with(|shape| shape.through[1] = shape.through[0]),
            Some(TrackError::TooShort)
        );
        assert_eq!(with(|shape| shape.lift = (2, 1)), Some(TrackError::BadLift));
        assert_eq!(
            with(|shape| shape.lift = (2, 40)),
            Some(TrackError::BadLift)
        );
        assert_eq!(
            with(|shape| shape.lift_speed_m_s = 0.0),
            Some(TrackError::BadSpeed)
        );
    }
}
