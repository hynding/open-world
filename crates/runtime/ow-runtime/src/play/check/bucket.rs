//! The headless check of the water bucket under a helicopter.
//!
//! Trees burn in a grove. A pilot lets the bucket down, dips it into a pond, flies to
//! the trees with it full, lets the water go, and winds the bucket in.

use super::medics::count;
use super::strike::resource;
use super::{Coast, Session, expect};
use crate::play::{BucketWatch, DamageWatch, Ignite};
use ow_flight::HelicopterRules;
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, StandIn};
use ow_weather::WeatherKind;

/// How far north of the start the near side of the pond is, how large it is, from west
/// to east and from south to north, and how deep, in metres.
const POND_NORTH_M: f64 = 60.0;
const POND_M: (f64, f64) = (30.0, 24.0);
const POND_DEEP_M: f64 = 2.5;
/// How far north of the start the middle of the grove is, in metres.
const GROVE_NORTH_M: f64 = 170.0;
/// How high the pilot flies with the bucket, and over the pond, in metres.
const FLIES_AT_M: f64 = 30.0;
const DIPS_AT_M: f64 = 10.6;
/// How near a place the pilot comes, in metres, and how slow, in metres per second.
const NEAR_M: f64 = 2.0;
const SLOW_M_S: f64 = 1.0;

/// What the check of the bucket measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BucketReport {
    /// How many trees burnt.
    pub burnt: usize,
    /// How many the water put out.
    pub put_out: u32,
    /// How long it all took from the first look at the pond, in seconds.
    pub took_s: f64,
}

/// Flies to so many metres east and north of the start at a height in metres.
pub(super) fn fly_to(
    session: &mut Session,
    (east_m, north_m): (f64, f64),
    high_m: f64,
) -> Result<(), String> {
    let rules = HelicopterRules::realistic();
    for _ in 0..1200 {
        let now = session.run("flying with the bucket", 0.05)?;
        let (east, north) = (east_m - now.east_m, north_m - now.north_m);
        let away_m = east.hypot(north);
        if away_m < NEAR_M && now.speed_m_s < SLOW_M_S && (now.above_m - high_m).abs() < 1.0 {
            session.set(|input| {
                (input.forward, input.right) = (0.0, 0.0);
                (input.jump, input.crouch) = (false, false);
            });
            return Ok(());
        }
        let facing_rad = session.facing_rad();
        let off = ow_math::wrap_angle(east.atan2(north) - facing_rad);
        let ahead_m = away_m * off.cos();
        let wanted = (ahead_m.abs() * 0.25).min(12.0);
        session.set(|input| {
            input.right = if away_m > NEAR_M * 2.0 {
                (off * 1.5).clamp(-1.0, 1.0) as f32
            } else {
                0.0
            };
            input.forward = if ahead_m < 0.0 {
                -(wanted / rules.back_speed_m_s).min(1.0) as f32
            } else if off.abs() < 0.5 {
                (wanted / rules.cruise_speed_m_s) as f32
            } else {
                0.0
            };
            input.jump = now.above_m < high_m - 0.5;
            input.crouch = now.above_m > high_m + 0.5;
        });
    }
    Err(format!(
        "it does not get to {east_m} m east and {north_m} m north"
    ))
}

/// Has a fire put out with a bucket on `physics` and reports how that went, or says
/// what went wrong.
pub fn check_bucket(physics: Box<dyn PhysicsPort>) -> Result<BucketReport, String> {
    let mut coast = Coast::new()?;
    coast.grove_north_m = Some(GROVE_NORTH_M);
    coast.dig_pool(POND_NORTH_M, POND_M, POND_DEEP_M);
    let mut session = super::helicopter::aboard(physics, coast, |config| {
        for (rule, value) in [
            ("brigade.enabled", 0.0),
            ("fire.spread_scale", 0.0),
            ("ecology.plants", 0.0),
            ("weather.fixed", f64::from(WeatherKind::Clear.number())),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    let watch = |session: &Session| resource::<BucketWatch>(session);
    session.until("lifting off", 20.0, |m| m.above_m > 3.0)?;
    session.set(|input| input.gear_presses += 1);
    session.run("asking for the bucket too low", 0.3)?;
    expect(watch(&session).hanging == 0, || {
        "the bucket came down into the ground".to_owned()
    })?;
    let began = session.frames;
    session.until("climbing", 20.0, |m| m.above_m > FLIES_AT_M * 0.5)?;
    session.set(|input| input.gear_presses += 1);
    session.run("letting the bucket down", 0.3)?;
    expect(
        watch(&session).hanging == 1 && count(&session, StandIn::Bucket) == 1,
        || "no bucket hangs under the helicopter".to_owned(),
    )?;

    let pond = (0.0, POND_NORTH_M + POND_M.1 * 0.5);
    fly_to(&mut session, pond, FLIES_AT_M)?;
    fly_to(&mut session, pond, DIPS_AT_M)?;
    session.set(|input| input.crouch = true);
    let mut waited_s = 0.0;
    while watch(&session).fullest < 1.0 {
        let now = session.run("filling the bucket", 0.1)?;
        session.set(|input| input.crouch = now.above_m > DIPS_AT_M - 0.6);
        waited_s += 0.1;
        expect(waited_s < 20.0, || {
            format!("it does not fill: {:?} at {now:?}", watch(&session))
        })?;
    }
    session.set(|input| input.crouch = false);

    let at = session.coast.place(0.0, GROVE_NORTH_M);
    let server = session.simulation.server_mut().ok_or("no server half")?;
    server
        .world_mut()
        .insert_resource(Ignite { at, within_m: 9.0 });
    session.run("a tree catching fire", 0.5)?;
    let burnt = resource::<DamageWatch>(&session).burning;
    expect(burnt > 0, || "no tree burns".to_owned())?;
    fly_to(&mut session, pond, FLIES_AT_M)?;
    fly_to(&mut session, (0.0, GROVE_NORTH_M), FLIES_AT_M)?;
    expect(watch(&session).fullest >= 1.0, || {
        "the water was lost on the way".to_owned()
    })?;
    session.set(|input| input.strike_presses += 1);
    session.run("the water falling", 1.0)?;
    expect(count(&session, StandIn::FallingWater) == 1, || {
        "no water falls".to_owned()
    })?;
    session.run("the bucket running out", 3.0)?;
    let after = watch(&session);
    let burning = resource::<DamageWatch>(&session).burning;
    expect(
        burning == 0 && after.put_out > 0 && after.fullest <= 0.0,
        || format!("{burning} trees still burn: {after:?}"),
    )?;
    expect(count(&session, StandIn::FallingWater) == 0, || {
        "water still falls".to_owned()
    })?;
    session.set(|input| input.gear_presses += 1);
    let end = session.run("winding the bucket in", 0.5)?;
    expect(
        watch(&session).hanging == 0 && count(&session, StandIn::Bucket) == 0,
        || "the bucket still hangs there".to_owned(),
    )?;
    expect(
        end.activity == PlayerActivity::Helicopter && end.health > 0.99,
        || format!("the flight went wrong: {end:?}"),
    )?;
    Ok(BucketReport {
        burnt,
        put_out: after.put_out,
        took_s: f64::from(session.frames - began) / super::RATE_HZ,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_bucket_of_water_puts_out_a_fire() {
        let report = check_bucket(Box::new(NullPhysics::new())).unwrap();
        assert!(report.took_s < 120.0, "{report:?}");
    }
}
