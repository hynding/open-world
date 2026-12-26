//! The headless check of fishing.
//!
//! A player with a rod walks down the beach, is offered a cast only
//! when facing water deep enough, casts, waits for a bite and lands a
//! fish of the surf. A second cast is left alone and the fish gets
//! off; a third is reeled in by walking away. A player without a rod
//! is offered nothing, and neither is one in the middle of a pier's
//! deck, who would be fishing through its planks.

use super::traversal::walk_to;
use super::{Coast, DECK_M, Session, expect};
use crate::play::FishingWatch;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;
use ow_wildlife::{Fish, FishingRules};

/// Where the angler stands: metres east and north of the start, on the
/// sand a few metres above the water's edge.
const STAND_AT_M: (f64, f64) = (0.0, -64.0);

/// Where the middle of the pier's deck is, in metres north of the start:
/// over the water.
const PIER_NORTH_M: f64 = -90.0;
/// Where the angler stands at the pier's edge, in metres north of the
/// start.
const PIER_EDGE_NORTH_M: f64 = -107.0;

/// What the check of fishing measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FishingReport {
    /// How deep the water was under the first cast, in metres.
    pub depth_m: f64,
    /// How long the first bite took to come, in seconds.
    pub waited_s: f64,
    /// What was landed.
    pub fish: Fish,
    /// How long it was, in centimetres.
    pub length_cm: f64,
    /// How many casts were made.
    pub casts: u32,
    /// How many fish got off.
    pub missed: u32,
    /// How many frames the session took.
    pub frames: u32,
}

fn fishing(session: &Session) -> FishingWatch {
    session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<FishingWatch>())
        .copied()
        .unwrap_or_default()
}

/// Waits for a fish to bite and says how long it took, in seconds.
fn bite(session: &mut Session, rules: &FishingRules) -> Result<f64, String> {
    let mut waited = 0.0;
    while fishing(session).biting == 0 {
        session.run("waiting for a bite", 0.1)?;
        waited += 0.1;
        expect(waited <= rules.bite_within_s + 1.0, || {
            format!("no fish bit in {waited:.0} s: {:?}", fishing(session))
        })?;
    }
    Ok(waited)
}

/// Fishes from the beach on the adapter `physics` makes and reports how it went, or says
/// what went wrong.
pub fn check_fishing(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<FishingReport, String> {
    use PlayerActivity::OnFoot;
    let rules = FishingRules::default();
    let mut session = Session::start(physics(), Coast::new()?, |config| {
        config.set_local_hour(12.0);
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    session.run("looking about", 0.5)?;
    let inland = session.status().prompt;
    expect(!inland.contains("cast"), || {
        format!("a cast is offered far from the water: {inland:?}")
    })?;

    // Down the beach, facing the sea.
    walk_to(
        &mut session,
        "walking down the beach",
        STAND_AT_M,
        1.0,
        40.0,
    )?;
    session.run("standing on the sand", 0.5)?;
    let offered = session.status().prompt;
    expect(offered.contains("cast"), || {
        format!("no cast is offered facing the sea with a rod: {offered:?}")
    })?;

    // A cast, a bite and a fish.
    session.set(|input| input.use_presses += 1);
    session.run("casting", 0.3)?;
    let cast = fishing(&session);
    expect(cast.casts == 1 && cast.lines_out == 1, || {
        format!("the line is not in the water: {cast:?}")
    })?;
    expect(
        cast.last_depth_m >= rules.least_depth_m && cast.last_depth_m < 3.0,
        || format!("the cast came down in {:.2} m of water", cast.last_depth_m),
    )?;
    let waiting = session.status().prompt;
    expect(waiting.contains("cast") || waiting.contains("reel"), || {
        format!("the player was not told the line is out: {waiting:?}")
    })?;
    let waited_s = bite(&mut session, &rules)?;
    expect(waited_s + 0.5 >= rules.bite_after_s, || {
        format!("a fish bit after only {waited_s:.1} s at midday")
    })?;
    session.run("seeing the bite", 0.2)?;
    let bitten = session.status().prompt;
    expect(bitten.contains("bite"), || {
        format!("the player was not told of the bite: {bitten:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.run("striking", 0.3)?;
    let landed = fishing(&session);
    let caught = landed.last.ok_or("nothing was landed")?;
    expect(landed.landed == 1 && landed.lines_out == 0, || {
        format!("the fish was not landed: {landed:?}")
    })?;
    expect(
        matches!(caught.fish, Fish::Surfperch | Fish::Corbina),
        || format!("a {} came out of the surf", caught.fish.name()),
    )?;
    let told = session.status().prompt;
    expect(told.contains(caught.fish.name()), || {
        format!("the player was not told what they landed: {told:?}")
    })?;

    // A fish left alone gets off.
    session.set(|input| input.use_presses += 1);
    session.run("casting again", 0.3)?;
    bite(&mut session, &rules)?;
    session.run("doing nothing", rules.strike_s + 0.5)?;
    let lost = fishing(&session);
    expect(
        lost.missed == 1 && lost.landed == 1 && lost.lines_out == 0,
        || format!("the fish left alone did not get off: {lost:?}"),
    )?;

    // Walking off reels the line in, and nothing is offered inland.
    session.set(|input| input.use_presses += 1);
    session.run("casting a third time", 0.3)?;
    expect(fishing(&session).lines_out == 1, || {
        "the third cast did not go out".to_owned()
    })?;
    walk_to(&mut session, "walking back up", (0.0, -40.0), 1.0, 30.0)?;
    session.run("standing inland", 0.3)?;
    let gone = fishing(&session);
    expect(
        gone.lines_out == 0 && gone.missed == 1 && gone.casts == 3,
        || format!("walking off did not reel the line in: {gone:?}"),
    )?;
    session.run("the telling passing", 6.0)?;
    let inland = session.status().prompt;
    expect(!inland.contains("cast"), || {
        format!("a cast is offered facing away from the sea: {inland:?}")
    })?;
    let frames = session.frames;

    // Without a rod nothing is offered at the water's edge.
    let mut bare = Session::start(physics(), Coast::new()?, |config| {
        let _ = config.rules.set("economy.starter_gear", 0.0);
    })?;
    bare.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    walk_to(&mut bare, "walking down the beach", STAND_AT_M, 1.0, 40.0)?;
    bare.run("standing on the sand", 0.5)?;
    let nothing = bare.status().prompt;
    expect(!nothing.contains("cast"), || {
        format!("a cast is offered to someone with no rod: {nothing:?}")
    })?;
    bare.set(|input| input.use_presses += 1);
    bare.run("pressing use", 0.3)?;
    expect(fishing(&bare).casts == 0, || {
        "someone with no rod cast a line".to_owned()
    })?;

    // From a pier: not through its planks, but over its edge.
    if physics().capabilities().collisions {
        let mut coast = Coast::new()?;
        coast.deck_north_m = Some(PIER_NORTH_M);
        let middle = coast.place(0.0, PIER_NORTH_M);
        let mut pier = Session::start(physics(), coast, |config| {
            config.start = middle;
            config.deck_m = Some(DECK_M);
        })?;
        pier.until("standing on the pier", 20.0, |m| m.activity == OnFoot)?;
        pier.run("looking about", 0.5)?;
        let planks = pier.status().prompt;
        expect(!planks.contains("cast"), || {
            format!("a cast is offered through the planks of a pier: {planks:?}")
        })?;
        walk_to(
            &mut pier,
            "walking to the pier's edge",
            (0.0, PIER_EDGE_NORTH_M),
            1.0,
            20.0,
        )?;
        pier.run("standing at the edge", 0.5)?;
        let edge = pier.status().prompt;
        expect(edge.contains("cast"), || {
            format!("no cast is offered over the edge of a pier: {edge:?}")
        })?;
    }

    Ok(FishingReport {
        depth_m: cast.last_depth_m,
        waited_s,
        fish: caught.fish,
        length_cm: caught.length_cm,
        casts: gone.casts,
        missed: gone.missed,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_angler_casts_lands_loses_and_reels_in() {
        let report = check_fishing(|| Box::new(ow_null::NullPhysics::new())).unwrap();
        assert!(report.casts == 3 && report.missed == 1, "{report:?}");
        assert!(report.length_cm >= 15.0, "{report:?}");
    }
}
