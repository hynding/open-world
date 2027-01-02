//! The headless check of people on the street who are somebody: they turn to what happens near
//! them, what they say to each other can be overheard, and they know a player again.

use super::company::talk_to_someone;
use super::medics::count;
use super::strike::resource;
use super::town::{choice_for, choose};
use super::{Coast, Session, expect};
use crate::play::{DailyWatch, LeakGas, OverheardWatch, ReactionWatch};
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, SaveGame, StandIn};
use ow_weather::WeatherKind;

/// How long gas gathers until it goes off where it is lit, in seconds.
const GATHERS_S: f64 = 1.0;
/// How long two people on the street have to come by who talk, in seconds.
const TALKS_WITHIN_S: f64 = 240.0;
/// What people do with their hands who see something blow up.
const GESTURES: [StandIn; 4] = [
    StandIn::Startled,
    StandIn::Covering,
    StandIn::Pointing,
    StandIn::Gasping,
];

/// What the check of people who live measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LivingReport {
    /// How many turned to the blast.
    pub reacted: u32,
    /// The most who had their hands up, or pointed, at once.
    pub gesturing: usize,
    /// How many lines two people said to each other that the player read.
    pub heard: u32,
    /// How many times whoever was asked had met the player, as the save has it.
    pub met: u32,
    /// How many frames the session took.
    pub frames: u32,
}

/// Has something blow up, people talk, and the player come back to somebody on `physics`, and
/// reports how it went, or says what went wrong.
pub fn check_living(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<LivingReport, String> {
    let mut session = Session::start(physics(), Coast::with_town()?, |config| {
        for (rule, value) in [
            ("blast.gathers_after_s", GATHERS_S * 0.5),
            ("blast.full_after_s", GATHERS_S),
            ("blast.knocks_kpa", 1_000.0),
            ("gas.lights_a_minute", 0.0),
            ("brigade.enabled", 0.0),
            ("emergency.calls_an_hour", 0.0),
            ("weather.fixed", f64::from(WeatherKind::Clear.number())),
            ("traffic.density", 0.0),
            ("traffic.parked_share", 0.0),
            ("time.fixed_hour", 12.6),
            // Everybody knows everybody, and is heard from the other side of the street.
            ("daily.knows_share", 1.0),
            ("living.overheard_within_m", 60.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;

    // Who stops to talk says something, and it can be read.
    let mut waited_s = 0.0;
    while resource::<OverheardWatch>(&session).heard < 2 {
        session.run("people meeting", 1.0)?;
        waited_s += 1.0;
        let daily: DailyWatch = resource(&session);
        let watch: OverheardWatch = resource(&session);
        expect(waited_s < TALKS_WITHIN_S, || {
            format!("nobody is overheard: {watch:?}, {daily:?}")
        })?;
    }
    let heard = resource::<OverheardWatch>(&session).heard;

    // Somebody who is spoken to again knows the player.
    talk_to_someone(&mut session)?;
    let met = session.status();
    let first = met.panel.clone();
    let said = choose(&mut session, choice_for(&met, "How are you")?)?;
    expect(
        said.panel.len() >= first.len() && said.panel != first,
        || format!("they do not say how they are: {first:?}, {said:?}"),
    )?;
    choose(&mut session, 0)?;
    session.run("the game being kept", 3.0)?;
    let save: SaveGame = resource(&session);
    let met = save.met.iter().map(|met| met.times).max().unwrap_or(0);
    expect(met >= 1, || "nobody remembers the player".to_owned())?;

    // What blows up has those near it start back, cover their heads or point.
    for what in [LeakGas::Leak, LeakGas::Light] {
        let server = session.simulation.server_mut().ok_or("no server half")?;
        server.world_mut().insert_resource(what);
        session.run("gas gathering", GATHERS_S * 2.0)?;
    }
    let mut gesturing = 0;
    for _ in 0..20 {
        gesturing = gesturing.max(GESTURES.map(|kind| count(&session, kind)).iter().sum());
        session.run("people turning to it", 0.1)?;
    }
    let watch: ReactionWatch = resource(&session);
    expect(
        watch.happened >= 1 && watch.reacted >= 1 && gesturing >= 1,
        || format!("nobody turns to a blast: {watch:?}, {gesturing} with their hands up"),
    )?;
    Ok(LivingReport {
        reacted: watch.reacted,
        gesturing,
        heard,
        met,
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn people_turn_to_what_happens_talk_and_know_the_player_again() {
        let report = check_living(|| Box::new(NullPhysics::new())).unwrap();
        eprintln!("{report:?}");
    }
}
