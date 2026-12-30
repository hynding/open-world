//! The headless check of coins tossed into fountains.
//!
//! The player walks up to the basin of a fountain, is asked whether they want to make a wish,
//! and tosses a coin, which goes into the water and out of their purse. At a pool nobody
//! asks.

use super::strike::resource;
use super::traversal::walk_to;
use super::{Coast, Session, expect};
use crate::play::WishWatch;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;
use ow_terrain::BasinKind;

/// How far north of the start the basin begins, how wide it is and how deep, in metres.
const NORTH_M: f64 = 12.0;
const SIZE_M: (f64, f64) = (6.0, 5.0);
const DEPTH_M: f64 = 0.4;
/// How far from its edge the player stands, in metres.
const BESIDE_M: f64 = 1.5;
/// How far from it they stop running, in metres.
const NEARLY_M: f64 = 5.0;
/// What the player has, and what a wish costs, in dollars.
const PURSE: f64 = 1.0;
const WISH: f64 = 0.25;

/// What the check of wishes measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WishReport {
    /// What was tossed.
    pub wishes: WishWatch,
    /// What the player had left, in cents.
    pub left_cents: i64,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// The player at the edge of a basin.
fn beside(physics: Box<dyn PhysicsPort>, kind: BasinKind) -> Result<Session, String> {
    let mut coast = Coast::new()?;
    coast.dig_basin(kind, NORTH_M, SIZE_M, DEPTH_M);
    let mut session = Session::start(physics, coast, |config| {
        for (rule, value) in [
            ("economy.starting_money", PURSE),
            ("refresh.wish_price", WISH),
            ("ecology.plants", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    let near = (0.0, NORTH_M - NEARLY_M);
    walk_to(&mut session, "running to the basin", near, 0.4, 40.0)?;
    session.set(|input| input.forward = 0.4);
    session.until("walking up to the basin", 10.0, |m| {
        m.north_m >= NORTH_M - BESIDE_M
    })?;
    session.set(|input| (input.right, input.forward) = (0.0, 0.0));
    session.run("standing at the basin", 0.5)?;
    Ok(session)
}

/// Has the player toss coins on `physics` and reports how it went, or says what went wrong.
pub fn check_wishes(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<WishReport, String> {
    let session = beside(physics(), BasinKind::Pool)?;
    let offered = session.status().prompt;
    expect(!offered.contains("wish"), || {
        format!("somebody wishes at a swimming pool: {offered}")
    })?;
    let mut frames = session.frames;
    drop(session);

    let mut session = beside(physics(), BasinKind::Fountain)?;
    let offered = session.status().prompt;
    expect(offered.contains("make a wish"), || {
        format!("nobody may make a wish at the fountain: {offered:?}")
    })?;
    // One press more than there are coins in the purse.
    for _ in 0..5 {
        session.set(|input| input.use_presses += 1);
        session.run("a coin on its way", 1.2)?;
    }
    let wishes: WishWatch = resource(&session);
    let left_cents = session.status().money_cents;
    expect(
        wishes == WishWatch { tossed: 4, sunk: 4 } && left_cents == 0,
        || format!("four coins do not make four wishes: {wishes:?}, {left_cents} cents left"),
    )?;
    frames += session.frames;
    Ok(WishReport {
        wishes,
        left_cents,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn coins_go_into_fountains_and_not_into_pools() {
        let report = check_wishes(|| Box::new(NullPhysics::new())).unwrap();
        assert_eq!(report.wishes.sunk, 4, "{report:?}");
    }
}
