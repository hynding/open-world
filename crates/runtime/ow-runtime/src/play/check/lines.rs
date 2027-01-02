//! The headless check of lines shot between things far apart, and of felling a tree.
//!
//! The player hooks a line to the ground well north of a parked car and to the car, has the
//! winch take it in, and the car must come along until they let it go. Two hooks in the ground
//! must be refused. Then they fell a tree with an axe: it must take several blows, come down
//! and leave lumber. An adapter without collisions has nothing to hook.

use super::apart::stand_at;
use super::sound::said;
use super::strike::resource;
use super::traversal::walk_to;
use super::{Coast, GROVE_GAP_M, GROVE_SIDE, Session, expect};
use crate::play::{DamageWatch, HaulWatch};
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;
use ow_sound::NoiseKind;

/// Where the parked car is, in metres east and north of the start.
const CAR_M: (f64, f64) = (3.5, 7.0);
/// Where the player hooks the ground, in metres east and north of the start.
const GROUND_M: (f64, f64) = (3.5, 32.0);
/// How high the hand is that shoots, in metres.
const HAND_M: f64 = 1.3;
/// How long the winch turns, in seconds.
const WINDS_S: f64 = 3.0;
/// The most blows the tree may take.
const MOST_BLOWS: u32 = 15;

/// Which tree they fell, in metres east and north of the start: the middle one of the grove's
/// near side, and how far that is from the middle of the grove.
const TREE_M: (f64, f64) = (0.0, 24.0);
const GROVE_REACH_M: f64 = GROVE_GAP_M * (GROVE_SIDE / 2) as f64;

/// What the check of lines measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LinesReport {
    /// How long the line was when it was shot, in metres.
    pub long_m: f64,
    /// How far the winch brought the car, in metres.
    pub came_m: f64,
    /// How many frames the session took.
    pub frames: u32,
}

/// What the check of felling measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FellingReport {
    /// How many blows the tree took.
    pub blows: u32,
    /// How many frames the session took.
    pub frames: u32,
}

/// The two ends of the first line, in metres east and north of the start.
fn ends(session: &Session) -> Option<[(f64, f64); 2]> {
    let watch: HaulWatch = resource(session);
    let ends = watch.ropes.first()?;
    Some(ends.map(|place| {
        let local = session.frame.to_local(place.to_ecef());
        (local.x, -local.z)
    }))
}

fn apart((a, b): ((f64, f64), (f64, f64))) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// Shoots at what is `up_m` metres over the ground so far east and north of the start, and
/// returns what the player is told.
fn shoot(session: &mut Session, at: (f64, f64), up_m: f64) -> Result<String, String> {
    let from = session.run("standing with the launcher", 0.2)?;
    let (east, north) = (at.0 - from.east_m, at.1 - from.north_m);
    session.set(|input| {
        input.heading_rad = east.atan2(north) as f32;
        input.pitch_rad = (up_m - HAND_M).atan2(east.hypot(north)) as f32;
    });
    session.run("aiming", 0.3)?;
    session.set(|input| input.strike_presses += 1);
    session.run("shooting", 0.3)?;
    Ok(session.status().prompt)
}

/// Ties a car to the ground on the adapter `physics` and winds it in, and reports how far it
/// came, `None` when the adapter has nothing to hook, or says what went wrong.
pub fn check_lines(physics: Box<dyn PhysicsPort>) -> Result<Option<LinesReport>, String> {
    if !physics.capabilities().collisions {
        return Ok(None);
    }
    let mut session = Session::start(physics, Coast::new()?, |config| {
        config.carries = vec![("line-launcher".to_owned(), 1)];
        let _ = config.rules.set("economy.starter_gear", 0.0);
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("the car being put out", 1.0)?;
    let shows = session.status();
    expect(shows.throws.is_some(), || {
        format!("nothing shows where the hook goes: {:?}", shows.prompt)
    })?;

    let told = shoot(&mut session, GROUND_M, 0.0)?;
    expect(told.contains("One end holds"), || {
        format!("the first hook did not hold: {told:?}")
    })?;
    let told = shoot(&mut session, (GROUND_M.0 - 3.0, GROUND_M.1), 0.0)?;
    expect(told.contains("Neither"), || {
        format!("a line between two places on the ground was taken: {told:?}")
    })?;
    let told = shoot(&mut session, CAR_M, 0.7)?;
    let watch: HaulWatch = resource(&session);
    expect(watch.lines_shot == 1, || {
        format!("no line was shot between the two: {told:?}")
    })?;
    let at = ends(&session).ok_or("the line is not out")?;
    let long_m = apart((at[0], at[1]));
    session.run("the line lying", 1.0)?;
    let still = ends(&session).ok_or("the line is not out")?;
    expect(apart((still[1], at[1])) < 0.2, || {
        format!("the car was pulled before the winch turned: {at:?} then {still:?}")
    })?;

    session.set(|input| input.push_presses += 1);
    session.run("the winch turning", WINDS_S)?;
    let drawn = ends(&session).ok_or("the line parted")?;
    let came_m = apart((drawn[1], at[1]));
    let watch: HaulWatch = resource(&session);
    expect(
        watch.lines_reeling == 1 && came_m > 4.0 && apart((drawn[0], at[0])) < 0.05,
        || format!("the winch brought the car {came_m:.1} m: {drawn:?}"),
    )?;
    let winds = f64::from(said(&session, NoiseKind::Winch));
    expect((winds - WINDS_S).abs() <= 1.0, || {
        format!("a winch that turns for {WINDS_S} s was said {winds} times")
    })?;
    expect(apart((drawn[0], drawn[1])) < long_m - 4.0, || {
        "the car did not come nearer to the hook".to_owned()
    })?;

    // Let go: it rolls on a little and stands.
    session.set(|input| input.crouch = true);
    session.run("stooping", 0.3)?;
    session.set(|input| input.strike_presses += 1);
    session.run("letting go", 0.3)?;
    session.set(|input| input.crouch = false);
    expect(ends(&session).is_none(), || {
        "the line was not let go".to_owned()
    })?;
    session.run("the car standing", 4.0)?;
    let told = shoot(&mut session, GROUND_M, 0.0)?;
    expect(told.contains("One end holds"), || {
        format!("the launcher shoots no more: {told:?}")
    })?;
    Ok(Some(LinesReport {
        long_m,
        came_m,
        frames: session.frames,
    }))
}

/// Fells a tree by hand on the adapter `physics` and reports how many blows it took, or says
/// what went wrong.
pub fn check_felling(physics: Box<dyn PhysicsPort>) -> Result<FellingReport, String> {
    let mut coast = Coast::new()?;
    coast.grove_north_m = Some(TREE_M.1 + GROVE_REACH_M);
    let mut session = Session::start(physics, coast, |config| {
        config.carries = vec![("axe".to_owned(), 1)];
        let _ = config.rules.set("economy.starter_gear", 0.0);
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    let tree = TREE_M;
    let before = (tree.0, tree.1 - 1.0);
    stand_at(&mut session, "walking to the tree", before)?;
    session.set(|input| input.heading_rad = 0.0);
    session.run("facing the tree", 0.3)?;
    let shows = session.status().prompt;
    expect(shows.contains("chops at the tree"), || {
        format!("nothing offers to fell the tree: {shows:?}")
    })?;
    let mut blows = 0;
    while resource::<DamageWatch>(&session).felled_by_hand == 0 {
        expect(blows < MOST_BLOWS, || {
            format!("the tree stands after {blows} blows")
        })?;
        session.set(|input| input.strike_presses += 1);
        session.run("chopping", 1.2)?;
        blows += 1;
    }
    let told = session.status().prompt;
    expect(blows >= 3 && told.contains("lumber"), || {
        format!("{blows} blows, and then: {told:?}")
    })?;
    session.run("the tree falling", 6.0)?;
    let near = (tree.0, tree.1 - 0.9);
    walk_to(&mut session, "walking to the lumber", near, 0.4, 20.0)?;
    session.run("standing by the lumber", 0.3)?;
    let offered = session.status().prompt;
    expect(offered.contains("umber"), || {
        format!("no lumber lies by the stump: {offered:?}")
    })?;
    Ok(FellingReport {
        blows,
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn an_adapter_without_collisions_has_nothing_to_hook() {
        assert_eq!(check_lines(Box::new(NullPhysics::new())).unwrap(), None);
    }

    #[test]
    fn a_tree_comes_down_to_an_axe() {
        let report = check_felling(Box::new(NullPhysics::new())).unwrap();
        assert!(report.blows >= 3, "{report:?}");
    }
}
