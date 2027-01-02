//! The headless check of a street market.
//!
//! On a market morning stalls stand along the made-up footpath, with their
//! keepers and people who look them over. The player walks up to one and buys
//! something. On another day the footpath is empty, and a market that is over
//! is taken in once nobody is near.

use super::strike::resource;
use super::town::choose;
use super::traversal::walk_to;
use super::{BACK_PATH_NORTH_M, Coast, Session, expect};
use crate::play::StreetWatch;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;

/// The longest it may take until the stalls are out, until someone who walks
/// by has stopped at one, and until they are taken in, in seconds.
const SET_OUT_WITHIN_S: u32 = 10;
const BROWSES_WITHIN_S: u32 = 300;
const TAKEN_IN_WITHIN_S: u32 = 200;

/// What the check of a street market measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MarketReport {
    /// How many stalls stood there.
    pub stalls: usize,
    /// The most people who stood before them at once.
    pub browsing: usize,
    /// What the player paid at one, in cents.
    pub paid_cents: i64,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// Goes to a market with the adapter `physics` makes and reports what it was
/// like, or says what went wrong.
pub fn check_market(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<MarketReport, String> {
    use PlayerActivity::OnFoot;
    let start = |days: f64, hour: f64, speed: f64| {
        let mut coast = Coast::with_town()?;
        coast.footpath_north_m = Some(BACK_PATH_NORTH_M);
        let mut session = Session::start(physics(), coast, |config| {
            for (rule, value) in [
                ("traffic.density", 0.0),
                ("traffic.parked_share", 0.0),
                ("street.buskers", 0.0),
                ("street.market_weather", 0.0),
                ("street.market_shops_least", 1.0),
                ("street.market_days_a_week", days),
                ("street.market_until_hour", 16.0),
                ("time.fixed_hour", hour),
                ("time.speed", speed),
            ] {
                let _ = config.rules.set(rule, value);
            }
        })?;
        session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
        Ok::<Session, String>(session)
    };
    let mut session = start(7.0, 10.0, 1.0)?;
    let mut watch = StreetWatch::default();
    for _ in 0..SET_OUT_WITHIN_S {
        session.run("the stalls being set out", 1.0)?;
        watch = resource(&session);
        if watch.stalls > 0 {
            break;
        }
    }
    expect(watch.stalls >= 8 && watch.markets == 1, || {
        format!("there is no market: {watch:?}")
    })?;
    let stalls = watch.stalls;

    // To the nearest stall, up to its table.
    let stood = session.run("looking round", 0.2)?;
    let (east_m, north_m) = session
        .stalls()
        .into_iter()
        .min_by(|a, b| {
            let far = |at: &(f64, f64)| (at.0 - stood.east_m).hypot(at.1 - stood.north_m);
            far(a).total_cmp(&far(b))
        })
        .ok_or("no stall is drawn".to_owned())?;
    // Its table is on the side of the path.
    let side_m = if north_m > BACK_PATH_NORTH_M {
        -2.2
    } else {
        2.2
    };
    walk_to(
        &mut session,
        "walking up",
        (east_m, north_m + side_m),
        0.6,
        60.0,
    )?;
    session.run("standing before it", 0.3)?;
    let before = session.status();
    expect(before.prompt.starts_with("Press E to shop at"), || {
        format!("nobody sells anything there: {before:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.run("being greeted", 0.3)?;
    let after = choose(&mut session, 1)?;
    let paid_cents = before.money_cents - after.money_cents;
    expect(paid_cents > 0, || format!("nothing was sold: {after:?}"))?;

    // The table stands between the player and the keeper.
    session.set(|input| {
        input.heading_rad = if side_m < 0.0 {
            0.0
        } else {
            std::f32::consts::PI
        };
        input.forward = 1.0;
    });
    let stopped = session.run("walking into the table", 2.0)?;
    session.set(|input| input.forward = 0.0);
    // An adapter without collisions has nothing that stops anyone.
    let is_solid = physics().capabilities().collisions;
    let outside_m = (stopped.north_m - north_m) * side_m.signum();
    expect(!is_solid || outside_m > 1.2, || {
        format!("the table let the player through: {stopped:?}")
    })?;
    let mut browsing = 0;
    for _ in 0..BROWSES_WITHIN_S {
        session.run("people walking by", 1.0)?;
        watch = resource(&session);
        browsing = browsing.max(watch.browsing);
        if watch.browsed > 0 && browsing >= 2 {
            break;
        }
    }
    expect(watch.browsed > 0 && browsing >= 2, || {
        format!("nobody looks the stalls over: {watch:?}")
    })?;
    let mut frames = session.frames;

    let mut other_day = start(0.0, 10.0, 1.0)?;
    other_day.run("a day without a market", 3.0)?;
    let none: StreetWatch = resource(&other_day);
    expect(none.stalls == 0 && other_day.stalls().is_empty(), || {
        format!("stalls are out on another day: {none:?}")
    })?;
    frames += other_day.frames;

    // The day goes by at four minutes a second.
    let mut later = start(7.0, -1.0, 240.0)?;
    later.run("the stalls being set out", 3.0)?;
    let held: StreetWatch = resource(&later);
    expect(held.stalls >= 8, || format!("there is no market: {held:?}"))?;
    walk_to(&mut later, "walking off", (0.0, -40.0), 4.0, 90.0)?;
    let mut left = held.stalls;
    for _ in 0..TAKEN_IN_WITHIN_S {
        later.run("the day going by", 1.0)?;
        left = resource::<StreetWatch>(&later).stalls;
        if left == 0 {
            break;
        }
    }
    expect(left == 0 && later.stalls().is_empty(), || {
        format!("{left} stalls were never taken in")
    })?;
    frames += later.frames;
    Ok(MarketReport {
        stalls,
        browsing,
        paid_cents,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_geo::{Geodetic, LocalFrame};
    use ow_math::DVec3;
    use ow_null::NullPhysics;

    #[test]
    fn a_market_is_held_on_its_day_and_sells() {
        let report = check_market(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.browsing >= 2, "{report:?}");
    }

    #[test]
    fn no_aeroplane_stands_where_a_market_is_held() {
        // How many aeroplanes stand about after a start there, in metres east and north, and
        // where the stalls are.
        let start_at = |(east_m, north_m): (f64, f64)| {
            let mut coast = Coast::with_town().unwrap();
            coast.footpath_north_m = Some(BACK_PATH_NORTH_M);
            let mut session = Session::start(Box::new(NullPhysics::new()), coast, |config| {
                for (rule, value) in [
                    ("traffic.density", 0.0),
                    ("street.market_weather", 0.0),
                    ("street.market_shops_least", 1.0),
                    ("street.market_days_a_week", 7.0),
                    ("time.fixed_hour", 10.0),
                ] {
                    config.rules.set(rule, value).unwrap();
                }
                let off = DVec3::new(east_m, 0.0, -north_m);
                let start = LocalFrame::at(config.start).to_world(off);
                config.start = Geodetic::from_ecef(start);
            })
            .unwrap();
            session.run("the stalls being set out", 12.0).unwrap();
            (session.planes(), session.stalls())
        };
        let (planes, stalls) = start_at((0.0, 0.0));
        assert!(planes == 1 && stalls.len() >= 8, "{planes} {stalls:?}");
        // The aeroplane has its place 30 m to the right of a start, which looks north.
        let (east_m, north_m) = stalls[stalls.len() / 2];
        let (planes, among) = start_at((east_m - 30.0, north_m));
        assert!(planes == 0 && among.len() >= 8, "{planes} {among:?}");
    }
}
