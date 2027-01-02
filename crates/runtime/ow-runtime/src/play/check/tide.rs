//! The headless check of the tide.
//!
//! Sessions on the made-up coast cover the morning of the highest tide of
//! 2022, with the clock running fast. In one a player swims off the beach at
//! high water and rests; by low water the sea must have left them standing on
//! the sand. In the other a player sits in the boat, which must go down with
//! the sea. Where the adapter has triangle meshes, a player in a third stands on a dock that
//! must go down with it as well, and takes one of the things that stand about there apart with a
//! wrench, which must have gone down too. All are told where it stands, and that must be where it stood on
//! the day.

use super::equipment::from_bag;
use super::strike::resource;
use super::traversal::walk_to;
use super::{Coast, Session, expect};
use crate::play::DamageWatch;
use ow_built::PavedKind;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;
use ow_sky::WorldTime;

/// How many times faster than real the clock runs.
const CLOCK_TIMES: f64 = 400.0;
/// The hours of the day looked at, in universal time: from two hours before
/// high water to a little after low water.
const FROM_UTC_H: u32 = 14;
const FOR_H: f64 = 10.2;
/// How far north of the start the player swims to, in metres: over sand that
/// high water covers 2.4 m deep and low water leaves dry.
const SWIM_NORTH_M: f64 = -71.5;
/// Where the boat is moored, in metres north of the start.
const BOAT_NORTH_M: f64 = -78.0;
/// The dock: where its middle is, in metres east and north of the start, how wide and how long
/// it is, and how far north of the start the player waits on it, in metres.
const DOCK_M: ((f64, f64), (f64, f64)) = ((14.0, -75.0), (3.0, 60.0));
const WAITS_NORTH_M: f64 = -95.0;
/// How far apart they stop on the way back to look for something to take apart, in metres, and
/// how many times at most.
const STOPS_APART_M: f64 = 1.5;
const MOST_STOPS: u32 = 20;
/// How high its deck is over the sea, in metres.
const DECK_OVER_M: f64 = 0.5;
/// The highest and the lowest level of the sea on the day, in metres, and how
/// far the sea told may be from it.
const DAY_M: (f64, f64) = (2.10, -0.58);
const LEVEL_SLACK_M: f64 = 0.1;
/// How near its highest and its lowest the sea counts as high and as low water, in metres.
/// It is so for long enough that breakers, which lift a boat as they pass, even out.
const NEAR_TURN_M: f64 = 0.5;

/// What the check of the tide measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TideReport {
    /// The highest level of the sea told, in metres.
    pub high_m: f64,
    /// The lowest, in metres.
    pub low_m: f64,
    /// How far the boat went down from high to low water, breakers evened out, in metres.
    pub boat_fell_m: f64,
    /// How far a player on a dock went down in the same time, in metres, where the adapter
    /// can hold them up on it.
    pub dock_fell_m: Option<f64>,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// The lowest and the highest of something, in metres.
#[derive(Clone, Copy)]
struct Reach(f64, f64);

impl Reach {
    const NONE: Self = Self(f64::INFINITY, f64::NEG_INFINITY);

    fn take(&mut self, height_m: f64) {
        self.0 = self.0.min(height_m);
        self.1 = self.1.max(height_m);
    }
}

/// Begins a session on the morning of the tide.
fn morning(physics: Box<dyn PhysicsPort>, coast: Coast) -> Result<Session, String> {
    let mut session = Session::start(physics, coast, |config| {
        config.carries = vec![("wrench".to_owned(), 1)];
        config.start_time = WorldTime::from_utc(2022, 12, 23, FROM_UTC_H, 0, 0.0);
        for (name, value) in [("tide.enabled", 1.0), ("time.speed", CLOCK_TIMES)] {
            let _ = config.rules.set(name, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    Ok(session)
}

/// Lets the morning go by. Gives the levels of the sea that were told, and how far the player
/// went down with it from high to low water, in metres.
fn wait_for_low_water(session: &mut Session) -> Result<(Reach, f64), String> {
    let until = WorldTime::from_utc(2022, 12, 23, FROM_UTC_H, 0, 0.0).plus_seconds(FOR_H * 3_600.0);
    let (mut sea, mut heights) = (Reach::NONE, Vec::new());
    while session.status().world_seconds < until.unix_seconds {
        let Some(moment) = session.step()? else {
            continue;
        };
        let level_m = f64::from(session.status().sea_level_m);
        sea.take(level_m);
        heights.push((level_m, moment.height_m - level_m));
    }
    // How high above the sea they mostly were while it stood as `is_then` says.
    let above_m = |is_then: &dyn Fn(f64) -> bool| {
        let then = heights.iter().filter(|(level_m, _)| is_then(*level_m));
        let mut then: Vec<f64> = then.map(|(_, up_m)| *up_m).collect();
        then.sort_by(f64::total_cmp);
        then.get(then.len() / 2).copied().unwrap_or(f64::NAN)
    };
    let at_high_m = above_m(&|level_m| level_m > sea.1 - NEAR_TURN_M);
    let at_low_m = above_m(&|level_m| level_m < sea.0 + NEAR_TURN_M);
    Ok((sea, sea.1 - sea.0 + at_high_m - at_low_m))
}

/// Has a player on the dock find something that stands there, take it apart and put it together
/// again.
fn take_apart_on_the_dock(session: &mut Session) -> Result<(), String> {
    let mut said = String::new();
    for stop in 0..MOST_STOPS {
        let north_m = WAITS_NORTH_M + f64::from(stop) * STOPS_APART_M;
        let to = (DOCK_M.0.0, north_m);
        walk_to(session, "going along the dock", to, 0.5, 20.0)?;
        session.set(|input| input.forward = 0.0);
        session.run("looking about", 0.5)?;
        said = from_bag(session, "Wrench", false)?.panel[1].clone();
        if said.contains("you took the") {
            break;
        }
    }
    let seen: DamageWatch = resource(session);
    expect(
        said.contains("you took the") && seen.fittings_down == 1,
        || format!("nothing on the dock could be taken apart: {said:?}, {seen:?}"),
    )?;
    session.run("it lying there", 1.0)?;
    let told = from_bag(session, "Wrench", false)?;
    expect(told.panel[1].contains("together again"), || {
        format!("it was not put back on the dock: {:?}", told.panel)
    })
}

/// Lets the tide go out under a swimmer and a boat on the adapters `physics`
/// makes and reports how it went, or says what went wrong.
pub fn check_tide(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<TideReport, String> {
    use PlayerActivity::{Boating, OnFoot, Swimming};
    let mut session = morning(physics(), Coast::new()?)?;
    walk_to(&mut session, "swimming out", (0.0, SWIM_NORTH_M), 2.0, 60.0)?;
    session.set(|input| input.forward = 0.0);
    let afloat = session.status().activity;
    expect(afloat == Swimming, || {
        format!("at high water the player should swim, not be {afloat:?}")
    })?;
    let (sea, _) = wait_for_low_water(&mut session)?;
    for (what, told_m, day_m) in [("high", sea.1, DAY_M.0), ("low", sea.0, DAY_M.1)] {
        expect((told_m - day_m).abs() < LEVEL_SLACK_M, || {
            format!("{what} water at {told_m:.2} m, not {day_m:.2} m as on the day")
        })?;
    }
    let ashore = session.status().activity;
    expect(ashore == OnFoot, || {
        format!("at low water the player should stand on the sand, not be {ashore:?}")
    })?;
    let mut frames = session.frames;
    drop(session);

    let mut session = morning(physics(), Coast::new()?)?;
    walk_to(
        &mut session,
        "swimming to the boat",
        (0.0, BOAT_NORTH_M),
        2.0,
        60.0,
    )?;
    session.set(|input| {
        input.forward = 0.0;
        input.use_presses += 1;
    });
    session.until("getting into the boat", 3.0, |m| m.activity == Boating)?;
    session.run("settling in the boat", 2.0)?;
    let (sea, boat_fell_m) = wait_for_low_water(&mut session)?;
    let sea_fell_m = sea.1 - sea.0;
    expect((boat_fell_m - sea_fell_m).abs() < LEVEL_SLACK_M, || {
        format!("the sea fell {sea_fell_m:.2} m and the boat {boat_fell_m:.2} m")
    })?;
    frames += session.frames;
    drop(session);
    let dock_fell_m = if physics().capabilities().triangle_meshes {
        let (fell_m, more) = on_the_dock(physics())?;
        frames += more;
        Some(fell_m)
    } else {
        None
    };

    Ok(TideReport {
        high_m: sea.1,
        low_m: sea.0,
        boat_fell_m,
        dock_fell_m,
        frames,
    })
}

/// Walks out on a dock at high water and waits there for low water. Gives how far it went down
/// under the player, in metres, and how many frames that took.
fn on_the_dock(physics: Box<dyn PhysicsPort>) -> Result<(f64, u32), String> {
    let mut coast = Coast::new()?;
    let (at, size) = DOCK_M;
    coast.grounds.push((PavedKind::Dock, at, size));
    let mut session = morning(physics, coast)?;
    let begins = at.1 + size.1 * 0.5 + 4.0;
    walk_to(
        &mut session,
        "walking to the dock",
        (at.0, begins),
        0.6,
        40.0,
    )?;
    walk_to(
        &mut session,
        "going out on the dock",
        (at.0, WAITS_NORTH_M),
        0.6,
        40.0,
    )?;
    session.set(|input| input.forward = 0.0);
    let over_m = |session: &mut Session| -> Result<f64, String> {
        let at = session.run("standing on the dock", 1.0)?;
        Ok(at.height_m - f64::from(session.status().sea_level_m))
    };
    let high_m = over_m(&mut session)?;
    let (sea, fell_m) = wait_for_low_water(&mut session)?;
    let low_m = over_m(&mut session)?;
    for (when, over_m) in [("high", high_m), ("low", low_m)] {
        let is_on_deck = (over_m - DECK_OVER_M).abs() < LEVEL_SLACK_M;
        expect(is_on_deck, || {
            format!("at {when} water the player is {over_m:.2} m over the sea on a dock")
        })?;
    }
    let is_on_foot = session.status().activity == PlayerActivity::OnFoot;
    let sea_fell_m = sea.1 - sea.0;
    expect(
        is_on_foot && (fell_m - sea_fell_m).abs() < LEVEL_SLACK_M,
        || format!("the sea fell {sea_fell_m:.2} m and the dock {fell_m:.2} m"),
    )?;
    take_apart_on_the_dock(&mut session)?;
    Ok((fell_m, session.frames))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tide_leaves_a_swimmer_on_the_sand_and_lowers_the_boat() {
        let report = check_tide(|| Box::new(ow_null::NullPhysics::new())).unwrap();
        assert!(report.boat_fell_m > 2.0, "{report:?}");
    }
}
