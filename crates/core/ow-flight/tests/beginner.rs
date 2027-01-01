//! Landings by a beginner with a keyboard, counted.
//!
//! The pilot here sees everything a third of a second late and not quite as it is, decides four
//! times a second, and has only keys, each pressed all the way or not at all. They come in from
//! the end of a runway a little off the line, in a wind, and try to set the aeroplane down. Out
//! of every ten landings most should come off with the steady hand, and it has to be worth
//! having.

use ow_flight::{
    Aeroplanes, FLAPS_FULL, FlightControls, Flyer, PlaneMake, Rigging, SteadyRules, heading_of,
};
use ow_math::{DVec3, SeededRng, wrap_angle};
use ow_nature::Aloft;
use std::collections::VecDeque;

const DT: f64 = 1.0 / 60.0;
/// How many landings are tried each way.
const TRIES: u64 = 40;
/// How late the pilot sees everything, in steps of a sixtieth of a second.
const LATE_STEPS: usize = 20;
/// How long it takes until they decide anew, in seconds.
const DECIDES_S: f64 = 0.25;
/// The runway: how long it is ahead of its near end and how far it reaches to each side, in
/// metres.
const RUNWAY_M: (f64, f64) = (1_067.0, 23.0);
/// How much they come down for each metre along, and how far past the near end they aim.
const GLIDES: f64 = 0.06;
const AIMS_M: f64 = 200.0;
/// The steepest lean with which a wing tip stays clear of the ground, in radians.
const LEANS_RAD: f64 = 0.45;
/// How fast a held key moves the lever of the engines, per second.
const LEVER_PER_S: f64 = 0.6;

/// What the pilot sees. The runway begins at the origin and goes toward -Z.
#[derive(Clone, Copy)]
struct Seen {
    at: DVec3,
    /// Height of the wheels over the ground, in metres.
    clear_m: f64,
    climb_m_s: f64,
    speed_m_s: f64,
    course_rad: f64,
    bank_rad: f64,
    on_ground: bool,
}

/// A key, or a pair of them, held one way or the other until a time in seconds.
#[derive(Default, Clone, Copy)]
struct Key {
    way: f64,
    until_s: f64,
}

impl Key {
    fn press(&mut self, way: f64, now_s: f64, for_s: f64) {
        *self = Self {
            way: way.signum(),
            until_s: now_s + for_s,
        };
    }

    fn held(&self, now_s: f64) -> f64 {
        if now_s < self.until_s { self.way } else { 0.0 }
    }
}

/// The keys for the nose, the wings and the engines.
#[derive(Default)]
struct Keys {
    nose: Key,
    wings: Key,
    lever: Key,
}

/// What the pilot decides to press, from what they see and how wrong they see it.
fn decide(keys: &mut Keys, seen: &Seen, now_s: f64, is_jet: bool, off: (f64, f64, f64)) {
    let (height_off, climb_off, course_off) = off;
    let (approach_m_s, flares_m, turns) = if is_jet {
        (60.0, 9.0, 1.0)
    } else {
        (30.0, 6.0, 1.5)
    };
    let high = seen.clear_m * height_off;
    let wanted = (-seen.at.x / 400.0 * turns).clamp(-0.35, 0.35);
    if seen.on_ground {
        let wanted = (-seen.at.x / 80.0).clamp(-0.1, 0.1);
        let turn = wanted - seen.course_rad;
        if turn.abs() > 0.02 {
            keys.wings.press(turn, now_s, 0.1);
        }
    } else {
        let should_be = (seen.at.z + AIMS_M).max(1.0) * GLIDES;
        let climb = if high < flares_m {
            -1.2
        } else {
            -GLIDES * seen.speed_m_s + ((should_be - high) * 0.15).clamp(-3.0, 3.0)
        };
        let more = climb - (seen.climb_m_s + climb_off);
        if more.abs() > 1.0 {
            keys.nose
                .press(more, now_s, (more.abs() * 0.08).clamp(0.15, 0.6));
        }
        let turn = wrap_angle(wanted - seen.course_rad + course_off);
        let lean = (turn * 1.8).clamp(-0.45, 0.45) - seen.bank_rad;
        if lean.abs() > 0.08 {
            keys.wings
                .press(lean, now_s, (lean.abs() * 0.9).clamp(0.12, 0.5));
        }
    }
    let faster = approach_m_s - seen.speed_m_s;
    if seen.on_ground || high < flares_m {
        keys.lever.press(-1.0, now_s, 0.5);
    } else if faster.abs() > 2.0 {
        keys.lever
            .press(faster, now_s, (faster.abs() * 0.04).min(0.4));
    }
}

/// One landing. `Err` says what went wrong with it.
fn land(make: PlaneMake, seed: u64, steady: Option<SteadyRules>) -> Result<(), String> {
    let mut rng = SeededRng::new(seed);
    let mut between = |low: f64, high: f64| low + (high - low) * rng.next_f64();
    let planes = Aeroplanes::default();
    let is_jet = make == PlaneMake::Jet;
    let (from_m, speed_m_s) = if is_jet {
        (3_500.0, 75.0)
    } else {
        (1_800.0, 38.0)
    };
    let high_m = from_m * GLIDES * between(0.8, 1.2);
    let heading_rad = between(-0.12, 0.12);
    let mut flyer = Flyer::new(
        DVec3::new(between(-150.0, 150.0), high_m, from_m),
        DVec3::new(heading_rad.sin(), 0.0, -heading_rad.cos()) * speed_m_s,
        heading_rad,
    );
    let (blows, toward) = (between(0.0, 5.0), between(0.0, std::f64::consts::TAU));
    let wind = DVec3::new(toward.sin(), 0.0, toward.cos()) * blows;
    let mut lever = 0.45;
    let mut rigging = Rigging {
        flaps: FLAPS_FULL,
        runs: lever,
        ..Rigging::default()
    };
    let (mut keys, mut seen) = (Keys::default(), VecDeque::new());
    let (mut on_ground, mut decides_s) = (false, 0.0);
    for step in 0..(400.0 / DT) as u32 {
        let now_s = f64::from(step) * DT;
        let stands_m = planes.stands_m(make, &rigging);
        let clear_m = flyer.position.y - stands_m;
        seen.push_back(Seen {
            at: flyer.position,
            clear_m,
            climb_m_s: flyer.velocity.y,
            speed_m_s: flyer.velocity.length(),
            course_rad: if on_ground {
                flyer.heading_rad
            } else {
                heading_of(flyer.velocity).unwrap_or(flyer.heading_rad)
            },
            bank_rad: flyer.bank_rad,
            on_ground,
        });
        if now_s >= decides_s {
            decides_s += DECIDES_S;
            let off = (
                between(0.75, 1.25),
                between(-1.5, 1.5),
                between(-0.03, 0.03),
            );
            decide(&mut keys, &seen[0], now_s, is_jet, off);
        }
        if seen.len() > LATE_STEPS {
            seen.pop_front();
        }
        let pulls = keys.lever.held(now_s);
        lever = (lever + pulls * LEVER_PER_S * DT).clamp(0.0, 1.0);
        rigging.step(
            DT,
            make,
            (&planes.flaps, &planes.jet),
            flyer.velocity.length(),
            lever,
        );
        let controls = FlightControls {
            // What the game makes of the keys for the nose.
            pitch: 0.6 * keys.nose.held(now_s),
            roll: keys.wings.held(now_s),
            throttle: rigging.runs,
            brake: if pulls < 0.0 && lever <= 0.0 {
                1.0
            } else {
                0.0
            },
            steady,
        };
        let sheltered = if on_ground {
            0.0
        } else {
            (clear_m / 10.0).clamp(0.3, 1.0)
        };
        let air = Aloft::on_earth(wind * sheltered, 1.2);
        let wing = planes.wing(make, &rigging, false);
        let leant_rad = flyer.bank_rad;
        let report = flyer.step(DT, &wing, &controls, &air, Some(stands_m));
        on_ground = report.on_ground;
        if let Some(sinks) = report.touchdown_m_s {
            if sinks > planes.of(make).safe_touchdown_m_s {
                return Err(format!("hard, at {sinks:.1} m/s"));
            }
            if leant_rad.abs() > LEANS_RAD {
                return Err(format!("leaning {leant_rad:.2} rad"));
            }
        }
        let at = flyer.position;
        let is_off = at.x.abs() > RUNWAY_M.1 || at.z > 0.0 || at.z < -RUNWAY_M.0;
        if on_ground && is_off {
            return Err(format!("off the runway at {at:?}"));
        }
        if on_ground && flyer.velocity.length() < 1.0 {
            return Ok(());
        }
    }
    Err("never down".to_owned())
}

/// How many of ten landings come off, and what went wrong with the others.
fn out_of_ten(make: PlaneMake, steady: Option<SteadyRules>) -> (f64, Vec<String>) {
    let wrong: Vec<String> = (1..=TRIES)
        .filter_map(|seed| land(make, seed, steady).err())
        .collect();
    (10.0 - 10.0 * wrong.len() as f64 / TRIES as f64, wrong)
}

#[test]
fn a_beginner_lands_nine_times_out_of_ten_with_the_steady_hand() {
    for make in [PlaneMake::Light, PlaneMake::Jet] {
        let (with, wrong) = out_of_ten(make, Some(SteadyRules::default()));
        let (without, _) = out_of_ten(make, None);
        println!("{make:?}: {with} of ten with the steady hand, {without} without");
        assert!(with >= 9.0, "{make:?}: {with} of ten, {wrong:?}");
        assert!(with >= without + 0.5, "{make:?}: {with} and {without}");
    }
}
