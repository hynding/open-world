//! The headless check of what is in a house.
//!
//! A player buys a tall house with its back in a hillside. Its door stands open higher than it was
//! and its rooms are less deep than others, for the ground climbs behind it. They walk in, up the
//! stairs and down again. Then they go out and break a window with a slingshot, and in a
//! game carried on from there it is still broken.

use super::equipment::from_bag;
use super::home::{at_the_door, out_from_door, walk_in};
use super::strike::resource;
use super::town::{choice_for, choose};
use super::traversal::walk_to;
use super::{Coast, Session, expect, lock};
use crate::play::DamageWatch;
use ow_built::{HomeRoom, WindowPane, home_rooms, window_panes};
use ow_destruction::{Condition, ObjectKey, ObjectKind};
use ow_geo::Geodetic;
use ow_math::DVec3;
use ow_port_physics::PhysicsPort;
use ow_session::SaveGame;

/// How high the house is, in metres, and how much the ground climbs behind its door for each metre.
const HIGH_M: f32 = 8.4;
const STEEP: f64 = 0.45;
/// How far before the house the player shoots from, in metres.
const SHOOTS_FROM_M: f64 = 7.0;
/// How high over the feet a slingshot is held, in metres.
const HELD_AT_M: f64 = 1.4;
/// How many shots the player has.
const SHOTS_MOST: u32 = 40;
/// How far the feet may be from the floor of a storey, in metres.
const ON_FLOOR_M: f64 = 0.2;

/// What the check of what is in a house measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IndoorsReport {
    /// How many steps higher the front door stands open than it was.
    pub steps: u32,
    /// How many metres less deep its rooms are than those of a house on level ground.
    pub less_deep_m: u32,
    /// How high the stairs took the player, in metres: 0 where nothing is solid.
    pub climbed_m: f64,
    /// How many shots the window took.
    pub shots: u32,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// Where a place is, in metres east and north of the start and over its height.
fn from_start(session: &Session, at: DVec3) -> (f64, f64, f64) {
    let local = session.frame.to_local(at);
    (local.x, -local.z, local.y)
}

/// Walks up the stairs of a room and down again. Returns how much higher the player stood, and the
/// game as it was kept up there.
fn up_and_down(session: &mut Session, room: &HomeRoom) -> Result<(f64, SaveGame), String> {
    let (foot, head) = room.stairs.ok_or("the house has no stairs")?;
    let (foot, head) = (from_start(session, foot), from_start(session, head));
    let below = walk_to(
        session,
        "walking to the stairs",
        (foot.0, foot.1),
        0.3,
        15.0,
    )?;
    walk_to(session, "climbing the stairs", (head.0, head.1), 0.3, 15.0)?;
    // The client draws whoever comes up steps a moment behind, so it is where they
    // stand that counts.
    let above = session.run("the game being kept", 2.0)?;
    let kept = resource(session);
    let climbed_m = above.height_m - below.height_m;
    walk_to(
        session,
        "coming down the stairs",
        (foot.0, foot.1),
        0.3,
        15.0,
    )?;
    let again = session.run("standing downstairs", 0.5)?;
    expect((again.height_m - below.height_m).abs() < ON_FLOOR_M, || {
        format!("the player went up from {below:?} and came down to {again:?}")
    })?;
    Ok((climbed_m, kept))
}

/// Carries on from a game that was left upstairs: that is where the player stands. Returns how
/// many frames it took.
fn carry_on_upstairs(
    physics: Box<dyn PhysicsPort>,
    coast: Coast,
    kept: SaveGame,
) -> Result<u32, String> {
    let left_m = kept.height_m.ok_or("the height was not kept")?;
    let mut session = Session::start(physics, coast, |config| config.load = Some(kept))?;
    let stands = session.run("standing upstairs again", 6.0)?;
    expect((stands.height_m - left_m).abs() < ON_FLOOR_M, || {
        format!("left {left_m:.2} m high upstairs, the player is at {stands:?}")
    })?;
    Ok(session.frames)
}

/// The window in the front wall that is lowest.
fn front_window(session: &Session, panes: &[WindowPane]) -> Result<WindowPane, String> {
    let door = out_from_door(session, 0.0)?;
    let ahead = out_from_door(session, 1.0)?;
    let out = (ahead.0 - door.0, ahead.1 - door.1);
    panes
        .iter()
        .filter(|pane| {
            let (east, north, _) = from_start(session, pane.middle);
            ((east - door.0) * out.0 + (north - door.1) * out.1).abs() < 0.5
        })
        .min_by(|a, b| {
            let up = |pane: &WindowPane| from_start(session, pane.middle).2;
            up(a).total_cmp(&up(b))
        })
        .copied()
        .ok_or_else(|| "the house has no window beside its door".to_owned())
}

/// Shoots at a window from before the house until it breaks. Returns how many shots that took.
fn break_window(session: &mut Session, window: &WindowPane) -> Result<u32, String> {
    let watch = |session: &Session| resource::<DamageWatch>(session);
    let (east_m, north_m, _) = from_start(session, window.middle);
    let high_m = Geodetic::from_ecef(window.middle).height_m;
    let (door, ahead) = (
        out_from_door(session, 0.0)?,
        out_from_door(session, SHOOTS_FROM_M)?,
    );
    let from = (east_m + ahead.0 - door.0, north_m + ahead.1 - door.1);
    walk_to(
        session,
        "walking to where the window is seen",
        from,
        0.4,
        30.0,
    )?;
    from_bag(session, "Slingshot", false)?;
    let mut shots = 0;
    while watch(session).windows_broken == 0 {
        expect(shots < SHOTS_MOST, || {
            format!("{shots} shots did not break the window")
        })?;
        let moment = session.run("aiming", 0.5)?;
        let (east, north) = (east_m - moment.east_m, north_m - moment.north_m);
        // A shot falls on its way up there.
        let aims_over_m = f64::from(shots % 8) * 0.2;
        let up = high_m - moment.height_m - HELD_AT_M + aims_over_m;
        session.set(|input| {
            input.heading_rad = east.atan2(north) as f32;
            input.pitch_rad = up.atan2(east.hypot(north)) as f32;
        });
        session.run("turning to it", 0.1)?;
        session.set(|input| input.strike_presses += 1);
        shots += 1;
    }
    session.run("the glass coming down", 1.0)?;
    let after = watch(session);
    expect(
        after.windows_broken == 1 && after.panes_open == 1 && after.shops_open == 0,
        || format!("one window should be broken and its wall open there: {after:?}"),
    )?;
    Ok(shots)
}

/// Goes through a house on a hillside on the adapter `physics` makes, up its stairs and down, and
/// breaks a window of it. Reports what was there, or says what went wrong.
pub fn check_indoors(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<IndoorsReport, String> {
    let hillside = || Coast::with_hillside(HIGH_M, STEEP);
    let solid = physics().capabilities().triangle_meshes;
    let coast = hillside()?;
    let tile = coast.house_tile()?;
    let load = SaveGame {
        health: 1.0,
        money_cents: 500_000,
        belongings: vec![
            ("slingshot".to_owned(), 1),
            ("rubber-balls".to_owned(), SHOTS_MOST),
        ],
        ..SaveGame::default()
    };
    let (mut session, _) = at_the_door(physics(), coast, Some(load), 1.0)?;
    session.set(|input| input.use_presses += 1);
    session.run("looking the house over", 0.2)?;
    let offer = session.status();
    let bought = choose(&mut session, choice_for(&offer, "Buy it")?)?;
    expect(choice_for(&bought, "Rest").is_ok(), || {
        format!("the house was not bought: {bought:?}")
    })?;
    choose(&mut session, 0)?;
    walk_in(&mut session)?;
    let house = ObjectKey::new(ObjectKind::Building, 0);
    let record = lock(&session.shared).damage.condition(tile.id, house);
    let opened = record.door_steps().zip(record.less_deep_m());
    let (steps, less_deep_m) = opened.ok_or("the player was not told that the door is open")?;
    expect(steps > 0 && less_deep_m > 0, || {
        format!("{steps} steps up into rooms {less_deep_m} m less deep, on a hillside")
    })?;
    let rooms = home_rooms(&tile, &|_| record.lost_walls);
    let ground = rooms.first().ok_or("the house has no rooms")?;
    let mut frames = 0;
    let climbed_m = if solid {
        let (climbed_m, kept) = up_and_down(&mut session, ground)?;
        frames += carry_on_upstairs(physics(), hillside()?, kept)?;
        let above = rooms.get(1).ok_or("the stairs lead to no storey")?;
        expect(
            (climbed_m - (above.floor_m - ground.floor_m)).abs() < ON_FLOOR_M,
            || format!("the stairs went up {climbed_m:.2} m: {ground:?}, {above:?}"),
        )?;
        climbed_m
    } else {
        0.0
    };
    for out_m in [-1.5, 0.0, 1.6] {
        let to = out_from_door(&session, out_m)?;
        walk_to(&mut session, "walking out of the house", to, 0.3, 15.0)?;
    }
    let window = front_window(&session, &window_panes(&tile, 0))?;
    let shots = break_window(&mut session, &window)?;
    let key = ObjectKey::window(0, window.number).ok_or("the window has no number")?;
    let told = lock(&session.shared).damage.condition(tile.id, key);
    expect(told == Condition::IN_PIECES, || {
        "the player was not told that the window is broken".to_owned()
    })?;
    session.run("the game being kept", 2.0)?;
    let save: SaveGame = resource(&session);
    let save = SaveGame::decode(&save.encode()).map_err(|error| error.to_string())?;
    frames += session.frames;
    drop(session);

    let mut session = Session::start(physics(), hillside()?, |config| {
        config.load = Some(save);
        let _ = config.rules.set("traffic.density", 0.0);
    })?;
    session.run("the houses being found", 5.0)?;
    let still = resource::<DamageWatch>(&session);
    let told = lock(&session.shared).damage.condition(tile.id, key);
    expect(
        still.panes_open == 1 && told == Condition::IN_PIECES,
        || format!("the window is whole again in the game carried on: {still:?}"),
    )?;
    frames += session.frames;
    Ok(IndoorsReport {
        steps,
        less_deep_m,
        climbed_m,
        shots,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_house_on_a_hillside_is_gone_through() {
        let report = check_indoors(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.steps > 0 && report.shots > 0, "{report:?}");
    }
}
