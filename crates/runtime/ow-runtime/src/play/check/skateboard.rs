//! The headless check of the skateboard.
//!
//! The player takes one out of the bag, rides it as fast as pushing goes, cannot step off
//! at that speed, stops, steps off and has it in the bag again. Afterwards nothing of it
//! is left in the street. Then the same with roller skates, which go faster.

use super::town::{choice_for, choose};
use super::traversal::{drawn_as, walk_to};
use super::{Coast, Session, expect};
use ow_port_physics::PhysicsPort;
use ow_session::{Appearance, PlayerActivity, StandIn};

/// The board and what is narrower than this, in metres, is one.
const NARROW_M: f32 = 0.3;
/// Where the ride begins, in metres east and north of the start, so that it goes past the
/// aeroplane and not into it.
const CLEAR_AT_M: (f64, f64) = (0.0, -12.0);

/// What the check of the skateboard measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SkateboardReport {
    /// How fast it went, in metres per second.
    pub speed_m_s: f64,
    /// How fast the roller skates went, in metres per second.
    pub skates_m_s: f64,
    /// How many frames the session took.
    pub frames: u32,
}

/// How many boards there are in the world.
fn boards(session: &Session) -> usize {
    let is_board = |look: &Appearance| matches!(look, Appearance::Figure { kind: StandIn::Bike, size, .. } if size.x < NARROW_M);
    session.simulation.server().map_or(0, |server| {
        let looks = server.world().iter::<Appearance>();
        looks.filter(|(_, look)| is_board(look)).count()
    })
}

/// Opens the bag and takes out what is called `name`.
fn take_out(session: &mut Session, name: &str) -> Result<(), String> {
    session.set(|input| input.bag_presses += 1);
    session.run("opening the bag", 0.2)?;
    let choice = choice_for(&session.status(), name)?;
    choose(session, choice)?;
    Ok(())
}

/// Turns whoever rides eastwards, where the ground is level.
fn turn_east(session: &mut Session) -> Result<(), String> {
    session.set(|input| (input.right, input.forward) = (1.0, 0.4));
    session.until("turning east", 20.0, |m| {
        m.course_rad
            .is_some_and(|course| (course - std::f64::consts::FRAC_PI_2).abs() < 0.1)
    })?;
    Ok(())
}

/// Rides a skateboard on what `physics` makes and reports how it went, or says what went
/// wrong.
pub fn check_skateboard(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<SkateboardReport, String> {
    use PlayerActivity::{OnFoot, Riding};
    let mut session = Session::start(physics(), Coast::new()?, |config| {
        config.carries = vec![
            ("skateboard".to_owned(), 1),
            ("roller-skates".to_owned(), 1),
        ];
        let _ = config.rules.set("economy.starter_gear", 0.0);
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    walk_to(
        &mut session,
        "going clear of the aeroplane",
        CLEAR_AT_M,
        1.5,
        30.0,
    )?;
    take_out(&mut session, "Skateboard")?;
    session.until("stepping onto the board", 1.0, |m| m.activity == Riding)?;
    expect(
        boards(&session) == 1 && session.status().panel.is_empty(),
        || format!("the board is not there: {:?}", session.status()),
    )?;
    turn_east(&mut session)?;
    session.set(|input| (input.right, input.forward) = (0.0, 1.0));
    let fast = session.run("riding", 12.0)?;
    drawn_as(&fast, StandIn::Bike)?;
    expect((4.5..6.5).contains(&fast.speed_m_s), || {
        format!("a board goes as fast as it is pushed: {fast:?}")
    })?;
    expect(fast.clearance_m.abs() < 0.3, || {
        format!("the board left the ground: {fast:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    let still = session.run("pressing at speed", 0.3)?;
    expect(still.activity == Riding, || {
        format!("somebody steps off at speed: {still:?}")
    })?;
    session.set(|input| input.forward = -1.0);
    session.until("stopping", 10.0, |m| m.speed_m_s < 0.2)?;
    session.set(|input| {
        input.forward = 0.0;
        input.use_presses += 1;
    });
    session.until("stepping off", 2.0, |m| m.activity == OnFoot)?;
    session.run("standing there", 0.5)?;
    expect(boards(&session) == 0, || {
        "the board stays behind in the street".to_owned()
    })?;
    // It is in the bag, and can be ridden again.
    take_out(&mut session, "Skateboard")?;
    session.until("stepping on again", 1.0, |m| m.activity == Riding)?;
    session.run("standing on the board", 0.5)?;
    session.set(|input| input.use_presses += 1);
    session.until("stepping off again", 2.0, |m| m.activity == OnFoot)?;
    session.run("standing there again", 0.5)?;
    take_out(&mut session, "Roller skates")?;
    session.until("putting on the skates", 1.0, |m| m.activity == Riding)?;
    turn_east(&mut session)?;
    session.set(|input| (input.right, input.forward) = (0.0, 1.0));
    let skated = session.run("skating", 12.0)?;
    drawn_as(&skated, StandIn::Bike)?;
    expect(
        skated.speed_m_s > fast.speed_m_s + 0.3 && skated.speed_m_s < 8.0,
        || format!("skates go faster than a board: {skated:?}"),
    )?;
    session.set(|input| input.forward = -1.0);
    session.until("stopping the skates", 10.0, |m| m.speed_m_s < 0.2)?;
    session.set(|input| {
        input.forward = 0.0;
        input.use_presses += 1;
    });
    session.until("taking them off", 2.0, |m| m.activity == OnFoot)?;
    session.run("standing there in shoes", 0.5)?;
    expect(boards(&session) == 0, || {
        "the skates stay behind in the street".to_owned()
    })?;
    Ok(SkateboardReport {
        skates_m_s: skated.speed_m_s,
        speed_m_s: fast.speed_m_s,
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_skateboard_comes_out_of_the_bag_and_goes_back_in() {
        let report = check_skateboard(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.speed_m_s > 4.5, "{report:?}");
    }
}
