//! The headless check of what lies below the ground.
//!
//! The same player digs on ground of four kinds. Sand comes out faster than clay. Over rock
//! the spade stops where the soil ends, which is heard and told, and the rock shows at the
//! bottom of the hole. The digger breaks up mudstone that stops a spade, and hard rock stops
//! it too.

use super::dig::hold_the_spade;
use super::machines::dig_to_the_end;
use super::medics::count;
use super::strike::resource;
use super::{Coast, Session, expect};
use crate::play::{DigWatch, NoiseWatch};
use ow_destruction::Material;
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, StandIn};
use ow_sound::NoiseKind;
use ow_terrain::Formation;

/// For how long the player digs on each ground, in seconds.
const DIGS_FOR_S: u32 = 16;
/// How much a spadeful is, in litres; over rock it is more, to come to it sooner.
const SPADEFUL_L: f64 = 24.0;
/// How often they try to, in seconds.
const STRIKES_EVERY_S: f64 = 0.1;

/// What the check of what lies below the ground measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GroundBelowReport {
    /// How many spadefuls of sand, and how many of clay, came out in the same time.
    pub sand: u32,
    /// See `sand`.
    pub clay: u32,
    /// How deep the spade got over slate, in metres, and how deep the soil is there.
    pub stopped_m: f64,
    /// See `stopped_m`.
    pub soil_m: f64,
    /// How deep the digger got in mudstone and in slate, in metres.
    pub broke_m: f64,
    /// See `broke_m`.
    pub scraped_m: f64,
}

/// Has the player dig in one place on ground that is all `formation`, `spadeful_l` litres at a time, and returns what came of
/// it, the last that they were told, and the session.
fn dig_on(
    physics: Box<dyn PhysicsPort>,
    formation: Formation,
    spadeful_l: f64,
) -> Result<(DigWatch, String, Session), String> {
    let coast = Coast::new()?.over(formation)?;
    let mut session = Session::start(physics, coast, |config| {
        config.carries = vec![("spade".to_owned(), 1)];
        for (rule, value) in [
            ("dig.most_l", 2_000.0),
            ("dig.spadeful_l", spadeful_l),
            ("dig.find_share", 0.0),
            ("dig.fossil_share", 0.0),
            ("economy.starter_gear", 0.0),
            ("ecology.plants", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    hold_the_spade(&mut session)?;
    for _ in 0..(f64::from(DIGS_FOR_S) / STRIKES_EVERY_S) as u32 {
        session.set(|input| input.strike_presses += 1);
        session.run("digging", STRIKES_EVERY_S)?;
    }
    let told = session.status().prompt;
    Ok((resource(&session), told, session))
}

/// Digs on what `physics` makes and reports how it went, or says what went wrong.
pub fn check_ground_below(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<GroundBelowReport, String> {
    let (sand, _, session) = dig_on(physics(), Formation::Sand, SPADEFUL_L)?;
    expect(
        count(&session, StandIn::LowerSoil) == 0 && count(&session, StandIn::RockFloor) == 0,
        || "something else shows in a hole that is all sand".to_owned(),
    )?;
    drop(session);
    let (clay, _, session) = dig_on(physics(), Formation::OldFan, SPADEFUL_L)?;
    expect(sand.spadefuls > clay.spadefuls + 3, || {
        format!("sand is as hard to dig in as clay: {sand:?}, {clay:?}")
    })?;
    expect(count(&session, StandIn::LowerSoil) == 1, || {
        format!("no clay shows in the hole: {clay:?}")
    })?;
    drop(session);

    let (slate, told, session) = dig_on(physics(), Formation::Slate, 4.0 * SPADEFUL_L)?;
    let (below, stopped_m) = *slate.below.first().ok_or("there is no hole over slate")?;
    let soil_m = below.soil_m();
    expect((stopped_m - soil_m).abs() < 0.02 && slate.rang > 0, || {
        format!("the spade does not stop at the rock: {slate:?}")
    })?;
    expect(told.contains("slate"), || {
        format!("the player is not told of the rock: {told:?}")
    })?;
    expect(count(&session, StandIn::RockFloor) == 1, || {
        "no rock shows at the bottom of the hole".to_owned()
    })?;
    let rings = NoiseKind::Struck(Material::Steel, Material::Masonry);
    let heard = resource::<NoiseWatch>(&session).made.get(&rings).copied();
    expect(heard.is_some_and(|times| times > 0), || {
        "the rock is not heard".to_owned()
    })?;
    drop(session);

    let (broke_m, _) = dig_to_the_end(physics(), Formation::Mudstone)?;
    let (scraped_m, told) = dig_to_the_end(physics(), Formation::Slate)?;
    expect(told.contains("scrapes on slate"), || {
        format!("whoever works the digger is not told of the rock: {told:?}")
    })?;
    expect(broke_m > scraped_m + 0.05, || {
        format!("mudstone stops the digger as slate does: {broke_m:.2} m, {scraped_m:.2} m")
    })?;
    Ok(GroundBelowReport {
        sand: sand.spadefuls,
        clay: clay.spadefuls,
        stopped_m,
        soil_m,
        broke_m,
        scraped_m,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn sand_is_dug_sooner_than_clay_and_rock_stops_a_spade() {
        let report = check_ground_below(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.sand > 2 * report.clay.min(6), "{report:?}");
    }
}
