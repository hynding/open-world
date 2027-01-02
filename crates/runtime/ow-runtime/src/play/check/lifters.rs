//! The headless check of balloons and thrusters that a launcher hangs on things, with two
//! players.
//!
//! Ada turns her launcher to balloons, makes them as strong as they go, hangs three on the
//! parked car, where Bo hangs a thruster, and fills them: the car must rise, and Bo must see the
//! balloons. She lets the gas out and it comes down, and lets them go. Bo points his thruster:
//! it must stay until the thruster burns and then be pushed along. When Bo leaves the game
//! nothing of his is left. Then he sends her car up with her in it, and she gets out up there and
//! falls. An adapter without collisions has nothing to hang them on.

use super::sharing::{ADA, BO, Two};
use super::sound::were_heard;
use super::{Coast, expect, lock};
use crate::play::LifterWatch;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity::Driving;
use ow_sound::NoiseKind;

/// Where the parked car is, in metres east and north of the start, and how far apart along it
/// the balloons are hung.
const CAR_M: (f64, f64) = (3.5, 7.0);
const HUNG_APART_M: f64 = 1.4;
/// How high the hand is that shoots, in metres, and how high up the side of the car is hit.
const HAND_M: f64 = 1.3;
const SIDE_UP_M: f64 = 0.7;
/// How long the car is given to rise and to come down, in seconds, and how high it must get,
/// in metres.
const RISES_S: f64 = 8.0;
const FALLS_S: f64 = 25.0;
/// How high the car is when somebody gets out of it, in metres.
const OUT_AT_M: f64 = 4.0;
const LIFTED_M: f64 = 5.0;
/// How long a thruster pushes it, in seconds, and how far off it must be then, in metres: one
/// that holds on near an end also turns the car round, so its way is longer than that.
const PUSHED_S: f64 = 4.0;
const WENT_M: f64 = 5.0;

/// What the check of balloons and thrusters measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LiftersReport {
    /// How high three balloons lifted the car, in metres.
    pub lifted_m: f64,
    /// How far one thruster pushed it, in metres.
    pub pushed_m: f64,
    /// How high somebody was who got out of the car as it hung in the air, in metres.
    pub fell_from_m: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

fn watch(two: &Two) -> LifterWatch {
    let world = two.table.server.world();
    let watch = world.resource::<LifterWatch>();
    watch.cloned().unwrap_or_default()
}

/// Where what the first of them hangs on is made fast, in metres east, north and up from the
/// start.
fn hangs_at(two: &Two) -> Result<(f64, f64, f64), String> {
    let watch = watch(two);
    let place = watch.places.first().ok_or("nothing is hung out")?;
    let local = two.table.frame.to_local(place.to_ecef());
    Ok((local.x, -local.z, local.y))
}

/// Presses the push control with the crouch control held, or without.
fn pushes(two: &mut Two, seat: usize, crouches: bool) {
    two.set(seat, |input| input.crouch = crouches);
    two.run(0.3);
    two.set(seat, |input| input.push_presses += 1);
    two.run(0.3);
    two.set(seat, |input| input.crouch = false);
    two.run(0.3);
}

/// Shoots at something and returns what the player is told.
fn shoots(two: &mut Two, seat: usize, at: (f64, f64), up_m: f64) -> String {
    let from = two.at(seat);
    let (east, north) = (at.0 - from.0, at.1 - from.1);
    two.set(seat, |input| {
        input.heading_rad = east.atan2(north) as f32;
        input.pitch_rad = (up_m - HAND_M).atan2(east.hypot(north)) as f32;
    });
    two.run(0.3);
    two.set(seat, |input| input.strike_presses += 1);
    two.run(0.4);
    two.status(seat).prompt
}

/// Two strangers on the coast, each with a line launcher.
fn two_with_launchers(physics: Box<dyn PhysicsPort>) -> Result<Two, String> {
    let mut two = Two::strangers(&Coast::new()?, physics, |config| {
        config.carries = vec![("line-launcher".to_owned(), 1)];
        for (rule, value) in [("economy.starter_gear", 0.0), ("weather.wind_scale", 0.0)] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    two.run(1.0);
    Ok(two)
}

/// Has Ada sit in the car as Bo lifts it with balloons, and get out up there. Returns how high
/// she was then, in metres, and how many frames it took.
fn out_of_a_car_in_the_air(physics: Box<dyn PhysicsPort>) -> Result<(f64, u32), String> {
    let mut two = two_with_launchers(physics)?;
    two.walk(ADA, (CAR_M.0 - 2.0, CAR_M.1), 0.5)?;
    two.press(ADA);
    two.doing("Ada getting into the car", ADA, 3.0, Driving)?;
    pushes(&mut two, BO, true);
    two.says(BO, "Balloon strength")?;
    two.says(BO, "Balloon strength")?;
    two.says(BO, "The launcher shoots")?;
    two.choose(BO, 0);
    for along in [0.0, HUNG_APART_M, -HUNG_APART_M] {
        let told = shoots(&mut two, BO, (CAR_M.0, CAR_M.1 + along), SIDE_UP_M);
        expect(told.contains("The balloon holds"), || {
            format!("the balloon found no hold on Ada's car: {told:?}")
        })?;
    }
    let up_m = |two: &Two| -> Result<f64, String> {
        let place = lock(&two.table.seats[ADA].shared).followed;
        let place = place.ok_or("Ada is nowhere")?;
        Ok(two.table.frame.to_local(place.to_ecef()).y)
    };
    let stood_m = up_m(&two)?;
    pushes(&mut two, BO, false);
    for _ in 0..(RISES_S * 4.0) as u32 {
        two.run(0.25);
        if up_m(&two)? - stood_m > OUT_AT_M {
            break;
        }
    }
    two.set(ADA, |input| input.use_presses += 1);
    two.until("Ada getting out up there", ADA, 1.0, |told| {
        told.activity != Driving
    })?;
    let (out_m, out) = (up_m(&two)? - stood_m, two.status(ADA));
    expect(out.activity != Driving && out_m > OUT_AT_M - 1.5, || {
        format!("Ada is {out_m:.1} m up after getting out: {out:?}")
    })?;
    two.run(3.0);
    let down_m = up_m(&two)? - stood_m;
    expect(down_m < 1.5, || {
        format!("Ada still is {down_m:.1} m up after getting out")
    })?;
    Ok((out_m, two.table.frames))
}

/// Lifts a car with balloons and pushes it with a thruster on the adapter `physics`, and
/// reports how far each moved it, `None` when the adapter has nothing to hang them on, or says
/// what went wrong.
pub fn check_lifters(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<Option<LiftersReport>, String> {
    if !physics().capabilities().collisions {
        return Ok(None);
    }
    let (fell_from_m, first) = out_of_a_car_in_the_air(physics())?;
    let mut two = two_with_launchers(physics())?;
    pushes(&mut two, ADA, true);
    two.says(ADA, "Balloon strength")?;
    two.says(ADA, "Balloon strength")?;
    let told = two.says(ADA, "The launcher shoots")?;
    expect(
        told.panel.iter().any(|line| line.contains("5 of 5"))
            && told
                .panel
                .iter()
                .any(|line| line.contains("shoots balloons")),
        || format!("the list does not say what was chosen: {:?}", told.panel),
    )?;
    two.choose(ADA, 0);
    for along in [0.0, HUNG_APART_M, -HUNG_APART_M] {
        let told = shoots(&mut two, ADA, (CAR_M.0, CAR_M.1 + along), SIDE_UP_M);
        expect(told.contains("The balloon holds"), || {
            format!("the balloon found no hold on the car: {told:?}")
        })?;
    }
    // Bo hangs his on the same car before it goes up: where it comes down is up to the engine.
    pushes(&mut two, BO, true);
    two.says(BO, "The launcher shoots")?;
    two.says(BO, "The launcher shoots")?;
    two.says(BO, "Thruster strength")?;
    two.says(BO, "Thruster strength")?;
    two.choose(BO, 0);
    let told = shoots(&mut two, BO, CAR_M, SIDE_UP_M);
    expect(told.contains("The thruster holds"), || {
        format!("the thruster found no hold on the car: {told:?}")
    })?;
    let stood = hangs_at(&two)?;
    pushes(&mut two, ADA, false);
    two.run(RISES_S);
    let rose = hangs_at(&two)?;
    let lifted_m = rose.2 - stood.2;
    expect(lifted_m > LIFTED_M, || {
        format!("three balloons lifted the car {lifted_m:.1} m: {stood:?} then {rose:?}")
    })?;
    let seen = lock(&two.table.seats[BO].shared).lift_balloons;
    expect(seen == 3, || format!("Bo sees {seen} balloons"))?;
    were_heard(two.table.server.world(), &[NoiseKind::GasFills])?;

    pushes(&mut two, ADA, false);
    two.run(FALLS_S);
    let fell = hangs_at(&two)?;
    expect((fell.2 - stood.2).abs() < 1.5, || {
        format!("the car did not come down again: {stood:?} then {fell:?}")
    })?;
    two.set(ADA, |input| input.crouch = true);
    two.run(0.3);
    two.set(ADA, |input| input.strike_presses += 1);
    two.run(0.3);
    two.set(ADA, |input| input.crouch = false);
    let left = watch(&two);
    expect(left.hanging == [0, 1] && left.hung == [3, 1], || {
        format!("the balloons were not let go: {left:?}")
    })?;

    let stood = hangs_at(&two)?;
    // Away from him, and a little up.
    two.set(BO, |input| input.pitch_rad = 0.35);
    pushes(&mut two, BO, true);
    two.says(BO, "Point the thrusters")?;
    two.choose(BO, 0);
    let still = hangs_at(&two)?;
    expect((still.0 - stood.0).hypot(still.1 - stood.1) < 0.3, || {
        format!("the car went before the thruster burnt: {stood:?} then {still:?}")
    })?;
    pushes(&mut two, BO, false);
    expect(watch(&two).firing == 1, || {
        format!("the thruster does not burn: {:?}", two.status(BO).prompt)
    })?;
    two.run(PUSHED_S);
    let went = hangs_at(&two)?;
    let pushed_m = (went.0 - stood.0).hypot(went.1 - stood.1);
    expect(pushed_m > WENT_M, || {
        format!("the thruster pushed the car {pushed_m:.1} m: {stood:?} then {went:?}")
    })?;
    two.table.leave(BO);
    two.run(3.0);
    let left = watch(&two);
    expect(left.hanging == [0, 0], || {
        format!("what Bo hung out is there without him: {left:?}")
    })?;
    Ok(Some(LiftersReport {
        lifted_m,
        pushed_m,
        fell_from_m,
        frames: first + two.table.frames,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn an_adapter_without_collisions_has_nothing_to_hang_them_on() {
        assert_eq!(
            check_lifters(|| Box::new(NullPhysics::new())).unwrap(),
            None
        );
    }
}
