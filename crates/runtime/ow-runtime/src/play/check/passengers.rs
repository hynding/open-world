//! The headless check of riding along with a friend.
//!
//! Ada gets into a car. Bo cannot get in with her while they are strangers, and can once they
//! are friends. He goes where she drives, cannot get out at speed, and gets out on his own side
//! when she stops. She drives him to where a neighbouring server has the world, and he is
//! still in the car there. Where two golf carts stand side by side and Ada is in one, he gets in
//! with her from her side, and is offered the free one from the other. He then sits behind her on a motorcycle, where she sees him, and jumps out
//! of her helicopter. Last he takes its line from the ground, lets go of it, and takes it again
//! and comes up to her.

use super::handover::{CROSSER, Pair, pair_on};
use super::sharing::{ADA, BO, Two, befriend};
use super::{Coast, expect, lock};
use crate::play::{Yard, YardKind};
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity::{Driving, Freefall, OnFoot, Passenger, Rescued};

/// Where the car, the motorcycle and the helicopter stand, in metres east and north of the
/// start.
const CAR_M: (f64, f64) = (3.5, 7.0);
const BIKE_M: (f64, f64) = (-5.5, 2.0);
/// The middle between two golf carts, and how far from it each stands and somebody beside each,
/// in metres.
const CARTS_M: (f64, f64) = (20.0, 20.0);
const CART_ASIDE_M: f64 = 1.2;
const BESIDE_CART_M: f64 = 2.8;
const HELICOPTER_M: (f64, f64) = (32.0, -18.0);
/// The private number of Bo's device where there are two servers.
const BO_TOKEN: u64 = 32;
/// How far Ada drives at least, in metres.
const DRIVES_M: f64 = 25.0;
/// How far from her Bo may seem to be meanwhile, in metres: she sees herself where
/// she will be, and he where they were.
const BESIDE_M: f64 = 6.0;
/// How high they are when Bo jumps, in metres.
const JUMPS_FROM_M: f32 = 60.0;

/// What the check of riding along measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PassengersReport {
    /// How far the two drove, in metres.
    pub driven_m: f64,
    /// How far apart they stood once both had got out, in metres.
    pub out_apart_m: f64,
    /// How far from her Ada sees Bo behind her on the motorcycle, in metres.
    pub behind_m: f64,
    /// How high they were when Bo jumped, in metres above the ground.
    pub jumped_from_m: f64,
    /// How long Bo came up on the line of the helicopter, in seconds.
    pub wound_in_s: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// Has two players share a car, a motorcycle and a helicopter on the adapter `physics` makes.
/// Reports how it went, or says what went wrong.
pub fn check_passengers(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<PassengersReport, String> {
    let coast = Coast::new()?;
    let (driven_m, out_apart_m, first) = in_a_car(&coast, physics())?;
    let taken_over = over_the_edge(&coast, &physics)?;
    let in_carts = in_one_of_two_carts(&coast, physics())?;
    let (behind_m, second) = on_a_motorcycle(&coast, physics())?;
    let (jumped_from_m, third) = out_of_a_helicopter(&coast, physics())?;
    let (wound_in_s, fourth) = up_on_a_line(&coast, physics())?;
    Ok(PassengersReport {
        driven_m,
        out_apart_m,
        behind_m,
        jumped_from_m,
        wound_in_s,
        frames: first + taken_over + in_carts + second + third + fourth,
    })
}

fn in_a_car(coast: &Coast, physics: Box<dyn PhysicsPort>) -> Result<(f64, f64, u32), String> {
    let mut two = Two::strangers(coast, physics, |_| {})?;
    two.walk(ADA, CAR_M, 2.3)?;
    two.press(ADA);
    two.doing("Ada getting into the car", ADA, 3.0, Driving)?;
    two.walk(BO, CAR_M, 2.3)?;
    two.press(BO);
    expect(two.status(BO).activity == OnFoot, || {
        "a stranger got into the car".to_owned()
    })?;
    two.make_friends()?;
    two.uses(BO, "Press E to ride with Ada")?;
    two.doing("Bo getting in", BO, 3.0, Passenger)?;

    let from = two.at(ADA);
    two.set(ADA, |input| input.forward = 1.0);
    two.table.until("driving off", 30.0, |table| {
        let own = table.seats[ADA].own(&table.frame);
        own.is_some_and(|own| (own.0 - from.0).hypot(own.1 - from.1) >= DRIVES_M)
    })?;
    let with_her_m = two.apart_m();
    expect(with_her_m < BESIDE_M, || {
        format!("Bo is {with_her_m:.1} m from the car he is in")
    })?;
    two.press(BO);
    expect(two.status(BO).activity == Passenger, || {
        "Bo got out of a car at speed".to_owned()
    })?;
    two.set(ADA, |input| {
        input.forward = 0.0;
        input.jump = true;
    });
    two.until("the car stopping", ADA, 30.0, |told| {
        told.speed_m_s.abs() < 0.2
    })?;
    let to = two.at(ADA);
    two.uses(BO, "Press E to get out")?;
    two.doing("Bo getting out", BO, 3.0, OnFoot)?;
    two.press(ADA);
    two.doing("Ada getting out", ADA, 3.0, OnFoot)?;
    two.run(1.0);
    let out_apart_m = two.apart_m();
    expect((2.0..6.0).contains(&out_apart_m), || {
        format!("the two got out {out_apart_m:.1} m apart")
    })?;
    let driven_m = (to.0 - from.0).hypot(to.1 - from.1);
    Ok((driven_m, out_apart_m, two.table.frames))
}

/// Ada sits in one of two golf carts that stand side by side, and Bo comes from either side.
fn in_one_of_two_carts(coast: &Coast, physics: Box<dyn PhysicsPort>) -> Result<u32, String> {
    let (east_m, north_m) = CARTS_M;
    let yard = Yard {
        name: "A yard".to_owned(),
        kind: YardKind::GolfCarts,
        place: coast.place(east_m, north_m),
        heading_rad: 0.0,
        count: 2,
    };
    let mut two = Two::friends(coast, physics, |config| {
        config.yards = vec![yard];
        let _ = config.rules.set("traffic.density", 0.0);
    })?;
    two.walk(ADA, (east_m - BESIDE_CART_M, north_m), 0.4)?;
    two.press(ADA);
    two.doing("Ada getting into a golf cart", ADA, 3.0, Driving)?;
    let off_m = (two.at(ADA).0 - (east_m - CART_ASIDE_M)).abs();
    expect(off_m < 0.5, || {
        format!("Ada is in a cart {off_m:.1} m from the one beside her")
    })?;

    for to in [
        (east_m + 4.0, north_m - 6.0),
        (east_m + BESIDE_CART_M, north_m),
    ] {
        two.walk(BO, to, 0.4)?;
    }
    two.run(0.3);
    let offered = two.status(BO).prompt;
    expect(!offered.contains("Ada"), || {
        format!("beside a free cart Bo is offered {offered:?}")
    })?;
    for to in [
        (east_m + 4.0, north_m - 6.0),
        (east_m - 4.0, north_m - 6.0),
        (east_m - BESIDE_CART_M, north_m),
    ] {
        two.walk(BO, to, 0.4)?;
    }
    two.uses(BO, "Press E to ride with Ada")?;
    two.doing("Bo getting into Ada's cart", BO, 3.0, Passenger)?;
    two.uses(BO, "Press E to get out")?;
    two.doing("Bo getting out of the cart", BO, 3.0, OnFoot)?;
    Ok(two.table.frames)
}

/// Ada drives Bo to where the neighbouring server has the world.
fn over_the_edge(coast: &Coast, physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<u32, String> {
    let (mut pair, _) = pair_on(coast, physics, |config| {
        let _ = config.rules.set("ecology.plants", 0.0);
    })?;
    pair.servers[0].sit_as("Ada", CROSSER);
    pair.servers[0].sit_as("Bo", BO_TOKEN);
    pair.until("the two standing in the world", 30.0, |pair| {
        pair.servers[0].everyone_sees(1)
    })?;
    befriend(&mut pair.servers[0])?;
    pair.walk_to(CAR_M, 2.0)?;
    pair.get_in(0)?;
    let frame = pair.servers[0].frame;
    let rides = |pair: &Pair, server: usize| {
        let mut seats = pair.servers[server].seats.iter();
        let bo = seats.find(|seat| seat.token == BO_TOKEN);
        bo.is_some_and(|seat| seat.activity() == Some(Passenger))
    };
    pair.until("Bo walking to the car and getting in", 30.0, |pair| {
        let Some(bo) = pair.servers[0].seats.iter().find(|it| it.token == BO_TOKEN) else {
            return false;
        };
        let Some(own) = bo.own(&frame) else {
            return false;
        };
        let (east, north) = (CAR_M.0 - own.0, CAR_M.1 - own.1);
        let mut shared = lock(&bo.shared);
        let prompt = shared.status.as_ref().map(|status| status.prompt.clone());
        let is_there = prompt.is_some_and(|prompt| prompt == "Press E to ride with Ada");
        shared.input.heading_rad = east.atan2(north) as f32;
        shared.input.forward = if is_there { 0.0 } else { 1.0 };
        if is_there && shared.input.use_presses == 0 {
            shared.input.use_presses = 1;
        }
        drop(shared);
        rides(pair, 0)
    })?;
    pair.drive_across(1, false)?;
    pair.until("Bo being in the car on the other server", 10.0, |pair| {
        rides(pair, 1)
    })?;
    pair.stop_and_get_out(1)?;
    Ok(pair.servers[0].frames)
}

fn on_a_motorcycle(coast: &Coast, physics: Box<dyn PhysicsPort>) -> Result<(f64, u32), String> {
    let mut two = Two::friends(coast, physics, |_| {})?;
    two.walk(ADA, BIKE_M, 1.5)?;
    two.press(ADA);
    let rides = two.status(ADA).activity;
    expect(rides != OnFoot, || "Ada did not get on".to_owned())?;
    two.walk(BO, BIKE_M, 1.8)?;
    two.uses(BO, "Press E to ride with Ada")?;
    two.doing("Bo getting on", BO, 3.0, Passenger)?;
    two.run(1.0);
    let frame = two.table.frame;
    let ada = two.at(ADA);
    let seen = two.table.seats[ADA].others(&frame);
    let behind_m = (seen.iter())
        .map(|(east, north)| (east - ada.0).hypot(north - ada.1))
        .fold(f64::INFINITY, f64::min);
    expect((0.1..1.5).contains(&behind_m), || {
        format!("Ada at {ada:?} does not see Bo behind her but at {seen:?}")
    })?;
    two.uses(BO, "Press E to get off")?;
    two.doing("Bo getting off", BO, 3.0, OnFoot)?;
    Ok((behind_m, two.table.frames))
}

fn out_of_a_helicopter(coast: &Coast, physics: Box<dyn PhysicsPort>) -> Result<(f64, u32), String> {
    let mut two = Two::friends(coast, physics, |_| {})?;
    two.walk(ADA, HELICOPTER_M, 3.0)?;
    two.press(ADA);
    two.walk(BO, HELICOPTER_M, 4.0)?;
    two.uses(BO, "Press E to ride with Ada")?;
    two.doing("Bo getting in", BO, 3.0, Passenger)?;
    two.set(ADA, |input| input.jump = true);
    two.until("the helicopter rising", BO, 60.0, |told| {
        told.above_m > JUMPS_FROM_M
    })?;
    let jumped_from_m = f64::from(two.status(BO).above_m);
    two.uses(BO, "Press E to jump out")?;
    two.doing("Bo falling", BO, 3.0, Freefall)?;
    expect(two.status(ADA).activity != Freefall, || {
        "Ada fell out as well".to_owned()
    })?;
    Ok((jumped_from_m, two.table.frames))
}

/// How high over the beach Ada hangs when Bo takes her line, in metres.
const HANGS_AT_M: f32 = 18.0;

/// Ada's helicopter hangs over Bo, who comes up on its line: once he lets go, once he gets in.
fn up_on_a_line(coast: &Coast, physics: Box<dyn PhysicsPort>) -> Result<(f64, u32), String> {
    let mut two = Two::friends(coast, physics, |config| {
        let _ = config.rules.set("traffic.density", 0.0);
    })?;
    two.walk(ADA, HELICOPTER_M, 3.0)?;
    two.press(ADA);
    two.walk(BO, HELICOPTER_M, 5.5)?;
    two.set(ADA, |input| input.jump = true);
    two.until("the helicopter rising", ADA, 60.0, |told| {
        told.above_m > HANGS_AT_M
    })?;
    two.set(ADA, |input| input.jump = false);
    two.run(4.0);
    let told = two.status(ADA).prompt;
    expect(told.contains("Bo can take your line"), || {
        format!("Ada over Bo is told {told:?}")
    })?;
    two.uses(BO, "Press E to go up on the line to Ada")?;
    two.doing("Bo taking the line", BO, 3.0, Rescued)?;
    two.run(1.5);
    let told = two.status(ADA).prompt;
    expect(told.contains("Bo is coming up on the line"), || {
        format!("with Bo on the line Ada is told {told:?}")
    })?;
    // Nothing else hangs on a line that somebody is on, nor does anybody on one that is taken.
    two.set(ADA, |input| input.gear_presses += 1);
    two.run(0.3);
    two.uses(BO, "You are coming up on the line. Press E to let go")?;
    two.doing("Bo dropping onto his feet", BO, 8.0, OnFoot)?;
    two.run(1.0);
    two.uses(BO, "Press E to go up on the line to Ada")?;
    two.doing("Bo taking the line again", BO, 3.0, Rescued)?;
    let up_s = two.until("Bo being wound in", BO, 30.0, |told| {
        told.activity == Passenger
    })?;
    let over = "Press E to go down on the line, or C with E to jump out";
    let before = two.status(BO).health;
    two.set(ADA, |input| input.gear_presses += 1);
    two.until("the line being taken", BO, 6.0, |told| {
        told.prompt == "Press E to jump out"
    })?;
    two.set(ADA, |input| input.gear_presses += 1);
    two.uses(BO, over)?;
    two.doing("Bo going down on the line", BO, 3.0, Rescued)?;
    two.run(0.5);
    let told = two.status(ADA).prompt;
    expect(told.contains("Bo is going down on the line"), || {
        format!("with Bo on the way down Ada is told {told:?}")
    })?;
    two.doing("Bo stepping off the line", BO, 30.0, OnFoot)?;
    let health = two.status(BO).health;
    expect(health >= before, || format!("Bo came down hurt: {health}"))?;
    two.run(1.0);
    two.uses(BO, "Press E to go up on the line to Ada")?;
    two.until("Bo being wound in again", BO, 30.0, |told| {
        told.activity == Passenger
    })?;
    two.set(BO, |input| input.crouch = true);
    two.run(0.2);
    two.uses(BO, over)?;
    two.doing("Bo falling", BO, 3.0, Freefall)?;
    Ok((up_s, two.table.frames))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_friend_rides_along_in_a_car_on_a_motorcycle_and_in_a_helicopter() {
        let report = check_passengers(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.driven_m >= DRIVES_M, "{report:?}");
    }
}
