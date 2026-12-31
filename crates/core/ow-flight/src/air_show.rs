//! Five aeroplanes that fly figures together over the sea, with smoke.
//!
//! Where each is follows from the time alone, so nothing of it has to be sent. They go round
//! and round a long loop beside the beach; in the middle of the side that is nearest to
//! whoever watches they show something, each time round something else.

use ow_math::{DVec3, smoothstep};
use ow_rules::rule_struct;
use std::f64::consts::{PI, TAU};

rule_struct! {
    /// When there is an air show.
    pub struct AirShowRules under "air_show" {
        /// 1 has them; 0 has none.
        enabled: 1.0,
        /// Every so many weeks there is one, on Saturday and on Sunday; 1 for every weekend.
        every_weeks: 4.0,
        /// 1 has one every day; 0 at those weekends alone.
        every_day: 0.0,
        /// The hour of the day at which it begins.
        from_hour: 13.0,
        /// How long it goes on, in hours of the world.
        hours: 2.0,
        /// The most wind they fly in, in metres per second.
        wind_most_m_s: 11.0,
        /// The most of the sky that may be under cloud, 0 to 1.
        cloud_most: 0.7,
    }
}

/// How many aeroplanes there are.
pub const SHOW_PLANES: usize = 5;
/// How fast they go, in metres per second.
const SPEED_M_S: f64 = 78.0;
/// How long the near and the far side of their way are, in metres, and how far from its middle
/// the turns at its ends go.
const SIDE_M: f64 = 2_200.0;
const TURN_M: f64 = 330.0;
/// How high they fly, in metres, and how far from its middle a loop goes.
const HIGH_M: f64 = 105.0;
const LOOP_M: f64 = 115.0;
/// How far they lean in the turns, in radians, and over how many metres they lean over.
const LEANS_RAD: f64 = 0.95;
const LEANS_OVER_M: f64 = 160.0;
/// Where the four beside the first fly, in metres to the right of it, over it and behind it.
const PLACES_M: [[f64; 3]; SHOW_PLANES] = [
    [0.0, 0.0, 0.0],
    [-13.0, -1.5, 13.0],
    [13.0, -1.5, 13.0],
    [-26.0, -3.0, 26.0],
    [26.0, -3.0, 26.0],
];
/// How far to each side of the middle they let smoke out, in metres.
const SMOKES_M: f64 = 780.0;
/// How far behind one another they go when they fly a loop one after another, in metres.
const IN_LINE_M: f64 = 62.0;
/// How much farther apart they are when they have burst, and how far up those outside go, in
/// metres.
const BURSTS: f64 = 7.0;
const BURSTS_UP_M: f64 = 120.0;

/// What they show in the middle of a round.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShowFigure {
    /// Past in an arrow.
    Arrow,
    /// A loop in an arrow.
    Loop,
    /// A roll of all of them about the first.
    Roll,
    /// Apart from one another like a flower that opens.
    Burst,
    /// A loop one after another, so that the smoke makes a wheel.
    Wheel,
}

impl ShowFigure {
    /// All of them, in the order they are flown.
    pub const ALL: [Self; 5] = [
        Self::Arrow,
        Self::Loop,
        Self::Roll,
        Self::Burst,
        Self::Wheel,
    ];

    fn has_loop(self) -> bool {
        matches!(self, Self::Loop | Self::Wheel)
    }

    /// How long a round with it is, in metres.
    fn round_m(self) -> f64 {
        let loop_m = if self.has_loop() { TAU * LOOP_M } else { 0.0 };
        2.0 * (SIDE_M + PI * TURN_M) + loop_m
    }
}

/// How one of them flies at a moment. Lengths are in metres and directions have the length 1:
/// X is to the right along the beach for whoever looks out to sea, Y up and Z toward them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShowPose {
    /// Where it is from the middle of the show at the height of the sea.
    pub at: DVec3,
    /// Which way its nose points.
    pub ahead: DVec3,
    /// Which way is up for whoever sits in it.
    pub up: DVec3,
    /// Whether it lets smoke out.
    pub smokes: bool,
}

/// How long all their figures take, in seconds.
pub fn show_round_s() -> f64 {
    let all_m: f64 = ShowFigure::ALL.iter().map(|one| one.round_m()).sum();
    all_m / SPEED_M_S
}

/// The figure they are at so many seconds into the time everybody shares, and how far into its
/// round the first is, in metres.
pub fn show_figure(seconds: f64) -> (ShowFigure, f64) {
    let mut gone_m = seconds.rem_euclid(show_round_s()) * SPEED_M_S;
    for figure in ShowFigure::ALL {
        if gone_m < figure.round_m() {
            return (figure, gone_m);
        }
        gone_m -= figure.round_m();
    }
    (ShowFigure::Arrow, 0.0)
}

/// Where the way of a round is so far along it, which way it goes there, and up.
struct On {
    at: DVec3,
    ahead: DVec3,
    up: DVec3,
}

/// The way of a round `gone_m` metres from its beginning, which is in the middle of the far
/// side: half that side, a turn, the near side with what they show in its middle, and back.
fn way(figure: ShowFigure, gone_m: f64) -> On {
    let (half_m, turn_m) = (SIDE_M * 0.5, PI * TURN_M);
    let loop_m = if figure.has_loop() { TAU * LOOP_M } else { 0.0 };
    let high = DVec3::Y * HIGH_M;
    let back = DVec3::Z * (-2.0 * TURN_M);
    // Leaning into a turn that has gone on for so many metres.
    let leant = |on_m: f64, ahead: DVec3, inward: DVec3| {
        let share = (on_m.min(turn_m - on_m) / LEANS_OVER_M).clamp(0.0, 1.0);
        let lean_rad = LEANS_RAD * smoothstep(0.0, 1.0, share);
        let up = DVec3::Y * lean_rad.cos() + inward * lean_rad.sin();
        (ahead, up)
    };
    let level = |at: DVec3, ahead: DVec3| On {
        at,
        ahead,
        up: DVec3::Y,
    };
    let mut on_m = gone_m;
    if on_m < half_m {
        return level(high + back + DVec3::X * on_m, DVec3::X);
    }
    on_m -= half_m;
    if on_m < turn_m {
        // Round to the near side at the right end.
        let (sin, cos) = (on_m / TURN_M).sin_cos();
        let middle = high + DVec3::X * half_m - DVec3::Z * TURN_M;
        let out = DVec3::new(sin, 0.0, -cos);
        let (ahead, up) = leant(on_m, DVec3::new(cos, 0.0, sin), out * -1.0);
        return On {
            at: middle + out * TURN_M,
            ahead,
            up,
        };
    }
    on_m -= turn_m;
    if on_m < half_m {
        return level(high + DVec3::X * (half_m - on_m), DVec3::X * -1.0);
    }
    on_m -= half_m;
    if on_m < loop_m {
        let (sin, cos) = (on_m / LOOP_M).sin_cos();
        return On {
            at: high + DVec3::new(-sin, 1.0 - cos, 0.0) * LOOP_M,
            ahead: DVec3::new(-cos, sin, 0.0),
            up: DVec3::new(sin, cos, 0.0),
        };
    }
    on_m -= loop_m;
    if on_m < half_m {
        return level(high - DVec3::X * on_m, DVec3::X * -1.0);
    }
    on_m -= half_m;
    if on_m < turn_m {
        let (sin, cos) = (on_m / TURN_M).sin_cos();
        let middle = high - DVec3::X * half_m - DVec3::Z * TURN_M;
        let out = DVec3::new(-sin, 0.0, cos);
        let (ahead, up) = leant(on_m, DVec3::new(-cos, 0.0, -sin), out * -1.0);
        return On {
            at: middle + out * TURN_M,
            ahead,
            up,
        };
    }
    on_m -= turn_m;
    level(high + back + DVec3::X * (on_m - half_m), DVec3::X)
}

/// From 0 up to 1 between the first two of some distances, and down again between the others.
fn between(gone_m: f64, [from, full, still, over]: [f64; 4]) -> f64 {
    smoothstep(from, full, gone_m) * (1.0 - smoothstep(still, over, gone_m))
}

/// How the aeroplane of a number, from 0, flies so many seconds into the time everybody
/// shares.
pub fn show_pose(plane: usize, seconds: f64) -> ShowPose {
    let (figure, gone_m) = show_figure(seconds);
    let middle_m = SIDE_M + PI * TURN_M;
    let round_m = figure.round_m();
    let [right_m, up_m, behind_m] = PLACES_M.get(plane).copied().unwrap_or_default();
    // One behind another for a wheel, and beside one another again after it.
    let lined = if figure == ShowFigure::Wheel {
        between(
            gone_m,
            [
                100.0,
                middle_m - SMOKES_M,
                middle_m + TAU * LOOP_M + 5.0 * IN_LINE_M,
                round_m - 200.0,
            ],
        )
    } else {
        0.0
    };
    let behind_m = behind_m + (plane as f64 * IN_LINE_M - behind_m) * lined;
    let gone_m = gone_m - behind_m;
    // Each round begins and ends level on the far side, so that one who is behind is on the
    // same way as the first is.
    let on = way(figure, gone_m.max(0.0));
    let at = on.at + DVec3::X * gone_m.min(0.0);
    let (mut right_m, mut up_m) = (right_m * (1.0 - lined), up_m * (1.0 - lined));
    let mut turned_rad = 0.0;
    match figure {
        ShowFigure::Roll => {
            turned_rad = TAU * smoothstep(middle_m - 330.0, middle_m + 330.0, gone_m);
        }
        ShowFigure::Burst => {
            let apart = between(
                gone_m,
                [
                    middle_m - 60.0,
                    middle_m + 420.0,
                    middle_m + 500.0,
                    middle_m + 1_050.0,
                ],
            );
            up_m += apart * (1.0 - right_m.abs() / 26.0 * 0.7) * BURSTS_UP_M;
            right_m *= 1.0 + (BURSTS - 1.0) * apart;
        }
        _ => {}
    }
    let right = on.ahead.cross(on.up);
    let (sin, cos) = turned_rad.sin_cos();
    // About the way they go: what was right goes down first.
    let (own_right, own_up) = (right * cos - on.up * sin, on.up * cos + right * sin);
    let loop_m = if figure.has_loop() { TAU * LOOP_M } else { 0.0 };
    ShowPose {
        at: at + own_right * right_m + own_up * up_m,
        ahead: on.ahead,
        up: own_up,
        smokes: (middle_m - SMOKES_M..middle_m + loop_m + SMOKES_M).contains(&gone_m),
    }
}

impl AirShowRules {
    /// Whether there is one at a moment of local time, counted in hours since 1 January 1970,
    /// in so much wind, in metres per second, and with so much of the sky under cloud.
    pub fn is_on(&self, local_hours: f64, wind_m_s: f64, cloud: f64) -> bool {
        let day = (local_hours / 24.0).floor();
        // Counted from a Thursday: the third day is a Saturday.
        let (weekday, week) = (day.rem_euclid(7.0), (day / 7.0).floor());
        let is_day = self.every_day >= 0.5
            || ((2.0..4.0).contains(&weekday)
                && week.rem_euclid(self.every_weeks.round().max(1.0)) < 0.5);
        let since = local_hours.rem_euclid(24.0) - self.from_hour;
        self.enabled >= 0.5
            && is_day
            && (0.0..self.hours).contains(&since)
            && wind_m_s <= self.wind_most_m_s
            && cloud <= self.cloud_most
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_fly_without_a_leap_clear_of_one_another_and_of_the_sea() {
        let mut was: Vec<ShowPose> = (0..SHOW_PLANES).map(|one| show_pose(one, 0.0)).collect();
        let steps = (show_round_s() * 2.2 / 0.05) as u32;
        let mut highest = 0.0_f64;
        for step in 1..steps {
            let seconds = f64::from(step) * 0.05;
            let now: Vec<ShowPose> = (0..SHOW_PLANES)
                .map(|one| show_pose(one, seconds))
                .collect();
            for (one, (now, was)) in now.iter().zip(&was).enumerate() {
                let went_m = now.at.distance(was.at);
                let figure = show_figure(seconds);
                assert!(
                    (1.0..8.5).contains(&went_m),
                    "{one}: {went_m} m, {figure:?}"
                );
                assert!(now.at.y > 60.0, "{one} at {:?}", now.at);
                assert!(now.up.dot(was.up) > 0.97, "{one} turns over at {figure:?}");
                assert!(now.ahead.dot(now.up).abs() < 1e-9);
                assert!((now.up.length() - 1.0).abs() < 1e-9);
                highest = highest.max(now.at.y);
            }
            for one in 0..SHOW_PLANES {
                for other in 0..one {
                    let apart_m = now[one].at.distance(now[other].at);
                    let figure = show_figure(seconds);
                    assert!(apart_m > 9.0, "{one} and {other}: {apart_m} m, {figure:?}");
                }
            }
            was = now;
        }
        assert!((300.0..380.0).contains(&highest), "{highest}");
    }

    #[test]
    fn there_is_smoke_where_people_look() {
        let steps = (show_round_s() / 0.25) as u32;
        let poses: Vec<ShowPose> = (0..steps)
            .map(|step| show_pose(0, f64::from(step) * 0.25))
            .collect();
        let smoking = poses.iter().filter(|pose| pose.smokes);
        assert!(
            smoking
                .clone()
                .all(|pose| pose.at.x.abs() < 900.0 && pose.at.z.abs() < 1.0)
        );
        let share = smoking.count() as f64 / poses.len() as f64;
        assert!((0.2..0.45).contains(&share), "{share}");
    }

    #[test]
    fn it_is_held_at_one_weekend_of_some_and_in_good_weather() {
        let rules = AirShowRules::default();
        // 6 July 2024, a Saturday, is day 19,910.
        let saturday = 19_910.0 * 24.0;
        let weeks: Vec<bool> = (0..4)
            .map(|week| rules.is_on(saturday + f64::from(week) * 168.0 + 14.0, 3.0, 0.1))
            .collect();
        assert_eq!(weeks.iter().filter(|on| **on).count(), 1, "{weeks:?}");
        let often = AirShowRules {
            every_weeks: 1.0,
            ..rules
        };
        assert!(often.is_on(saturday + 14.0, 3.0, 0.1));
        assert!(often.is_on(saturday + 38.0, 3.0, 0.1), "on Sunday");
        assert!(!often.is_on(saturday + 62.0, 3.0, 0.1), "on Monday");
        assert!(!often.is_on(saturday + 16.0, 3.0, 0.1), "over");
        assert!(!often.is_on(saturday + 14.0, 15.0, 0.1), "in a gale");
        assert!(!often.is_on(saturday + 14.0, 3.0, 0.9), "under cloud");
    }
}
