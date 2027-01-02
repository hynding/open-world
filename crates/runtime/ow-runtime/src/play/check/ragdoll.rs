//! The headless check of bodies that fall limp.
//!
//! A player drives a car at someone on the made-up street. Where the
//! physics joins bodies, that person must come apart into limbs that are
//! still held together, end up lying on the ground, and be one figure again
//! once they are up, with nothing left behind. Then a player is dropped
//! from a height and must do the same. With the limp bodies switched off,
//! and on physics that cannot join bodies, the same falls are stiff.

use super::knock::{hunt, watch};
use super::{Coast, Session, expect, lock};
use crate::play::PlayConfig;
use ow_geo::Geodetic;
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, StandIn};

/// How far above the ground the player who falls starts, in metres.
const DROP_FROM_M: f64 = 4.0;
/// The farthest the middle of a head may be from the middle of its trunk,
/// in metres: joined, they are about 0.35 m apart.
const NECK_MOST_M: f64 = 0.6;
/// The highest the head of someone lying is over the ground, in metres.
const LYING_HEAD_MOST_M: f64 = 0.6;
/// How long someone knocked down is given to be on their feet, in seconds.
const UP_WITHIN_S: f64 = 25.0;

/// What the check of limp bodies measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RagdollReport {
    /// Whether the physics can join bodies, so that anyone fell limp.
    pub limp: bool,
    /// The farthest any head was from its trunk, in metres.
    pub neck_most_m: f64,
    /// How high the head of the person struck was over the ground when they
    /// had come to rest, in metres.
    pub lying_head_m: f64,
    /// How far the person struck was thrown, in metres.
    pub thrown_m: f64,
    /// How long the player who fell was down, in seconds.
    pub player_down_s: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// Where the parts of one kind that are drawn by themselves are.
fn parts(session: &Session, kind: StandIn) -> Vec<Geodetic> {
    lock(&session.shared)
        .parts
        .iter()
        .filter(|(part, _)| *part == kind)
        .map(|(_, place)| *place)
        .collect()
}

/// How far the head that is farthest from every trunk is from the nearest,
/// in metres; 0 with no heads.
fn neck_m(session: &Session) -> f64 {
    let trunks = parts(session, StandIn::Torso);
    parts(session, StandIn::Head)
        .iter()
        .map(|head| {
            trunks
                .iter()
                .map(|trunk| trunk.to_ecef().distance(head.to_ecef()))
                .fold(f64::INFINITY, f64::min)
        })
        .fold(0.0, f64::max)
}

/// How high the highest head drawn by itself is over the ground, in metres.
fn head_height_m(session: &Session) -> f64 {
    parts(session, StandIn::Head)
        .iter()
        .filter_map(|head| Some(head.height_m - session.coast.height_m(*head)?))
        .fold(0.0, f64::max)
}

fn nothing_apart(session: &Session, when: &str) -> Result<(), String> {
    let (heads, trunks) = (
        parts(session, StandIn::Head).len(),
        parts(session, StandIn::Torso).len(),
    );
    expect(heads == 0 && trunks == 0, || {
        format!("{when}, {heads} heads and {trunks} trunks are drawn by themselves")
    })
}

/// Drives at someone and follows them until everyone is up. Returns the
/// longest neck, how high their head lay, and how far they were thrown.
fn strike(session: &mut Session, limp: bool) -> Result<(f64, f64, f64), String> {
    session.run("the town waking", 3.0)?;
    nothing_apart(session, "before anyone fell")?;
    hunt(session, |seen| seen.knocked >= 1)?;
    expect(watch(session).knocked >= 1, || {
        "the car reached nobody".to_owned()
    })?;
    let (mut neck, mut lying_head) = (0.0_f64, None);
    let mut seen_limp = false;
    for _ in 0..(UP_WITHIN_S * super::RATE_HZ) as u32 {
        session.step()?;
        let seen = watch(session);
        neck = neck.max(neck_m(session));
        seen_limp |= !parts(session, StandIn::Head).is_empty();
        if seen.last_thrown_m > 0.0 && lying_head.is_none() {
            lying_head = Some(head_height_m(session));
        }
        if seen.down == 0 {
            session.run("the last of them standing up", 0.5)?;
            nothing_apart(session, "once everyone was up")?;
            expect(seen_limp == limp, || {
                format!("someone fell limp: {seen_limp}, and should have: {limp}")
            })?;
            let lying_head = lying_head.ok_or("nobody came to rest")?;
            return Ok((neck, lying_head, seen.last_thrown_m));
        }
    }
    Err(format!(
        "someone struck was still down after {UP_WITHIN_S} s: {:?}",
        watch(session)
    ))
}

/// Nobody else drives or parks there: whoever falls comes to rest on the street, and not against
/// a car.
fn no_other_cars(config: &mut PlayConfig) {
    for rule in ["traffic.density", "traffic.parked_share"] {
        let _ = config.rules.set(rule, 0.0);
    }
}

/// Knocks someone down and drops a player on `physics`, and reports how
/// they fell, or says what went wrong. `physics` is asked for an adapter
/// three times.
pub fn check_ragdoll(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<RagdollReport, String> {
    let limp = physics().capabilities().joints;
    let mut street = Session::start(physics(), Coast::with_town()?, no_other_cars)?;
    let (mut neck_most_m, lying_head_m, thrown_m) = strike(&mut street, limp)?;
    if limp {
        expect(lying_head_m < LYING_HEAD_MOST_M, || {
            format!("someone who came to rest had their head {lying_head_m:.2} m up")
        })?;
    }
    let mut frames = street.frames;
    drop(street);

    // The player falls, and is followed by the camera all the while.
    let mut fallen = Session::start(physics(), Coast::new()?, |config| {
        config.aloft_m = Some(DROP_FROM_M);
    })?;
    fallen.until("landing hard", 30.0, |m| m.activity == PlayerActivity::Down)?;
    let mut down_frames = 0_u32;
    loop {
        let moment = fallen.step()?.ok_or("the player who fell is not shown")?;
        if moment.activity != PlayerActivity::Down {
            break;
        }
        down_frames += 1;
        neck_most_m = neck_most_m.max(neck_m(&fallen));
        let wanted = if limp {
            StandIn::Torso
        } else {
            StandIn::Person
        };
        expect(down_frames < 3 || moment.figure == Some(wanted), || {
            format!("a player lying down is drawn as {:?}", moment.figure)
        })?;
        let down_s = f64::from(down_frames) / super::RATE_HZ;
        expect(down_s < UP_WITHIN_S, || {
            format!("the player who fell never got up: {moment:?}")
        })?;
    }
    let up = fallen.run("standing up", 0.2)?;
    expect(up.figure == Some(StandIn::Person), || {
        format!("a player who got up is drawn as {:?}", up.figure)
    })?;
    nothing_apart(&fallen, "once the player was up")?;
    frames += fallen.frames;
    drop(fallen);
    expect(neck_most_m < NECK_MOST_M, || {
        format!("a head came {neck_most_m:.2} m from its trunk")
    })?;

    // Switched off, the same blow lays them down stiff.
    let mut stiff = Session::start(physics(), Coast::with_town()?, |config| {
        no_other_cars(config);
        let _ = config.rules.set("ragdoll.enabled", 0.0);
    })?;
    strike(&mut stiff, false)?;
    frames += stiff.frames;
    Ok(RagdollReport {
        limp,
        neck_most_m,
        lying_head_m,
        thrown_m,
        player_down_s: f64::from(down_frames) / super::RATE_HZ,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn without_joints_everyone_goes_down_stiff_and_gets_up() {
        let report = check_ragdoll(|| Box::new(NullPhysics::new())).unwrap();
        assert!(!report.limp, "{report:?}");
        assert!(report.player_down_s > 5.0, "{report:?}");
    }
}
