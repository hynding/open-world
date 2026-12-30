//! The headless check that a car goes through a fence and a hedge.
//!
//! Both stand across a car's way on the made-up coast. The car must knock
//! down a panel or two of each and no more, the player must be told which,
//! and the car must lose some speed and carry on.

use super::equipment::from_bag;
use super::traversal::walk_to;
use super::{Coast, HEDGE_BEYOND_M, LEVEL, SAPLINGS_EAST_M, Session, expect, lock};
use crate::play::{DamageWatch, PowerWatch};
use ow_built::BarrierKind;
use ow_destruction::ObjectKind;
use ow_geo::TileId;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;

/// How far north of the start the fence is, in metres: room to get up to a
/// speed at which a hedge gives way.
pub(super) const FENCE_NORTH_M: f64 = 120.0;
/// The most panels of one fence or hedge a car is wide enough to knock down.
const MOST_AT_ONCE: u32 = 3;

/// What the check of the fence measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FenceReport {
    /// How fast the car came to the fence, in metres per second.
    pub reached_at_m_s: f64,
    /// How fast it was going behind the hedge, in metres per second.
    pub went_on_at_m_s: f64,
    /// How many panels of the fence came down, and how many of the hedge.
    pub down: (u32, u32),
    /// How many frames the session took.
    pub frames: u32,
}

/// Gets into the car and drives north.
pub(super) fn set_off(session: &mut Session) -> Result<(), String> {
    use PlayerActivity::{Driving, OnFoot};
    let stood = session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    session.set(|input| {
        input.forward = 1.0;
        input.heading_rad = (3.5_f64).atan2(7.0) as f32;
    });
    session.until("walking to the car", 8.0, |m| m.distance_m(&stood) >= 5.0)?;
    session.set(|input| {
        input.forward = 0.0;
        input.use_presses += 1;
        input.heading_rad = 0.0;
    });
    session.until("getting into the car", 1.0, |m| m.activity == Driving)?;
    session.set(|input| input.forward = 1.0);
    Ok(())
}

pub(super) fn panels_down(session: &Session) -> u32 {
    session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<DamageWatch>())
        .map_or(0, |watch| watch.panels_down)
}

/// Drives through a fence and a hedge on the adapter `physics` makes and
/// reports what happened, or says what went wrong.
pub fn check_fence(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<FenceReport, String> {
    let mut coast = Coast::new()?;
    coast.fence_north_m = Some(FENCE_NORTH_M);
    let at = coast.place(SAPLINGS_EAST_M, FENCE_NORTH_M);
    let tile = TileId::containing(LEVEL, at.latitude_rad, at.longitude_rad);
    let mut session = Session::start(physics(), coast, |config| {
        let _ = config.rules.set("traffic.density", 0.0);
    })?;
    set_off(&mut session)?;
    let nearing = session.until("driving to the fence", 60.0, |m| {
        m.north_m >= FENCE_NORTH_M - 6.0
    })?;
    expect(panels_down(&session) == 0, || {
        "the fence came down before the car reached it".to_owned()
    })?;
    session.until("driving through the fence", 10.0, |m| {
        m.north_m >= FENCE_NORTH_M + HEDGE_BEYOND_M * 0.75
    })?;
    let fence = panels_down(&session);
    let through = session.until("driving through the hedge", 10.0, |m| {
        m.north_m >= FENCE_NORTH_M + HEDGE_BEYOND_M * 1.5
    })?;
    // What came down is counted once a second.
    session.run("the hedge being counted", 1.0)?;
    let report = FenceReport {
        reached_at_m_s: nearing.speed_m_s,
        went_on_at_m_s: through.speed_m_s,
        down: (fence, panels_down(&session) - fence),
        frames: session.frames,
    };
    for down in [report.down.0, report.down.1] {
        expect((1..=MOST_AT_ONCE).contains(&down), || {
            format!("a gap as wide as the car should be left: {report:?}")
        })?;
    }
    expect(report.went_on_at_m_s > 1.0, || {
        format!("the car should carry on: {report:?}")
    })?;
    session.run("the last of it falling", 1.0)?;
    let told = lock(&session.shared)
        .damage
        .tile(tile)
        .into_iter()
        .flat_map(|damage| damage.iter())
        .filter(|(key, condition)| key.kind == ObjectKind::Prop && condition.is_destroyed())
        .count();
    expect(told == (report.down.0 + report.down.1) as usize, || {
        format!("the player was told that {told} panels are down: {report:?}")
    })?;
    Ok(report)
}

/// What the check of the garden wall measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GardenWallReport {
    /// How fast the car came to the wall, in metres per second.
    pub reached_at_m_s: f64,
    /// How many panels of the wall came down.
    pub down: u32,
    /// How fast the car came to the guard rail beyond, in metres per second.
    pub rail_at_m_s: f64,
    /// How many frames the session took.
    pub frames: u32,
}

/// Drives through a garden wall and into the guard rail beyond it on the
/// adapter `physics` makes. The wall must break where the car goes through,
/// and the rail must hold a car that is no longer going fast. Reports what
/// happened, or says what went wrong.
pub fn check_garden_wall(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<GardenWallReport, String> {
    let physics = physics();
    let is_solid = physics.capabilities().collisions;
    let mut coast = Coast::new()?;
    coast.fence_north_m = Some(FENCE_NORTH_M);
    coast.barrier_kinds = (BarrierKind::Wall, BarrierKind::GuardRail);
    let mut session = Session::start(physics, coast, |config| {
        let _ = config.rules.set("traffic.density", 0.0);
    })?;
    set_off(&mut session)?;
    let nearing = session.until("driving to the wall", 60.0, |m| {
        m.north_m >= FENCE_NORTH_M - 6.0
    })?;
    expect(panels_down(&session) == 0, || {
        "the wall came down before the car reached it".to_owned()
    })?;
    let rail_north_m = FENCE_NORTH_M + HEDGE_BEYOND_M;
    let at_rail = session.until("driving through the wall to the rail", 30.0, |m| {
        m.north_m >= rail_north_m - 6.0
    })?;
    let down = panels_down(&session);
    let north_m = session.run("driving into the rail", 4.0)?.north_m;
    let report = GardenWallReport {
        reached_at_m_s: nearing.speed_m_s,
        down,
        rail_at_m_s: at_rail.speed_m_s,
        frames: session.frames,
    };
    expect((1..=MOST_AT_ONCE).contains(&down), || {
        format!("a gap as wide as the car should be left in the wall: {report:?}")
    })?;
    expect(panels_down(&session) == down, || {
        format!("the guard rail should hold: {report:?}")
    })?;
    expect(!is_solid || north_m < rail_north_m, || {
        format!("the car went on past the guard rail, to {north_m:.1} m: {report:?}")
    })?;
    Ok(report)
}

/// How far north of the start the fence that is cut by hand is, in metres.
const CUT_NORTH_M: f64 = 12.0;

/// Cuts a way through a fence by hand on the adapter `physics` makes, walks
/// through, and puts the fence back up, or says what went wrong.
pub fn check_fence_by_hand(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<(), String> {
    let physics = physics();
    let solid = physics.capabilities().collisions;
    let mut coast = Coast::new()?;
    coast.fence_north_m = Some(CUT_NORTH_M);
    let mut session = Session::start(physics, coast, |config| {
        config.carries = vec![("cutters".to_owned(), 1), ("repair-kit".to_owned(), 1)];
        // Room in the bag for both.
        let _ = config.rules.set("economy.starter_gear", 0.0);
        let _ = config.rules.set("traffic.density", 0.0);
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    // Between two posts, well clear of the car.
    let (near, beyond) = ((-1.0, CUT_NORTH_M - 1.2), (-1.0, CUT_NORTH_M + 1.0));
    walk_to(&mut session, "walking to the fence", near, 0.3, 30.0)?;
    let early = from_bag(&mut session, "Repair kit", false)?;
    expect(early.panel[1].contains("Stand by one"), || {
        format!("a fence that stands was mended: {:?}", early.panel)
    })?;
    let cut = from_bag(&mut session, "Bolt cutters", false)?;
    expect(
        panels_down(&session) == 1 && cut.panel[1].contains("cut through"),
        || format!("the fence was not cut: {:?}", cut.panel),
    )?;
    walk_to(&mut session, "walking through the gap", beyond, 0.3, 20.0)?;
    let mended = from_bag(&mut session, "Repair kit", false)?;
    expect(mended.panel[1].contains("up again"), || {
        format!("the fence was not put back: {:?}", mended.panel)
    })?;
    session.run("the fence standing", 1.0)?;
    let down = lock(&session.shared)
        .damage
        .tiles()
        .flat_map(|(_, damage)| damage.iter())
        .count();
    expect(down == 0, || {
        format!("the player is told that {down} things are still broken")
    })?;
    if solid {
        session.set(|input| {
            input.forward = 1.0;
            input.heading_rad = std::f32::consts::PI;
        });
        let at = session.run("walking into the fence", 3.0)?;
        expect(at.north_m > CUT_NORTH_M, || {
            format!("the mended fence let the player through: {at:?}")
        })?;
    }
    Ok(())
}

/// How much weaker than usual things are in the check of the power pole, so
/// that a car at town speed brings one down.
const WEAKER: f64 = 0.1;

/// Drives into a power pole on the adapter `physics` makes, and says what
/// went wrong if it does not come down and take the power with it, or if the
/// power does not come back.
pub fn check_power_pole(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<(), String> {
    let mut coast = Coast::new()?;
    coast.pole_north_m = Some(FENCE_NORTH_M);
    let mut session = Session::start(physics(), coast, |config| {
        for (rule, value) in [
            ("traffic.density", 0.0),
            ("destruction.strength_scale", WEAKER),
            ("power.pole_cut_s", CUT_S),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    set_off(&mut session)?;
    session.until("driving to the pole", 60.0, |m| {
        m.north_m >= FENCE_NORTH_M - 6.0
    })?;
    expect(!is_dark(&session), || {
        "the power went before the car came to the pole".to_owned()
    })?;
    session.until("driving through the pole", 10.0, |m| {
        m.north_m >= FENCE_NORTH_M + 8.0
    })?;
    session.run("the pole falling", 1.0)?;
    expect(is_dark(&session), || {
        "a power pole came down and the lights stayed on".to_owned()
    })?;
    session.run("the line being mended", CUT_S)?;
    expect(!is_dark(&session), || {
        "the power did not come back".to_owned()
    })
}

/// How long the power is off in the check of the power pole, in seconds.
const CUT_S: f64 = 10.0;

fn is_dark(session: &Session) -> bool {
    session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<PowerWatch>())
        .is_some_and(|watch| watch.off)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_car_goes_through_a_fence_and_a_hedge() {
        let report = check_fence(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.went_on_at_m_s > 1.0, "{report:?}");
    }

    #[test]
    fn a_car_goes_through_a_wall_and_a_guard_rail_holds_it() {
        check_garden_wall(|| Box::new(NullPhysics::new())).unwrap();
    }

    #[test]
    fn a_fence_is_cut_and_mended_by_hand() {
        check_fence_by_hand(|| Box::new(NullPhysics::new())).unwrap();
    }

    #[test]
    fn a_power_pole_that_comes_down_takes_the_power_with_it() {
        check_power_pole(|| Box::new(NullPhysics::new())).unwrap();
    }
}
