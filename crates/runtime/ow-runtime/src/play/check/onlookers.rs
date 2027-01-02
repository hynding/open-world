//! The headless check of people who stop to look on.
//!
//! A tree burns not far from the made-up footpath. People who pass stop on their side of
//! it, out of its heat, and some film it with their phones. Once it is over they go on, and
//! with the rule off nobody stops.

use super::medics::count;
use super::strike::resource;
use super::{BACK_PATH_NORTH_M, Coast, Session, expect};
use crate::play::{Ignite, StreetWatch};
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, StandIn};
use ow_weather::WeatherKind;

/// How far beyond the footpath the middle of the grove is, in metres.
const GROVE_BEYOND_M: f64 = 20.0;
/// How long the fire is watched for, in seconds.
const WATCH_S: u32 = 60;
/// How long a tonne of the readiest fuel burns in the check, in seconds.
const BURN_SECONDS: f64 = 25.0;
/// How long after the last tree is out everybody has gone on, in seconds.
const GONE_WITHIN_S: u32 = 150;

/// What the check of onlookers measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OnlookersReport {
    /// The most who looked on at once.
    pub most: usize,
    /// The most who held a phone up at once.
    pub filming: usize,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// Sets fire to a tree beside the footpath in a session with onlookers, or without.
fn burn(physics: Box<dyn PhysicsPort>, onlookers: f64) -> Result<Session, String> {
    let mut coast = Coast::with_town()?;
    coast.footpath_north_m = Some(BACK_PATH_NORTH_M);
    coast.grove_north_m = Some(BACK_PATH_NORTH_M + GROVE_BEYOND_M);
    let mut session = Session::start(physics, coast, |config| {
        for (rule, value) in [
            ("traffic.density", 0.0),
            ("traffic.parked_share", 0.0),
            ("street.buskers", 0.0),
            ("street.markets", 0.0),
            ("street.concerts", 0.0),
            ("street.films", 0.0),
            ("street.onlookers", onlookers),
            ("street.onlooker_share", 0.9),
            ("street.onlooks_least_s", 90.0),
            // Few live on the made-up street: they see it from all along it.
            ("street.onlooks_within_m", 90.0),
            ("weather.fixed", f64::from(WeatherKind::Clear.number())),
            ("fire.burn_seconds", BURN_SECONDS),
            ("time.fixed_hour", 12.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("the world settling", 2.0)?;
    let at = session.coast.place(0.0, BACK_PATH_NORTH_M + GROVE_BEYOND_M);
    let server = session.simulation.server_mut().ok_or("no server half")?;
    let world = server.world_mut();
    world.insert_resource(Ignite { at, within_m: 12.0 });
    Ok(session)
}

/// Has a tree burn near people on the engine `physics` makes and reports who looked on,
/// or says what went wrong.
pub fn check_onlookers(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<OnlookersReport, String> {
    let mut session = burn(physics(), 1.0)?;
    let (mut most, mut filming, mut shown) = (0, 0, 0);
    for _ in 0..WATCH_S {
        session.run("the fire", 1.0)?;
        let watch: StreetWatch = resource(&session);
        most = most.max(watch.onlookers);
        filming = filming.max(watch.filming);
        shown = shown.max(count(&session, StandIn::Filming));
    }
    expect(most >= 2 && filming >= 1 && shown == filming, || {
        format!("{most} looked on, {filming} filmed and {shown} were seen to")
    })?;
    let mut waited_s = 0;
    while resource::<StreetWatch>(&session).onlookers > 0 {
        expect(waited_s < GONE_WITHIN_S, || {
            "people still look on after the fire".to_owned()
        })?;
        session.run("the fire burning out", 1.0)?;
        waited_s += 1;
    }
    let frames = session.frames;

    let mut without = burn(physics(), 0.0)?;
    without.run("a fire nobody looks at", 20.0)?;
    let watch: StreetWatch = resource(&without);
    expect(watch.looked_on == 0, || {
        format!("somebody stopped though nobody should: {watch:?}")
    })?;
    Ok(OnlookersReport {
        most,
        filming,
        frames: frames + without.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn people_stop_and_film_a_fire_on_the_null_engine() {
        let report = check_onlookers(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.most >= 2, "{report:?}");
    }
}
