//! The headless check that walls stop whoever is off the ground.
//!
//! A player on a jetpack flies at the south wall of the house and is held
//! by it, and an aeroplane driven at a building is wrecked by it. A boat and
//! a submersible are driven at a block that stands in the sea. Someone who has
//! nothing left after riding a bicycle at a wall falls off it.

use super::traversal::{swim_round_the_boat, walk_to};
use super::{Coast, HOUSE_HALF_DEPTH_M, HOUSE_HALF_WIDTH_M, HOUSE_NORTH_M, Session, expect};
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;
use ow_vehicles::{BoatRules, SubRules};

/// How far north of the start the building ahead of the aeroplane stands,
/// in metres.
const HANGAR_NORTH_M: f64 = 80.0;
/// Where the block ahead of the bicycle stands, in metres north.
const BLOCK_NORTH_M: f64 = 50.0;
/// How far through a wall counts as inside, in metres.
const INSIDE_M: f64 = 0.1;

/// What the check of walls measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WallsReport {
    /// How far short of the wall the jetpack was held, in metres.
    pub held_off_m: f64,
    /// The health the pilot lost when the aeroplane hit, 0 to 1.
    pub pilot_hurt: f32,
    /// The health lost by whoever drove the boat into the block, 0 to 1.
    pub helm_hurt: f32,
    /// How far along the block the boat slid once it was turned, in metres.
    pub slid_m: f64,
}

/// Where the block in the sea stands, in metres north of the start: its
/// middle, and the face towards the shore.
const MOLE_NORTH_M: f64 = -150.0;
const MOLE_FACE_M: f64 = MOLE_NORTH_M + HOUSE_HALF_DEPTH_M;
/// Where the boat and the submersible are swum to, in metres north.
const BOAT_NORTH_M: f64 = -78.0;
const SUB_NORTH_M: f64 = -97.5;

/// Swims out to what is moored at `north_m`, gets in and sets it going
/// south at the block.
fn drive_at_the_mole(
    session: &mut Session,
    north_m: f64,
    aboard: PlayerActivity,
) -> Result<(), String> {
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    if north_m < BOAT_NORTH_M {
        // Past the boat, which lies in the way.
        swim_round_the_boat(session)?;
    }
    walk_to(session, "going out to it", (0.0, north_m), 2.0, 300.0)?;
    session.set(|input| input.use_presses += 1);
    session.until("getting in", 3.0, |m| m.activity == aboard)?;
    session.set(|input| input.forward = 1.0);
    Ok(())
}

/// Runs for a while and returns how near the middle of what is ridden came
/// to the block's face, in metres, while it was in front of it.
fn nearest_to_the_mole(session: &mut Session, seconds: f64) -> Result<f64, String> {
    let mut nearest_m = f64::INFINITY;
    for _ in 0..(seconds * super::RATE_HZ) as u32 {
        if let Some(moment) = session.step()?
            && moment.east_m.abs() < HOUSE_HALF_WIDTH_M
        {
            nearest_m = nearest_m.min(moment.north_m - MOLE_FACE_M);
        }
    }
    Ok(nearest_m)
}

/// Drives the boat and then the submersible at a block in the sea. Returns
/// the health the boat's driver lost and how far the boat slid along it.
fn check_hulls(physics: &impl Fn() -> Box<dyn PhysicsPort>) -> Result<(f32, f64), String> {
    let at_sea = |harm: bool| -> Result<Session, String> {
        let mut coast = Coast::new()?;
        coast.mole_north_m = Some(MOLE_NORTH_M);
        Session::start(physics(), coast, |config| {
            if !harm {
                let _ = config.rules.set("character.fall_damage_per_m_s", 0.0);
                let _ = config.rules.set("parts.enabled", 0.0);
            }
        })
    };
    let half_m = BoatRules::realistic().length_m * 0.5;
    let mut session = at_sea(true)?;
    drive_at_the_mole(&mut session, BOAT_NORTH_M, PlayerActivity::Boating)?;
    let nearest_m = nearest_to_the_mole(&mut session, 14.0)?;
    expect(
        (half_m - INSIDE_M..half_m + 1.5).contains(&nearest_m),
        || format!("the block did not hold the boat: its middle came within {nearest_m:.2} m"),
    )?;
    let held = session.run("lying against the block", 0.5)?;
    expect(
        held.activity == PlayerActivity::Boating && held.speed_m_s < 0.5 && held.health < 1.0,
        || format!("the boat did not stop hard against the block: {held:?}"),
    )?;
    // Back a little, round, and along it: the hull slides and keeps out. The
    // first blow leaves the driver a hair's breadth from falling out at the
    // next, and the boat with its motor hanging loose, which `check_parts` is about. So this
    // is another try, with a driver and a boat that it does not hurt.
    let mut session = at_sea(false)?;
    drive_at_the_mole(&mut session, BOAT_NORTH_M, PlayerActivity::Boating)?;
    nearest_to_the_mole(&mut session, 14.0)?;
    session.set(|input| input.forward = -1.0);
    session.run("backing off", 3.0)?;
    session.set(|input| {
        input.forward = 1.0;
        input.right = 0.6;
    });
    session.run("turning", 2.4)?;
    session.set(|input| input.right = 0.0);
    let from = session.run("setting off", 0.1)?;
    let nearest_m = nearest_to_the_mole(&mut session, 5.0)?;
    let to = session.run("having slid", 0.1)?;
    let slid_m = (to.east_m - from.east_m).abs();
    expect(
        nearest_m > BoatRules::realistic().width_m * 0.5 - INSIDE_M,
        || format!("the boat went into the block: its middle came within {nearest_m:.2} m"),
    )?;

    let half_m = SubRules::realistic().length_m * 0.5;
    let mut session = at_sea(true)?;
    drive_at_the_mole(&mut session, SUB_NORTH_M, PlayerActivity::Submerged)?;
    let nearest_m = nearest_to_the_mole(&mut session, 45.0)?;
    expect(
        (half_m - INSIDE_M..half_m + 1.5).contains(&nearest_m),
        || {
            format!(
                "the block did not hold the submersible: its middle came within {nearest_m:.2} m"
            )
        },
    )?;
    Ok(((1.0 - held.health) as f32, slid_m))
}

/// Rides the bicycle at a block with rules that make that the end of the
/// rider's health, and sees that they come off it.
fn check_spill(physics: Box<dyn PhysicsPort>) -> Result<(), String> {
    use PlayerActivity::{OnFoot, Riding};
    let mut coast = Coast::new()?;
    coast.mole_north_m = Some(BLOCK_NORTH_M);
    let mut session = Session::start(physics, coast, |config| {
        let _ = config.rules.set("character.safe_landing_speed_m_s", 1.0);
        let _ = config.rules.set("character.fall_damage_per_m_s", 100.0);
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    walk_to(
        &mut session,
        "going to the bicycle",
        (-7.5, -2.0),
        1.0,
        30.0,
    )?;
    session.set(|input| input.use_presses += 1);
    session.until("getting on the bicycle", 3.0, |m| m.activity == Riding)?;
    session.set(|input| input.forward = 1.0);
    for _ in 0..(30.0 * super::RATE_HZ) as u32 {
        let Some(at) = session.step()? else { continue };
        if at.health <= 0.0 {
            break;
        }
        let course = at.course_rad.unwrap_or(0.0);
        let wanted = (-at.east_m).atan2(BLOCK_NORTH_M - at.north_m);
        let turn = ow_math::wrap_angle(wanted - course).clamp(-0.5, 0.5);
        session.set(|input| input.right = turn as f32);
    }
    let after = session.run("having hit the block", 0.5)?;
    expect(after.health <= 0.0 && after.activity != Riding, || {
        format!("a rider with nothing left still rides: {after:?}")
    })
}

/// Flies at walls on the adapters `physics` makes and reports how it went,
/// or says what went wrong. Needs an adapter with solid walls.
pub fn check_walls(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<WallsReport, String> {
    use PlayerActivity::{Flying, Jetpack, OnFoot};
    let mut session = Session::start(physics(), Coast::new()?, |_| {})?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    walk_to(&mut session, "going round", (-15.0, 12.0), 2.0, 90.0)?;
    walk_to(&mut session, "going up", (-30.0, 8.0), 1.0, 60.0)?;
    session.run("coming to a stop", 1.0)?;
    session.set(|input| {
        input.gear_presses += 1;
        input.heading_rad = 0.0;
    });
    session.until("starting the jetpack", 2.0, |m| m.activity == Jetpack)?;
    session.set(|input| input.jump = true);
    session.until("rising", 10.0, |m| m.above_m > 1.5)?;
    session.set(|input| {
        input.jump = false;
        input.forward = 1.0;
    });
    let wall_m = HOUSE_NORTH_M - HOUSE_HALF_DEPTH_M;
    let mut nearest_m = f64::INFINITY;
    for _ in 0..(4.0 * super::RATE_HZ) as u32 {
        if let Some(moment) = session.step()? {
            nearest_m = nearest_m.min(wall_m - moment.north_m);
        }
    }
    expect(nearest_m > INSIDE_M && nearest_m < 1.0, || {
        format!("the wall did not hold the jetpack: it came within {nearest_m:.2} m")
    })?;

    let mut coast = Coast::new()?;
    coast.hangar_north_m = Some(HANGAR_NORTH_M);
    let mut session = Session::start(physics(), coast, |_| {})?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    walk_to(
        &mut session,
        "going to the aeroplane",
        (30.0, 0.0),
        3.0,
        60.0,
    )?;
    session.set(|input| input.use_presses += 1);
    session.until("getting into the aeroplane", 3.0, |m| m.activity == Flying)?;
    session.set(|input| input.forward = 1.0);
    let out = session.until("hitting the building", 20.0, |m| m.activity != Flying)?;
    session.set(|input| input.forward = 0.0);
    expect(
        out.north_m < HANGAR_NORTH_M - HOUSE_HALF_DEPTH_M + INSIDE_M,
        || format!("the aeroplane went into the building: {out:?}"),
    )?;
    expect(out.health < 1.0, || {
        format!("the crash hurt nobody: {out:?}")
    })?;
    check_spill(physics())?;
    let (helm_hurt, slid_m) = check_hulls(&physics)?;
    Ok(WallsReport {
        held_off_m: nearest_m,
        pilot_hurt: (1.0 - out.health) as f32,
        helm_hurt,
        slid_m,
    })
}
