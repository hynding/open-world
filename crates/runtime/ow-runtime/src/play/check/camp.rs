//! The headless check of sleeping out: in a tent that comes out of the bag, and in a car.

use super::strike::resource;
use super::town::{choice_for, choose};
use super::{Coast, Session, expect};
use crate::play::CampWatch;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;

/// The number of seconds in an hour.
const HOUR_S: f64 = 3_600.0;

/// What the check of sleeping out measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CampReport {
    /// How many hours went by in the tent, and in the car.
    pub slept_h: (f64, f64),
    /// How many frames the session took.
    pub frames: u32,
}

/// Uses the tent in the player's bag, and returns what was said.
fn uses_tent(session: &mut Session) -> Result<String, String> {
    session.set(|input| input.bag_presses += 1);
    session.run("opening the bag", 0.3)?;
    let line = choice_for(&session.status(), "Tent")?;
    let said = choose(session, line)?.panel.join("\n");
    session.set(|input| input.bag_presses += 1);
    session.run("closing the bag", 0.3)?;
    Ok(said)
}

/// Sleeps until the player is up again and returns how many hours went by.
fn sleeps(session: &mut Session, crouches: bool, wakes: PlayerActivity) -> Result<f64, String> {
    let before = session.status().world_seconds;
    session.set(|input| (input.crouch, input.use_presses) = (crouches, input.use_presses + 1));
    session.until("falling asleep", 1.0, |m| {
        m.activity == PlayerActivity::Sleeping
    })?;
    session.set(|input| input.crouch = false);
    session.until("waking", 20.0, |m| m.activity == wakes)?;
    Ok((session.status().world_seconds - before) / HOUR_S)
}

/// Has a player sleep in a tent and then in a car on `physics` and reports how it went, or says
/// what went wrong.
pub fn check_camp(physics: Box<dyn PhysicsPort>) -> Result<CampReport, String> {
    let mut session = Session::start(physics, Coast::new()?, |config| {
        config.set_local_hour(22.0);
        config.carries = vec![("tent".to_owned(), 1)];
        for (rule, value) in [
            ("ecology.plants", 0.0),
            ("time.fixed_hour", -1.0),
            ("economy.starter_gear", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    // Away from the car and the water.
    session.set(|input| input.heading_rad = -0.7);
    let said = uses_tent(&mut session)?;
    let watch: CampWatch = resource(&session);
    expect(watch.tents.len() == 1, || {
        format!("no tent is up: {said:?}")
    })?;
    session.run("standing by it", 6.5)?;
    let prompt = session.status().prompt;
    expect(
        prompt == "Press E to sleep in your tent, or C with E to pack it up",
        || format!("by the tent: {prompt:?}"),
    )?;
    let in_tent_h = sleeps(&mut session, false, PlayerActivity::OnFoot)?;
    let prompt = session.status().prompt;
    expect(prompt.contains("You dreamt"), || {
        format!("nothing was dreamt: {prompt:?}")
    })?;
    // And down with it.
    session.set(|input| (input.crouch, input.use_presses) = (true, input.use_presses + 1));
    session.run("packing it up", 0.5)?;
    session.set(|input| input.crouch = false);
    let watch: CampWatch = resource(&session);
    expect(watch.tents.is_empty() && watch.slept == (1, 0), || {
        format!("after packing up: {watch:?}")
    })?;
    super::round::into_the_car(&mut session)?;
    session.run("sitting in the car", 1.0)?;
    let in_car_h = sleeps(&mut session, true, PlayerActivity::Driving)?;
    Ok(CampReport {
        slept_h: (in_tent_h, in_car_h),
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::super::Moment;
    use super::super::treetops::with_helicopter;
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_player_sleeps_in_a_tent_and_in_a_car() {
        let report = check_camp(Box::new(NullPhysics::new())).unwrap();
        let (tent_h, car_h) = report.slept_h;
        assert!((9.0..11.0).contains(&tent_h) && car_h > 5.0, "{report:?}");
    }

    #[test]
    fn a_tent_comes_before_a_helicopter_that_stands_farther_off() {
        let coast = Coast::new().unwrap();
        // Near enough to be got into from beside the tent, in metres east and north.
        let mut save = with_helicopter(&coast, (3.5, -4.2));
        save.belongings = vec![("tent".to_owned(), 1)];
        let mut session = Session::start(Box::new(NullPhysics::new()), coast, |config| {
            config.load = Some(save);
            let _ = config.rules.set("ecology.plants", 0.0);
        })
        .unwrap();
        let on_foot = |m: &Moment| m.activity == PlayerActivity::OnFoot;
        session.until("standing", 20.0, on_foot).unwrap();
        session.set(|input| input.heading_rad = -0.7);
        session.run("turning", 0.3).unwrap();
        let prompt = session.status().prompt;
        assert!(prompt.contains("helicopter"), "before: {prompt:?}");
        let said = uses_tent(&mut session).unwrap();
        session.run("standing by it", 6.5).unwrap();
        let prompt = session.status().prompt;
        assert!(
            prompt.contains("sleep in your tent"),
            "after: {prompt:?}, {said:?}"
        );
    }
}
