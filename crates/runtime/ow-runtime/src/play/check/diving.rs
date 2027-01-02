//! The headless check of diving boards.
//!
//! A player climbs onto the board at the end of a pool, walks out to its tip, bounces higher and
//! higher, leaves it, turns over and comes into the water. Of two players the second finds the
//! board taken, sees the first on it, and has their turn once they are off.

use super::playground::goes_to;
use super::sound::heard_in;
use super::strike::resource;
use super::together::{Table, press, table_on, walks};
use super::{Coast, Moment, Session, expect, lock};
use crate::play::{DivingWatch, PlayConfig};
use ow_geo::LocalFrame;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity::{OnBoard, OnFoot, Swimming};
use ow_session::StandIn;
use ow_sound::NoiseKind;

/// How far north of the start the pool begins, and how large it is from west to east and from
/// south to north, in metres.
const POOL_NORTH_M: f64 = 12.0;
const POOL_M: (f64, f64) = (8.0, 14.0);
/// How deep it is, in metres.
const DEEP_M: f64 = 2.0;
/// How far behind the roller of the board one climbs onto it, and how far aside of the pool one
/// walks round it, in metres.
const BEHIND_M: f64 = 2.3;
const ROUND_M: f64 = 6.2;
/// How long the bouncing goes on, in seconds.
const BOUNCES_FOR_S: f64 = 7.0;

/// How long they turn over tucked up, in seconds.
const TURNS_FOR_S: f64 = 0.45;

/// What the check of diving boards measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DivingReport {
    /// The highest over the board at rest that the player was thrown, in metres.
    pub highest_m: f64,
    /// What their dive was given, 0 to 10.
    pub points: f64,
    /// How many frames the session took.
    pub frames: u32,
}

/// Dives into a pool on `physics` and reports how it went, or says what went wrong.
pub fn check_diving(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<DivingReport, String> {
    let mut report = dives(physics())?;
    report.frames += takes_turns(physics())?;
    Ok(report)
}

fn with_pool() -> Result<Coast, String> {
    let mut coast = Coast::new()?;
    coast.dig_pool(POOL_NORTH_M, POOL_M, DEEP_M);
    Ok(coast)
}

fn rules(config: &mut PlayConfig) {
    for (rule, value) in [
        ("diving.share", 1.0),
        ("traffic.density", 0.0),
        ("traffic.parked_share", 0.0),
        ("ecology.plants", 0.0),
    ] {
        let _ = config.rules.set(rule, value);
    }
}

/// The board of the pool: where its roller is, in metres east and north of the start, and which
/// way it points, in radians.
#[derive(Debug, Clone, Copy)]
struct Site {
    at: (f64, f64),
    heading_rad: f64,
}

impl Site {
    fn of(watch: &DivingWatch, frame: &LocalFrame) -> Result<Self, String> {
        let [(foot, heading_rad, _)] = watch.boards.as_slice() else {
            return Err(format!("one board should stand at the pool: {watch:?}"));
        };
        let local = frame.to_local(foot.to_ecef());
        Ok(Self {
            at: (local.x, -local.z),
            heading_rad: *heading_rad,
        })
    }

    /// The place so far out along it and to its right, in metres.
    fn place(&self, out_m: f64, right_m: f64) -> (f64, f64) {
        let (sin, cos) = self.heading_rad.sin_cos();
        (
            self.at.0 + sin * out_m + cos * right_m,
            self.at.1 + cos * out_m - sin * right_m,
        )
    }

    /// How far out along it a place is, in metres.
    fn out_m(&self, at: (f64, f64)) -> f64 {
        let (sin, cos) = self.heading_rad.sin_cos();
        (at.0 - self.at.0) * sin + (at.1 - self.at.1) * cos
    }

    /// The way from the start to behind it, round the pool where it is at the far end.
    fn way(&self, right_m: f64) -> Vec<(f64, f64)> {
        let behind = self.place(-BEHIND_M, right_m);
        if behind.1 < POOL_NORTH_M {
            vec![behind]
        } else {
            vec![(ROUND_M, POOL_NORTH_M - 2.0), (ROUND_M, behind.1), behind]
        }
    }
}

fn dives(physics: Box<dyn PhysicsPort>) -> Result<DivingReport, String> {
    let mut session = Session::start(physics, with_pool()?, rules)?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    session.run("the board being set up", 1.0)?;
    let site = Site::of(&resource(&session), &session.frame)?;
    for to in site.way(0.0) {
        goes_to(&mut session, "walking behind the board", to)?;
    }
    let offered = session.run("standing behind the board", 0.5)?;
    expect(session.status().prompt.contains("diving board"), || {
        let watch: DivingWatch = resource(&session);
        format!("no board is offered: {watch:?} {offered:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    let on = session.run("climbing onto it", 0.4)?;
    expect(on.activity == OnBoard, || format!("not on it: {on:?}"))?;
    session.set(|input| {
        input.forward = 1.0;
        input.heading_rad = site.heading_rad as f32;
    });
    session.run("walking out to its tip", 4.0)?;
    session.set(|input| input.forward = 0.0);
    let tip = session.run("standing at its tip", 1.5)?;
    let out_m = |moment: &Moment| site.out_m((moment.east_m, moment.north_m));
    expect(tip.activity == OnBoard && out_m(&tip) > 1.4, || {
        format!("not at its tip: {tip:?}")
    })?;
    let watch: DivingWatch = resource(&session);
    let bend_rad = watch.boards.first().map_or(0.0, |board| board.2);
    expect((0.02..0.2).contains(&bend_rad), || {
        format!("the board bends {bend_rad:.3} rad under somebody")
    })?;
    session.set(|input| input.jump = true);
    session.run("bouncing", BOUNCES_FOR_S)?;
    let watch: DivingWatch = resource(&session);
    expect(watch.highest_m > 0.8, || {
        format!("thrown only {:.2} m up", watch.highest_m)
    })?;
    // Off it, over once and into the water.
    session.set(|input| input.forward = 1.0);
    session.until("tucking up in the air", 4.0, |m| {
        m.figure == Some(StandIn::Crouching)
    })?;
    session.run("turning over", TURNS_FOR_S)?;
    session.set(|input| (input.forward, input.jump) = (0.0, false));
    let falls = session.until("coming down", 3.0, |m| m.activity != OnBoard)?;
    expect(out_m(&falls) > 2.7, || {
        format!("fell beside the board: {falls:?}")
    })?;
    let after: DivingWatch = resource(&session);
    expect(after.dives == 1 && after.flat == 0, || {
        format!("no clean dive: {after:?}")
    })?;
    heard_in(&session, &[NoiseKind::BoardSprings])?;
    let swims = session.run("coming up", 2.0)?;
    expect(swims.activity == Swimming, || {
        format!("not in the water: {swims:?}")
    })?;
    Ok(DivingReport {
        highest_m: after.highest_m,
        points: after.best_points,
        frames: session.frames,
    })
}

/// Two players at one board. Returns the frames it took.
fn takes_turns(physics: Box<dyn PhysicsPort>) -> Result<u32, String> {
    let mut table = table_on(&with_pool()?, physics, rules)?;
    table.sit();
    table.sit();
    table.until("two players seeing each other", 30.0, |table| {
        table.everyone_sees(1)
    })?;
    table.run(1.0);
    let watch = table.server.world().resource::<DivingWatch>();
    let site = Site::of(&watch.cloned().unwrap_or_default(), &table.frame)?;
    for to in site.way(0.0) {
        walks(&mut table, 0, to)?;
    }
    press(&mut table, 0);
    table.until("the first climbing onto the board", 3.0, |table| {
        table.seats[0].activity() == Some(OnBoard)
    })?;
    for to in site.way(0.8) {
        walks(&mut table, 1, to)?;
    }
    let prompt = |table: &Table| {
        let shared = lock(&table.seats[1].shared);
        shared.status.as_ref().map(|status| status.prompt.clone())
    };
    let told = prompt(&table).unwrap_or_default();
    expect(!told.contains("diving board"), || {
        format!("a board that is taken is offered: {told:?}")
    })?;
    {
        let mut shared = lock(&table.seats[0].shared);
        shared.input.heading_rad = site.heading_rad as f32;
        shared.input.forward = 1.0;
    }
    table.run(4.0);
    let first = table.seats[0].own(&table.frame);
    let seen = table.seats[1].others(&table.frame);
    let is_seen = first.is_some_and(|(east, north)| {
        site.out_m((east, north)) > 1.0
            && seen
                .iter()
                .any(|at| (at.0 - east).hypot(at.1 - north) < 0.4)
    });
    expect(is_seen, || {
        format!("the second sees {seen:?} of the first at {first:?}")
    })?;
    lock(&table.seats[0].shared).input.jump = true;
    table.until("the first being in the water", 8.0, |table| {
        table.seats[0].activity() == Some(Swimming)
    })?;
    {
        let mut shared = lock(&table.seats[0].shared);
        (shared.input.forward, shared.input.jump) = (0.0, false);
    }
    table.until("the board being offered to the second", 3.0, |table| {
        prompt(table).is_some_and(|told| told.contains("diving board"))
    })?;
    press(&mut table, 1);
    table.until("the second climbing onto it", 3.0, |table| {
        table.seats[1].activity() == Some(OnBoard)
    })?;
    Ok(table.frames)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_board_throws_a_player_up_and_they_turn_over_into_the_pool() {
        let report = check_diving(|| Box::new(ow_null::NullPhysics::new())).unwrap();
        assert!(report.points > 3.0, "{report:?}");
    }
}
