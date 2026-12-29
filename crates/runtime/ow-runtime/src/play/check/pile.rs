//! The headless check of the piles of piers.
//!
//! A pier stands on piles in the sea. A player swims out to the jet ski and
//! rides it at the corner pile. Where piles are twice as strong it is only
//! weakened, and stops the jet ski; where they are half as strong it breaks,
//! and the jet ski goes on under the pier.

use super::traversal::walk_to;
use super::{Coast, DECK_HALF_M, Session, expect, lock};
use crate::play::DamageWatch;
use ow_built::is_a_pile;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity::{JetSkiing, OnFoot};

/// Where the jet ski is moored in the made-up sea, in metres east and north of
/// the start.
const MOORED_AT_M: (f64, f64) = (14.0, -80.0);
/// How far north of the start the middle of the pier is, in metres.
const PIER_NORTH_M: f64 = -170.0;
/// How far in from the west and the south edge the first pile is, and how far
/// apart they are, in metres, with how many there are after it each way.
const FIRST_M: f64 = 0.6;
const APART_M: f64 = 6.0;
const MORE: f64 = 6.0;

/// What the check of piles measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PileReport {
    /// How fast the jet ski was going when it reached the pile, in metres per
    /// second.
    pub struck_at_m_s: f64,
    /// How much of its strength the pile kept, 0 to 1.
    pub kept: f32,
    /// How fast the jet ski went on after breaking the weaker one, in metres
    /// per second.
    pub goes_on_m_s: f64,
}

/// Rides at the pile and says how fast, how fast just after, what is left of
/// the pile that took most, and what the server counted.
fn ram(
    physics: Box<dyn PhysicsPort>,
    strength: f64,
) -> Result<(f64, f64, f32, DamageWatch), String> {
    let mut coast = Coast::new()?;
    coast.pier_north_m = Some(PIER_NORTH_M);
    let mut session = Session::start(physics, coast, |config| {
        let _ = config.rules.set("destruction.strength_scale", strength);
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    let beside = (MOORED_AT_M.0, MOORED_AT_M.1 + 2.0);
    walk_to(&mut session, "swimming out", beside, 1.5, 240.0)?;
    session.set(|input| input.use_presses += 1);
    session.until("getting on the jet ski", 3.0, |m| m.activity == JetSkiing)?;
    let corner_m = -DECK_HALF_M + FIRST_M + APART_M * MORE;
    let (east_m, north_m) = (corner_m, PIER_NORTH_M + corner_m);
    session.set(|input| input.forward = 1.0);
    let mut nearing = None;
    for _ in 0..(30.0 * super::RATE_HZ) as u32 {
        let Some(moment) = session.step()? else {
            continue;
        };
        if moment.north_m < north_m + 4.0 {
            nearing = Some(moment);
            break;
        }
        // Round to the south, and along the line of the pile.
        let off_m = (east_m - moment.east_m).clamp(-8.0, 8.0);
        let wanted_rad = std::f64::consts::PI - (off_m / 12.0).atan();
        let turn = ow_math::wrap_angle(wanted_rad - session.facing_rad());
        session.set(|input| input.right = (turn * 3.0).clamp(-1.0, 1.0) as f32);
    }
    let nearing = nearing.ok_or("the jet ski never reached the pier")?;
    session.set(|input| input.right = 0.0);
    let after = session.run("striking the pile", 0.6)?;
    session.run("the server counting", 1.2)?;
    let told = lock(&session.shared).damage.clone();
    let left = told
        .tiles()
        .flat_map(|(_, things)| things.iter())
        .filter(|(key, _)| is_a_pile(key.index))
        .map(|(_, condition)| condition.integrity)
        .fold(1.0, f32::min);
    let server = session.simulation.server();
    let watch = server.and_then(|server| server.world().resource::<DamageWatch>());
    Ok((
        nearing.speed_m_s,
        after.speed_m_s,
        left,
        watch.cloned().unwrap_or_default(),
    ))
}

/// Rides a jet ski at a pile of a pier on the adapters `physics` makes and
/// reports what became of it, or says what went wrong.
pub fn check_pile(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<PileReport, String> {
    let solid = physics().capabilities().collisions;
    let (struck_at_m_s, after_m_s, kept, watch) = ram(physics(), 2.0)?;
    expect((0.1..0.9).contains(&kept) && watch.piles_down == 0, || {
        format!("a jet ski at {struck_at_m_s:.1} m/s left {kept:.2} of a pile: {watch:?}")
    })?;
    expect(!solid || after_m_s < struck_at_m_s * 0.5, || {
        format!("the jet ski went through a pile that stands: {after_m_s:.1} m/s")
    })?;
    let (_, goes_on_m_s, left, watch) = ram(physics(), 0.5)?;
    expect(left == 0.0 && watch.piles_down >= 1, || {
        format!("a weak pile has {left:.2} of its strength left: {watch:?}")
    })?;
    expect(
        watch.poles_down == 0 && watch.pieces >= 3 * watch.piles_down as usize,
        || format!("it did not come apart as a pile does: {watch:?}"),
    )?;
    expect(goes_on_m_s > 2.0, || {
        format!("a broken pile stopped the jet ski: {goes_on_m_s:.1} m/s")
    })?;
    Ok(PileReport {
        struck_at_m_s,
        kept,
        goes_on_m_s,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_jet_ski_breaks_a_pile() {
        let report = check_pile(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.struck_at_m_s > 10.0, "{report:?}");
    }
}
