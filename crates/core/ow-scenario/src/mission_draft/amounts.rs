//! How much of something a mission asks for or does, a step more or less at a time: what is
//! chosen from a list has no room for numbers to type.

use crate::{Effect, Goal, Happening, StuntKind};

/// How near counts as having come somewhere, in metres.
const NEAR_M: [f64; 7] = [3.0, 5.0, 8.0, 12.0, 20.0, 40.0, 80.0];
/// How far away from somebody is away, in metres.
const AWAY_M: [f64; 7] = [20.0, 40.0, 60.0, 80.0, 120.0, 200.0, 400.0];
/// How far to go on foot, in the water or at the wheel, in metres.
const FAR_M: [f64; 10] = [
    10.0, 25.0, 50.0, 100.0, 200.0, 400.0, 800.0, 1_500.0, 3_000.0, 5_000.0,
];
/// How long to stay or to wait, in seconds.
const WAIT_S: [f64; 22] = [
    1.0, 2.0, 5.0, 10.0, 15.0, 20.0, 30.0, 45.0, 60.0, 75.0, 90.0, 120.0, 150.0, 180.0, 240.0,
    300.0, 420.0, 600.0, 900.0, 1_200.0, 1_800.0, 3_600.0,
];
/// How fast to go, in kilometres per hour.
const FAST_KMH: [f64; 12] = [
    10.0, 20.0, 30.0, 40.0, 50.0, 60.0, 80.0, 100.0, 120.0, 150.0, 200.0, 300.0,
];
/// How often or how many.
const COUNT: [f64; 10] = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
/// How many cars to see through a junction.
const CARS: [f64; 8] = [5.0, 10.0, 15.0, 20.0, 30.0, 40.0, 60.0, 100.0];
/// How much money, in cents.
const CENTS: [f64; 11] = [
    100.0, 200.0, 500.0, 1_000.0, 2_000.0, 4_000.0, 6_000.0, 10_000.0, 20_000.0, 50_000.0,
    100_000.0,
];
/// Kilometres per hour in a metre per second.
const KMH: f64 = 3.6;
/// What two of a list are the same by, as a share: they come through text.
const SAME: f64 = 1e-6;

/// The next of a list from a value on, or the one before it. The value itself at either end.
pub(super) fn beside(list: &[f64], value: f64, more: bool) -> f64 {
    let slack = value.abs() * SAME;
    let next = if more {
        list.iter().find(|it| **it > value + slack)
    } else {
        list.iter().rev().find(|it| **it < value - slack)
    };
    next.copied().unwrap_or(value)
}

/// A goal that asks for a step more, or less. `None` where there is no more or less of it.
pub(super) fn step_goal(goal: Goal, more: bool) -> Option<Goal> {
    let mut goal = goal;
    let (value, list): (&mut f64, &[f64]) = match &mut goal {
        Goal::Reach { within_m, .. }
        | Goal::Arrive { within_m, .. }
        | Goal::Escort { within_m, .. } => (within_m, &NEAR_M),
        Goal::Near { for_s, .. }
        | Goal::Wait(for_s)
        | Goal::Sprint(for_s)
        | Goal::Seen { for_s, .. }
        | Goal::Defend { for_s, .. } => (for_s, &WAIT_S),
        Goal::Far { beyond_m, .. } => (beyond_m, &AWAY_M),
        Goal::Jump(count)
        | Goal::Have(count)
        | Goal::Score(count)
        | Goal::Stunt(StuntKind::Flips, count) => (count, &COUNT),
        Goal::Direct { cars, .. } => (cars, &CARS),
        Goal::Travel(m) | Goal::Swim(m) | Goal::Drive(m) | Goal::Ride(_, m) | Goal::Stunt(_, m) => {
            (m, &FAR_M)
        }
        Goal::Speed(m_s) => {
            *m_s = beside(&FAST_KMH, *m_s * KMH, more) / KMH;
            return Some(goal);
        }
        Goal::Look(_)
        | Goal::Enter
        | Goal::Exit
        | Goal::Script
        | Goal::Talk(_)
        | Goal::Harm(_)
        | Goal::Disheartened(_)
        | Goal::Photo(_)
        | Goal::Repair(_)
        | Goal::Ruined(_)
        | Goal::Leads(_)
        | Goal::Try
        | Goal::Tasks(_)
        | Goal::Take(_) => return None,
    };
    *value = beside(list, *value, more);
    Some(goal)
}

/// Has something be done a step more, or less. Returns whether there is more or less of it.
pub(super) fn step_effect(effect: &mut Effect, more: bool) -> bool {
    match effect {
        Effect::Pay(cents) => {
            let sign = cents.signum();
            *cents = sign * beside(&CENTS, cents.unsigned_abs() as f64, more) as i64;
        }
        Effect::Give(_, count) | Effect::Take(_, count) => {
            *count = beside(&COUNT, f64::from(*count), more) as u32;
        }
        Effect::Score(points) => {
            *points = beside(&COUNT, *points as f64, more) as i64;
        }
        Effect::Hour(hour) => {
            let by = if more { 1.0 } else { -1.0 };
            *hour = (*hour + by).rem_euclid(24.0);
        }
        Effect::Happen(happening) => {
            let Some(size) = happening.size() else {
                return false;
            };
            let (.., step) = happening.sizes();
            let size = if more { size + step } else { size - step };
            *happening = Happening::of_size(*happening, size);
        }
        _ => return false,
    }
    true
}
