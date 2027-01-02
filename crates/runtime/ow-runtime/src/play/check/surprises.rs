//! The headless check of what nobody planned.
//!
//! People march through the street and the player walks along with them. In the hills a walker
//! is missing: the player asks whoever waits for them, finds them and brings them back. Bees
//! hang in a tree, sting whoever stays beside them, settle again, and are taken away by whom
//! the player calls. An aeroplane comes down on the beach and its pilot is asked how they are,
//! and another comes down in the sea. A road sags and falls in, and the player goes down into
//! the hole and comes out again.

use super::strike::resource;
use super::traversal::walk_to;
use super::{Coast, Session, expect};
use crate::play::server::{FarRescueWatch, OccasionWatch, Surprise, SurpriseWatch};
use ow_geo::Geodetic;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;
use ow_weather::WeatherKind;
use ow_wildlife::BeeMood;

/// How far north of the start the wide footpath runs for the march, and how wide it is, in
/// metres.
const PATH_NORTH_M: f64 = 70.0;
const PATH_WIDTH_M: f32 = 14.0;
/// How far north the trail runs that somebody waits on, in metres, and where the player looks
/// for them from, east and north of the start.
const TRAIL_NORTH_M: f64 = 170.0;
const WILD_AT_M: (f64, f64) = (40.0, 102.0);
/// How far north of the start the middle of the grove is, in metres.
const GROVE_NORTH_M: f64 = 60.0;
/// How deep a hole may be at the most, in metres.
const DEEP_M: f64 = 3.0;
/// The most a hole may leave the player stuck, in seconds.
const OUT_WITHIN_S: f64 = 60.0;

/// What is said of something that is there and is not anywhere.
const NOWHERE: &str = "it is gone again";

/// What the check of all this measured.
#[derive(Debug, Clone, PartialEq)]
pub struct SurpriseReport {
    /// How many marched.
    pub marching: usize,
    /// How far from the trail the walker was who was missing, in metres.
    pub hiker_away_m: f64,
    /// What the player got for bringing them back, in cents.
    pub reward_cents: i64,
    /// How many times bees stung the player.
    pub stings: u32,
    /// How far the first aeroplane rolled past where it was a second after it touched down, in
    /// metres.
    pub rolled_m: f64,
    /// How far down the player was in the hole, in metres, if there is anything solid.
    pub down_m: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

type Rule = (&'static str, f64);

/// What is off in every session: it is not what is looked at.
const QUIET: [Rule; 11] = [
    ("time.fixed_hour", 12.0),
    ("traffic.density", 0.0),
    ("traffic.parked_share", 0.0),
    ("rescue.calls_an_hour", 0.0),
    ("far_rescue.cliff_calls_an_hour", 0.0),
    ("far_rescue.adrift_calls_an_hour", 0.0),
    ("wildlife.density", 0.0),
    ("ecology.plants", 0.0),
    ("finds.wallet_every_s", 0.0),
    ("finds.dog_every_s", 0.0),
    ("street.buskers", 0.0),
];

fn begin(physics: Box<dyn PhysicsPort>, coast: Coast, rules: &[Rule]) -> Result<Session, String> {
    let mut session = Session::start(physics, coast, |config| {
        let _ = config
            .rules
            .set("weather.fixed", f64::from(WeatherKind::Clear.number()));
        for (rule, value) in QUIET.iter().chain(rules) {
            let _ = config.rules.set(rule, *value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    Ok(session)
}

/// Lets time go by until the watch says that something is so.
fn wait(
    session: &mut Session,
    what: &str,
    within_s: u32,
    is_so: impl Fn(&SurpriseWatch) -> bool,
) -> Result<SurpriseWatch, String> {
    for _ in 0..within_s * 4 {
        let watch: SurpriseWatch = resource(session);
        if is_so(&watch) {
            return Ok(watch);
        }
        session.run(what, 0.25)?;
    }
    let watch: SurpriseWatch = resource(session);
    Err(format!(
        "{what} did not come about: {watch:?}; the player is told {:?}",
        session.status().prompt
    ))
}

fn ask_for(session: &mut Session, surprise: Surprise) -> Result<(), String> {
    let server = session.simulation.server_mut().ok_or("no server half")?;
    server.world_mut().insert_resource(surprise);
    Ok(())
}

fn plan(session: &Session, at: Geodetic) -> (f64, f64) {
    session.around(&[at])[0]
}

/// Walks up to something, presses the use control, and says what the player was told.
fn uses(
    session: &mut Session,
    what: &str,
    (at, within_m): (Geodetic, f64),
    offered: &str,
) -> Result<String, String> {
    let at = plan(session, at);
    walk_to(session, what, at, within_m, 120.0)?;
    session.set(|input| input.forward = 0.0);
    // What was said before is out of the way by then.
    for _ in 0..40 {
        if session.status().prompt.contains(offered) {
            break;
        }
        session.run(what, 0.25)?;
    }
    let prompt = session.status().prompt;
    expect(prompt.contains(offered), || {
        format!("{what}: it says {prompt:?} and not {offered:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.run(what, 0.3)?;
    Ok(session.status().prompt)
}

/// Runs through all of it with the adapter `physics` makes and reports how it went, or says
/// what went wrong.
pub fn check_surprises(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<SurpriseReport, String> {
    let (marching, mut frames) = march(physics())?;
    let (hiker_away_m, reward_cents, took) = lost_hiker(physics())?;
    frames += took;
    let (stings, took) = bees(physics())?;
    frames += took;
    let (rolled_m, took) = landing(physics())?;
    frames += took;
    frames += ditching(physics())?;
    let (down_m, took) = sinkhole(physics())?;
    frames += took;
    Ok(SurpriseReport {
        marching,
        hiker_away_m,
        reward_cents,
        stings,
        rolled_m,
        down_m,
        frames,
    })
}

fn march(physics: Box<dyn PhysicsPort>) -> Result<(usize, u32), String> {
    let mut coast = Coast::with_town()?;
    coast.footpath_north_m = Some(PATH_NORTH_M);
    coast.footpath_width_m = PATH_WIDTH_M;
    let rules = [("march.days_a_week", 7.0), ("march.joins_after_s", 6.0)];
    let mut session = begin(physics, coast, &rules)?;
    let mut watch = OccasionWatch::default();
    for _ in 0..40 {
        session.run("looking down the street", 0.5)?;
        watch = resource(&session);
        if !watch.marching.is_empty() {
            break;
        }
    }
    let marching = watch.marching.len();
    expect(marching >= 15 && watch.march_for.is_some(), || {
        format!("hardly anybody marches: {watch:?}")
    })?;
    // Somebody of the march says what it is about, and the player goes along.
    let mut asked = String::new();
    for _ in 0..400 {
        watch = resource(&session);
        if watch.marched_along > 0 {
            break;
        }
        let here = session.run("walking along", 0.05)?;
        let away = |at: &(f64, f64)| (at.0 - here.east_m).hypot(at.1 - here.north_m);
        let at = session.around(&watch.marching);
        let Some(to) = at.iter().min_by(|a, b| away(a).total_cmp(&away(b))) else {
            break;
        };
        let (to, far) = (*to, away(to) > 1.6);
        session.set(|input| {
            input.heading_rad = (to.0 - here.east_m).atan2(to.1 - here.north_m) as f32;
            input.forward = if far { 1.0 } else { 0.0 };
        });
        if asked.is_empty()
            && session
                .status()
                .prompt
                .contains("ask what the march is about")
        {
            session.set(|input| input.use_presses += 1);
            session.run("asking", 0.2)?;
            asked = session.status().prompt;
        }
        session.run("walking along", 0.1)?;
    }
    expect(watch.march_asked == 1 && watch.marched_along == 1, || {
        format!("the player was not part of it, and was told {asked:?}: {watch:?}")
    })?;
    Ok((marching, session.frames))
}

fn lost_hiker(physics: Box<dyn PhysicsPort>) -> Result<(f64, i64, u32), String> {
    let mut coast = Coast::new()?;
    coast.footpath_north_m = Some(TRAIL_NORTH_M);
    let mut session = begin(physics, coast, &[("lost_hiker.every_s", 0.0)])?;
    walk_to(&mut session, "into the hills", WILD_AT_M, 2.0, 60.0)?;
    ask_for(&mut session, Surprise::LostHiker)?;
    let watch = wait(&mut session, "somebody missing", 60, |watch| {
        watch.friend.is_some() && watch.hiker.is_some()
    })?;
    let (friend, hiker) = (watch.friend.ok_or(NOWHERE)?, watch.hiker.ok_or(NOWHERE)?);
    let money_cents = session.status().money_cents;
    let said = uses(
        &mut session,
        "to whoever waits",
        (friend, 1.6),
        "ask who is missing",
    )?;
    expect(said.contains("did not come back"), || {
        format!("nobody says who is missing: {said:?}")
    })?;
    uses(&mut session, "to the walker", (hiker, 1.6), "help them up")?;
    let back = plan(&session, friend);
    // As fast as somebody walks who has hurt a foot.
    for _ in 0..4_000 {
        let watch: SurpriseWatch = resource(&session);
        if watch.hikers_back.0 > 0 {
            break;
        }
        let here = session.run("going back", 0.1)?;
        let their = watch.hiker.map(|at| plan(&session, at));
        let is_near = their.is_some_and(|at| {
            (at.0 - here.east_m).hypot(at.1 - here.north_m) < 5.0
                && (back.0 - here.east_m).hypot(back.1 - here.north_m) > 1.5
        });
        session.set(|input| {
            input.heading_rad = (back.0 - here.east_m).atan2(back.1 - here.north_m) as f32;
            input.forward = if is_near { 1.0 } else { 0.0 };
        });
    }
    let watch: SurpriseWatch = resource(&session);
    let reward_cents = session.status().money_cents - money_cents;
    expect(watch.hikers_back == (1, 0) && reward_cents > 0, || {
        format!("{reward_cents} cents for bringing them back: {watch:?}")
    })?;
    let away_m = friend.to_ecef().distance(hiker.to_ecef());
    Ok((away_m, reward_cents, session.frames))
}

fn bees(physics: Box<dyn PhysicsPort>) -> Result<(u32, u32), String> {
    let mut coast = Coast::new()?;
    coast.grove_north_m = Some(GROVE_NORTH_M);
    let rules = [
        ("bees.square_share", 0.0),
        ("bees.keeper_comes_s", 1.0),
        ("bees.keeper_works_s", 3.0),
    ];
    let mut session = begin(physics, coast, &rules)?;
    ask_for(&mut session, Surprise::Bees)?;
    let watch = wait(&mut session, "bees in a tree", 30, |watch| {
        watch.bees.is_some()
    })?;
    let tree = watch.bees.map(|(at, _)| at).ok_or(NOWHERE)?;
    // Whoever stays beside them is stung, and has peace again far enough off.
    let at = plan(&session, tree);
    walk_to(&mut session, "to the tree", at, 1.8, 60.0)?;
    let watch = wait(&mut session, "being stung", 25, |watch| watch.stings >= 2)?;
    let stings = watch.stings;
    let health = session.status().health;
    expect(health < 0.99 && health > 0.3, || {
        format!("after {stings} stings {health} of the health is left")
    })?;
    walk_to(
        &mut session,
        "away from them",
        (at.0, at.1 - 48.0),
        2.0,
        40.0,
    )?;
    wait(
        &mut session,
        "the bees settling",
        40,
        |watch| matches!(watch.bees, Some((at, BeeMood::Resting)) if at.to_ecef().distance(tree.to_ecef()) < 0.5),
    )?;
    uses(
        &mut session,
        "near the tree",
        (tree, 9.0),
        "call a beekeeper",
    )?;
    wait(&mut session, "a beekeeper", 90, |watch| {
        watch.beekeeper.is_some()
    })?;
    wait(&mut session, "the bees in a box", 120, |watch| {
        watch.swarms_boxed == 1 && watch.bees.is_none()
    })?;
    Ok((stings, session.frames))
}

fn landing(physics: Box<dyn PhysicsPort>) -> Result<(f64, u32), String> {
    let rules = [("forced_landing.every_s", 0.0)];
    let mut session = begin(physics, Coast::new()?, &rules)?;
    ask_for(&mut session, Surprise::Landing)?;
    wait(&mut session, "an aeroplane in trouble", 60, |watch| {
        watch.aeroplane.is_some()
    })?;
    expect(session.status().prompt.contains("in trouble"), || {
        format!("the player is told {:?}", session.status().prompt)
    })?;
    // From high up down to the sand, never under it.
    let mut lowest_m = f64::MAX;
    let mut touched: Option<Geodetic> = None;
    let mut before: Option<Geodetic> = None;
    let mut watch = SurpriseWatch::default();
    for _ in 0..1_200 {
        session.run("watching it", 0.1)?;
        watch = resource(&session);
        let Some((at, speed_m_s)) = watch.aeroplane else {
            break;
        };
        lowest_m = lowest_m.min(at.height_m);
        if touched.is_none() && before.is_some_and(|was| was.height_m - at.height_m < 0.03) {
            touched = Some(at);
        }
        before = Some(at);
        if watch.came_down.0 == 1 && speed_m_s <= 0.0 {
            break;
        }
    }
    expect(watch.came_down == (1, 0) && lowest_m > 0.3, || {
        format!("it did not come down on the sand, {lowest_m} m up at the least: {watch:?}")
    })?;
    let rolled_m = match (touched, watch.aeroplane) {
        (Some(from), Some((to, _))) => from.to_ecef().distance(to.to_ecef()),
        _ => 0.0,
    };
    let watch = wait(&mut session, "the pilot", 10, |watch| watch.pilot.is_some())?;
    let pilot = watch.pilot.ok_or(NOWHERE)?;
    let said = uses(&mut session, "to the pilot", (pilot, 1.6), "ask the pilot")?;
    expect(said.contains("The engine quit"), || {
        format!("the pilot says {said:?}")
    })?;
    Ok((rolled_m, session.frames))
}

fn ditching(physics: Box<dyn PhysicsPort>) -> Result<u32, String> {
    let rules = [
        ("forced_landing.every_s", 0.0),
        ("forced_landing.floats_s", 8.0),
    ];
    let mut session = begin(physics, Coast::new()?, &rules)?;
    ask_for(&mut session, Surprise::Ditching)?;
    wait(&mut session, "an aeroplane in the water", 120, |watch| {
        watch.came_down == (0, 1)
    })?;
    session.run("the pilot getting out", 6.0)?;
    let rescue: FarRescueWatch = resource(&session);
    expect(rescue.someone.is_some(), || {
        format!("nobody waits in the water: {rescue:?}")
    })?;
    // It goes under and is gone.
    wait(&mut session, "it going under", 60, |watch| {
        watch.aeroplane.is_none()
    })?;
    Ok(session.frames)
}

fn sinkhole(physics: Box<dyn PhysicsPort>) -> Result<(f64, u32), String> {
    let is_solid = physics.capabilities().collisions;
    let coast = Coast::with_town()?;
    let rules = [("sinkhole.sags_s", 3.0)];
    let mut session = begin(physics, coast, &rules)?;
    ask_for(&mut session, Surprise::Sinkhole)?;
    let watch = wait(&mut session, "a road that sags", 60, |watch| {
        watch.sinkhole.is_some()
    })?;
    let (at, across_m, is_open) = watch.sinkhole.ok_or(NOWHERE)?;
    expect(!is_open && (3.0..9.0).contains(&across_m), || {
        format!("it is open at once or of no size: {watch:?}")
    })?;
    wait(&mut session, "the road falling in", 30, |watch| {
        watch.sinkholes == 1 && matches!(watch.sinkhole, Some((_, _, true)))
    })?;
    session.dug_m = DEEP_M;
    if !is_solid {
        return Ok((0.0, session.frames));
    }
    let to = plan(&session, at);
    let edge = walk_to(&mut session, "to its edge", to, across_m * 0.5 + 1.5, 60.0)?;
    let way = (to.0 - edge.east_m, to.1 - edge.north_m);
    walk_to(&mut session, "into the hole", to, 0.6, 30.0)?;
    // Its floor falls from the middle to the side across from where the earth has slipped.
    let mut down_m = 0.0_f64;
    for side in 0..4 {
        let turned = f64::from(side) * std::f64::consts::FRAC_PI_2;
        let (sin, cos) = turned.sin_cos();
        let there = (to.0 + sin * across_m * 0.3, to.1 + cos * across_m * 0.3);
        let _ = walk_to(&mut session, "about its floor", there, 0.4, 3.0);
        let down = session.run("standing in it", 0.3)?;
        down_m = down_m.max(at.height_m - down.height_m);
        let _ = walk_to(&mut session, "back to its middle", to, 0.6, 3.0);
    }
    expect(down_m > 1.2, || {
        format!("the player is no more than {down_m:.2} m down")
    })?;
    // One gets out somewhere: where the earth has slipped it is not steep.
    let begins = way.0.atan2(way.1);
    for side in 0..8 {
        let turned = begins + f64::from(side) * std::f64::consts::FRAC_PI_4;
        let out = (
            to.0 + turned.sin() * (across_m * 0.5 + 2.0),
            to.1 + turned.cos() * (across_m * 0.5 + 2.0),
        );
        if walk_to(
            &mut session,
            "out of the hole",
            out,
            0.8,
            OUT_WITHIN_S / 8.0,
        )
        .is_ok()
        {
            return Ok((down_m, session.frames));
        }
    }
    Err("nobody gets out of the hole".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    // One test for each, so that they run beside one another.
    #[test]
    fn people_march_and_a_player_goes_along() {
        assert!(march(Box::new(NullPhysics::new())).unwrap().0 >= 15);
    }

    #[test]
    fn a_walker_who_is_missing_is_found_and_brought_back() {
        assert!(lost_hiker(Box::new(NullPhysics::new())).unwrap().1 > 0);
    }

    #[test]
    fn bees_sting_whoever_stays_and_are_fetched() {
        assert!(bees(Box::new(NullPhysics::new())).unwrap().0 >= 2);
    }

    #[test]
    fn an_aeroplane_comes_down_on_the_beach() {
        assert!(landing(Box::new(NullPhysics::new())).unwrap().0 > 50.0);
    }

    #[test]
    fn an_aeroplane_comes_down_in_the_sea() {
        ditching(Box::new(NullPhysics::new())).unwrap();
    }

    #[test]
    fn a_road_falls_in() {
        sinkhole(Box::new(NullPhysics::new())).unwrap();
    }
}
