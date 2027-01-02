//! The headless check of a mission in which somebody is brought home under the player's
//! protection.
//!
//! An automatic player goes through it twice: once it keeps those who are after her from a woman
//! on her way home, and once it stands by until it is too much for her.

use super::mission_deeds::attempted;
use super::{Coast, expect};
use ow_port_physics::PhysicsPort;

/// The places of the mission, in metres east and north of the start: whoever asks to be brought
/// home, where that is, and where two men come from who are after her.
const PLACES_M: [(f64, f64); 4] = [(-6.0, 8.0), (-70.0, 90.0), (-30.0, 60.0), (-60.0, 50.0)];

/// The mission: `{A}`, `{B}` and so on stand for its places.
const HOME: &str = "scenario walk-home\ntitle The way home\n\
    cast ada {A} 180 | Ada Fennimore\n\
    cast vin {C} 180 later | Vin Marsh\n\
    cast moe {D} 180 later | Moe Tranter\n\
    step talk ada | Talk to Ada.\n\
    say There are two men who do not leave me alone. Walk me home?\n\
    answer Stay close to me.\ndo follow ada\ndo come vin\ndo menace vin ada\n\
    do come moe\ndo menace moe ada\n\
    stage way\nstep escort ada {B} 6 | Bring Ada home safely.\nthen home\n\
    way turned-back disheartened ada\n\
    end home | Ada waves from her window.\n\
    end turned-back | Ada runs back to where the people are.\n";

/// The endings of the mission: with her at home, and with her frightened away.
pub const MISSION_ESCORT: [&str; 2] = ["home", "turned-back"];

/// Goes through the mission to one of its endings, one of [`MISSION_ESCORT`], on the adapter
/// `physics` makes. Returns how long it took, in seconds, or says what went wrong.
pub fn check_mission_escort(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
    ending: &str,
) -> Result<f64, String> {
    let coast = Coast::with_crossroads()?;
    let seen = attempted((HOME, &PLACES_M), &coast, ending, physics())?;
    let ended = seen.ended.as_ref();
    let (at_s, ended) = ended.ok_or_else(|| format!("no ending {ending}: {seen:?}"))?;
    expect(ended == ending && seen.failures.is_empty(), || {
        format!("sought {ending}: {seen:?}")
    })?;
    Ok(*at_s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    fn took_s(ending: &str) -> f64 {
        check_mission_escort(|| Box::new(NullPhysics::new()), ending).unwrap()
    }

    #[test]
    fn somebody_is_brought_home_past_those_who_are_after_her() {
        assert!(took_s(MISSION_ESCORT[0]) > 12.0);
    }

    #[test]
    fn nobody_goes_on_who_is_frightened_out_of_all_heart() {
        assert!(took_s(MISSION_ESCORT[1]) > 15.0);
    }
}
