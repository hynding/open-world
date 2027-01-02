//! The headless check of trouble in the streets that nobody planned.
//!
//! A storm brings a tree down over a main road. Drivers go round it, and a fire crew comes and
//! saws it up; where none comes the player does that with an axe. The lights of a junction
//! flash red, and whoever comes stops and goes in turn until they are mended. A driver runs
//! from the police, who go after them and hold them in the end. The phone keeps what the
//! player was told of it.

use super::medics::count;
use super::strike::{heard, resource};
use super::traversal::walk_to;
use super::{Coast, Session, expect};
use crate::play::server::{BrigadeWatch, Surprise, SurpriseWatch, TrafficWatch};
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, StandIn};
use ow_sound::NoiseKind;
use ow_weather::WeatherKind;

/// Where the tree stands, east and north of the start, in metres: beside the main road.
const TREE_M: (f64, f64) = (0.0, 70.0);
/// What is said of something that is there and is not anywhere.
const NOWHERE: &str = "it is gone again";

/// What the check of trouble in the streets measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StreetTroubleReport {
    /// How far the tree lay from the middle of the road, in metres.
    pub lies_off_m: f64,
    /// How long a crew took to come and clear it, in seconds.
    pub cleared_after_s: f64,
    /// How many blows of an axe did the same.
    pub blows: u32,
    /// How many cars stopped and went in turn at the lights that failed.
    pub let_go: u32,
    /// How long the driver ran from the police, in seconds.
    pub ran_s: f64,
    /// The most police cars that were after them.
    pub chasing: usize,
    /// How many frames the sessions took.
    pub frames: u32,
}

type Rule = (&'static str, f64);

fn begin(
    physics: Box<dyn PhysicsPort>,
    (has_tree, carries): (bool, &[&str]),
    rules: &[Rule],
) -> Result<Session, String> {
    let mut coast = Coast::with_crossroads()?;
    coast.spreading_tree_m = has_tree.then_some(TREE_M);
    let mut session = Session::start(physics, coast, |config| {
        config.carries = carries.iter().map(|it| ((*it).to_owned(), 1)).collect();
        for (rule, value) in [
            ("economy.starter_gear", 0.0),
            ("emergency.calls_an_hour", 0.0),
            // The made-up roads are short.
            ("emergency.comes_from_m", 100.0),
            ("emergency.out_of_sight_m", 60.0),
            ("weather.fixed", f64::from(WeatherKind::Clear.number())),
            ("traffic.parked_share", 0.0),
            ("time.fixed_hour", 14.0),
            ("ecology.plants", 0.0),
            ("wildlife.density", 0.0),
        ]
        .iter()
        .chain(rules)
        {
            let _ = config.rules.set(rule, *value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    // Cars come onto the roads.
    session.run("waiting for the roads", 8.0)?;
    Ok(session)
}

fn ask_for(session: &mut Session, surprise: Surprise) -> Result<(), String> {
    let server = session.simulation.server_mut().ok_or("no server half")?;
    server.world_mut().insert_resource(surprise);
    Ok(())
}

/// Lets time go by until the watch says that something is so. Returns how long that took, in
/// seconds.
fn wait(
    session: &mut Session,
    what: &str,
    within_s: u32,
    is_so: impl Fn(&SurpriseWatch) -> bool,
) -> Result<f64, String> {
    for quarter in 0..within_s * 4 {
        if is_so(&resource(session)) {
            return Ok(f64::from(quarter) * 0.25);
        }
        session.run(what, 0.25)?;
    }
    let (watch, traffic): (SurpriseWatch, TrafficWatch) = (resource(session), session.watched());
    let brigade: BrigadeWatch = resource(session);
    Err(format!(
        "{what} did not come about: {watch:?}; {traffic:?}; {brigade:?}; the player is told {:?}",
        session.status().prompt
    ))
}

fn has_been_told(session: &Session, words: &str) -> Result<(), String> {
    let prompt = session.status().prompt;
    expect(prompt.contains(words), || {
        format!("the player is not told of {words:?}: {prompt:?}")
    })
}

/// A tree falls over the road. Returns how far from the middle of the road it lies.
fn a_tree_falls(session: &mut Session) -> Result<f64, String> {
    ask_for(session, Surprise::Windfall)?;
    wait(session, "a tree that falls", 60, |watch| {
        watch.fallen_tree.is_some()
    })?;
    wait(session, "the tree lying", 6, |watch| {
        matches!(watch.fallen_tree, Some((_, true)))
    })?;
    session.run("hearing of it", 0.2)?;
    has_been_told(session, "has blown a tree down")?;
    let watch: SurpriseWatch = resource(session);
    let (at, _) = watch.fallen_tree.ok_or(NOWHERE)?;
    let (_, north_m) = session.around(&[at])[0];
    expect((61.0..68.0).contains(&north_m), || {
        format!("it does not lie over its side of the road: {north_m:.1} m north")
    })?;
    Ok(north_m - 60.0)
}

fn sawn_by_a_crew(physics: Box<dyn PhysicsPort>) -> Result<(f64, f64, u32), String> {
    let mut session = begin(physics, (true, &[]), &[])?;
    let lies_off_m = a_tree_falls(&mut session)?;
    let cleared_after_s = wait(&mut session, "a crew clearing it", 240, |watch| {
        watch.trees_cleared == 1 && watch.fallen_tree.is_none()
    })?;
    expect(cleared_after_s > 10.0, || {
        "it is gone before anybody can have come".to_owned()
    })?;
    let told = [NoiseKind::TreeCreaks, NoiseKind::TreeLands, NoiseKind::Saws]
        .map(|kind| heard(&session, kind));
    expect(told[0] == 1 && told[1] == 1 && told[2] > 2, || {
        format!("it is heard to creak, to land and to be sawn {told:?} times")
    })?;
    Ok((lies_off_m, cleared_after_s, session.frames))
}

fn cut_with_an_axe(physics: Box<dyn PhysicsPort>) -> Result<(u32, u32), String> {
    let rules = [("brigade.enabled", 0.0), ("traffic.density", 0.0)];
    let mut session = begin(physics, (true, &["axe"]), &rules)?;
    a_tree_falls(&mut session)?;
    let watch: SurpriseWatch = resource(&session);
    let at = session.around(&[watch.fallen_tree.ok_or(NOWHERE)?.0])[0];
    walk_to(&mut session, "to the tree", at, 1.5, 60.0)?;
    session.set(|input| input.forward = 0.0);
    session.run("standing by it", 0.5)?;
    // What was told is out of the way by then.
    for _ in 0..40 {
        if session.status().prompt.contains("fallen tree") {
            break;
        }
        session.run("standing by it", 0.25)?;
    }
    has_been_told(&session, "R chops at the fallen tree")?;
    let mut blows = 0;
    while blows < 20 {
        let watch: SurpriseWatch = resource(&session);
        if watch.fallen_tree.is_none() {
            expect(watch.trees_cleared == 1, || format!("{watch:?}"))?;
            return Ok((blows, session.frames));
        }
        session.set(|input| input.strike_presses += 1);
        blows += 1;
        session.run("chopping", 1.2)?;
    }
    Err(format!("{blows} blows do nothing to it"))
}

fn lights_fail(physics: Box<dyn PhysicsPort>) -> Result<(u32, u32), String> {
    let rules = [("traffic.density", 3.0), ("signal_fault.mended_s", 60.0)];
    let mut session = begin(physics, (false, &[]), &rules)?;
    ask_for(&mut session, Surprise::FailingLights)?;
    wait(&mut session, "lights that fail", 30, |watch| {
        watch.failing_lights.is_some()
    })?;
    session.run("hearing of it", 0.2)?;
    has_been_told(&session, "flash red")?;
    let before: TrafficWatch = session.watched();
    wait(&mut session, "the lights mended", 80, |watch| {
        watch.failing_lights.is_none()
    })?;
    let after: TrafficWatch = session.watched();
    let let_go = after.let_go - before.let_go;
    expect(let_go >= 4 && after.crossed > before.crossed, || {
        format!("hardly anybody goes in turn: {before:?} {after:?}")
    })?;
    Ok((let_go, session.frames))
}

fn chased(physics: Box<dyn PhysicsPort>) -> Result<(f64, usize, u32), String> {
    let rules = [
        ("traffic.density", 2.0),
        ("law.enabled", 1.0),
        ("getaway.runs_s", 25.0),
    ];
    let mut session = begin(physics, (false, &[]), &rules)?;
    ask_for(&mut session, Surprise::Getaway)?;
    wait(&mut session, "somebody running", 60, |watch| {
        watch.getaway.is_some()
    })?;
    session.run("hearing of it", 0.2)?;
    has_been_told(&session, "The police are after a car")?;
    let (mut ran_s, mut chasing) = (0.0, 0);
    loop {
        let watch: SurpriseWatch = resource(&session);
        chasing = chasing.max(watch.chasing);
        match watch.getaway {
            Some((_, true)) => break,
            Some(_) if ran_s < 260.0 => {}
            _ => return Err(format!("nobody is held after {ran_s:.0} s: {watch:?}")),
        }
        session.run("the chase", 0.25)?;
        ran_s += 0.25;
    }
    expect(chasing >= 1, || "no police car comes".to_owned())?;
    session.run("holding them", 1.0)?;
    let kneels = count(&session, StandIn::Kneeling);
    expect(kneels == 1, || format!("{kneels} kneel by the car"))?;
    // It is all kept on the phone.
    session.set(|input| input.phone_presses += 1);
    session.run("taking the phone out", 0.3)?;
    for digit in [4, 1] {
        session.set(|input| {
            input.choice = digit;
            input.choice_presses += 1;
        });
        session.run("reading what was told", 0.3)?;
    }
    let lines = session.status().panel;
    expect(
        lines
            .iter()
            .any(|line| line.contains("The police are after a car")),
        || format!("the phone does not tell it again: {lines:?}"),
    )?;
    wait(&mut session, "everybody gone", 40, |watch| {
        watch.getaway.is_none()
    })?;
    Ok((ran_s, chasing, session.frames))
}

/// Runs through all of it with the adapter `physics` makes and reports how it went, or says
/// what went wrong.
pub fn check_street_trouble(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<StreetTroubleReport, String> {
    let (lies_off_m, cleared_after_s, mut frames) = sawn_by_a_crew(physics())?;
    let (blows, took) = cut_with_an_axe(physics())?;
    frames += took;
    let (let_go, took) = lights_fail(physics())?;
    frames += took;
    let (ran_s, chasing, took) = chased(physics())?;
    frames += took;
    Ok(StreetTroubleReport {
        lies_off_m,
        cleared_after_s,
        blows,
        let_go,
        ran_s,
        chasing,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    // One test for each, so that they run beside one another.
    #[test]
    fn a_crew_clears_a_tree_off_the_road() {
        sawn_by_a_crew(Box::new(NullPhysics::new())).unwrap();
    }

    #[test]
    fn an_axe_clears_a_tree_off_the_road() {
        let (blows, _) = cut_with_an_axe(Box::new(NullPhysics::new())).unwrap();
        assert!((6..=10).contains(&blows), "{blows}");
    }

    #[test]
    fn lights_fail_and_drivers_go_in_turn() {
        lights_fail(Box::new(NullPhysics::new())).unwrap();
    }

    #[test]
    fn a_driver_runs_from_the_police_and_is_held() {
        let (ran_s, ..) = chased(Box::new(NullPhysics::new())).unwrap();
        assert!(ran_s > 15.0, "{ran_s}");
    }
}
