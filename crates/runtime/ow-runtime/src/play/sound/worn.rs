//! What is heard of a vehicle that has been knocked about: parts that hang loose and knock, and
//! those that drag on the road.

use super::mixer::Sounding;
use super::own::with_speed;
use ow_session::{Appearance, ReplicatedEntity};
use ow_sound::Recipe;
use ow_vehicles::{Build, Held, bike_part, car_part};

/// Slower than this nothing knocks or drags, in metres per second.
const MOVES_FROM_M_S: f32 = 0.6;
/// How much louder both are for ten times the speed, in decibels. What drags is no louder
/// past the speed its sound was made for: the driver has to live with it, and hear the road.
const DRAGS_DB_TENFOLD: f32 = 20.0;
const KNOCKS_DB_TENFOLD: f32 = 16.0;
/// The speed panels knock as they do in the sound at, in metres per second.
const KNOCKS_AT_M_S: f32 = 10.0;
/// A bare rim or the frame bears the vehicle's weight on the road: how much louder that is
/// than a bumper, in decibels, and how much lower.
const RIM_DB: f32 = 5.0;
const RIM_PITCH: f32 = 0.72;

/// How the parts of a vehicle sound while it moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Heard {
    /// How many hang loose and knock.
    knock: usize,
    /// Whether one drags on the road.
    drags: bool,
    /// Whether it goes on something other than its wheels.
    on_rim: bool,
}

fn heard(build: Build, parts: ow_vehicles::Parts) -> Heard {
    let is_wheel = |number: usize| match build {
        Build::Car => number >= car_part::WHEELS,
        Build::Motorcycle => [bike_part::FRONT_WHEEL, bike_part::REAR_WHEEL].contains(&number),
        _ => false,
    };
    let hangs_low = |number: usize| match build {
        Build::Car => [car_part::FRONT_BUMPER, car_part::REAR_BUMPER].contains(&number),
        Build::Motorcycle => number == bike_part::EXHAUST,
        _ => false,
    };
    let loose: Vec<usize> = parts.that_are(Held::Loose).collect();
    Heard {
        knock: loose.iter().filter(|it| !hangs_low(**it)).count(),
        drags: loose.iter().any(|it| hangs_low(*it)),
        on_rim: parts.that_are(Held::Off).any(is_wheel),
    }
}

/// The sounds of what hangs loose or drags on a vehicle that goes so fast, in metres per
/// second, each with a word for it.
pub(super) fn worn(
    entity: &ReplicatedEntity,
    speed_m_s: f32,
) -> impl Iterator<Item = (&'static str, Sounding)> + use<> {
    let heard = match &entity.appearance {
        Appearance::Figure { kind, dents, .. } if speed_m_s > MOVES_FROM_M_S => kind
            .build()
            .map_or_else(Heard::default, |build| heard(build, dents.parts())),
        _ => Heard::default(),
    };
    let scrape = Recipe::Scrape;
    let fast = with_speed(scrape, speed_m_s, DRAGS_DB_TENFOLD).min(0.0);
    let pitch = (speed_m_s / scrape.made_at()).powf(0.2).clamp(0.6, 1.25);
    let drags = Sounding::here(scrape).louder(fast).pitched(pitch);
    let rim = drags.louder(RIM_DB).pitched(pitch * RIM_PITCH);
    let more_db = 10.0 * (heard.knock.max(1) as f32).log10();
    let knocks_db = (speed_m_s / KNOCKS_AT_M_S).log10() * KNOCKS_DB_TENFOLD + more_db;
    let knocks = Sounding::here(Recipe::Clatter)
        .louder(knocks_db)
        .pitched((speed_m_s / KNOCKS_AT_M_S).powf(0.3).clamp(0.6, 1.4));
    [
        ("rim", rim, heard.on_rim),
        ("drags", drags, heard.drags),
        ("knocks", knocks, heard.knock > 0),
    ]
    .into_iter()
    .filter(|(.., is_heard)| *is_heard)
    .map(|(what, sounding, _)| (what, sounding))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_vehicles::Parts;

    #[test]
    fn a_bumper_drags_a_door_knocks_and_a_wheel_that_is_off_is_missed() {
        let of = |number: usize, held: Held| heard(Build::Car, Parts::WHOLE.with(number, held));
        assert_eq!(heard(Build::Car, Parts::WHOLE), Heard::default());
        assert!(of(car_part::FRONT_BUMPER, Held::Loose).drags);
        assert_eq!(of(car_part::FRONT_BUMPER, Held::Off), Heard::default());
        assert_eq!(of(car_part::LEFT_DOOR, Held::Loose).knock, 1);
        assert!(of(car_part::WHEELS + 2, Held::Off).on_rim);
        let wing = Parts::WHOLE.with(0, Held::Loose);
        assert_eq!(heard(Build::Aeroplane, wing).knock, 1);
    }
}
