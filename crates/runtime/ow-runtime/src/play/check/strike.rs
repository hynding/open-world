//! The headless check of blows, guards, injury and first aid.
//!
//! On a street where everyone is bold, a player strikes whoever is
//! nearest, who must strike back, until someone goes down. The player gives
//! them first aid and must see them up well before they would have been. In
//! a second fight the player must be hurt less behind a guard than without
//! one. The law must have heard of it, and nobody may have gone or died.
//! In a second session everyone is timid, and whoever is struck runs. In a
//! third striking is switched off, and nothing comes of it.

use super::{Coast, HOUSE_HALF_DEPTH_M, Moment, SHOP_NORTH_M, Session, expect};
use crate::play::{ConflictWatch, LawWatch, NoiseWatch, PlayConfig, StrikeWatch};
use ow_geo::Geodetic;
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, SaveGame, StandIn};
use ow_sound::NoiseKind;

/// How long the player may go after someone, in seconds.
const CHASE_SECONDS: f64 = 60.0;
/// How near someone the player presses the strike control, in metres.
const STRIKE_FROM_M: f64 = 1.1;
/// How long the player stands behind a guard and then without one, in seconds.
const STAND_SECONDS: f64 = 5.0;
/// How long the player may take to put someone down, in seconds.
const FIGHT_SECONDS: f64 = 60.0;
/// How long the player presses at people with striking switched off, in seconds.
const IDLE_SECONDS: f64 = 12.0;
/// How long someone bold keeps at it in the first session, in seconds.
const BOLD_FOR_S: f64 = 40.0;
/// How many falls the fight may see before one is not the player's own.
const FALLS_AT_MOST: u32 = 4;
/// How long the player may take to reach someone and see them up, in seconds.
const HELP_SECONDS: f64 = 20.0;
/// How near someone on the ground the player stops to help them, in metres.
const STOPS_BESIDE_M: f64 = 1.2;
/// Someone given first aid is on their feet within this, in seconds.
const UP_WITHIN_S: f64 = 5.0;
/// The kit the player carries, as the catalogue calls it.
const KIT: &str = "first-aid-kit";

/// What the check of blows measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StrikeReport {
    /// How many blows of the player landed in the first session.
    pub landed: u32,
    /// How many landed on the player.
    pub taken: u32,
    /// How many of all blows a guard stopped.
    pub blocked: u32,
    /// The health a blow cost the player behind a guard, as a share of all
    /// of it.
    pub guarded_cost: f64,
    /// The health a blow cost them without one, as a share of all of it.
    pub open_cost: f64,
    /// The player's health when the fight was over, 0 to 1.
    pub health_left: f64,
    /// How long after first aid someone was on their feet, in seconds.
    pub up_after_s: f64,
    /// How many times the police were called or set out.
    pub law_heard: u32,
    /// How many people ran from a single blow where nobody is bold.
    pub ran: usize,
    /// How many blows landed with striking switched off.
    pub landed_when_off: u32,
    /// How many frames the sessions took.
    pub frames: u32,
}

pub(super) fn resource<T: Clone + Default + ow_entity::Component>(session: &Session) -> T {
    session.watched()
}

/// How often a noise of a kind has been made in a session.
pub(super) fn heard(session: &Session, kind: NoiseKind) -> u32 {
    let made = resource::<NoiseWatch>(session).made;
    made.get(&kind).copied().unwrap_or(0)
}

/// The way to the nearest of some places on the street: metres east and north.
pub(super) fn nearest(session: &Session, from: &Moment, places: &[Geodetic]) -> Option<(f64, f64)> {
    places
        .iter()
        .map(|place| {
            let local = session.frame.to_local(place.to_ecef());
            (local.x, -local.z)
        })
        .filter(|(_, north)| *north < SHOP_NORTH_M - HOUSE_HALF_DEPTH_M - 1.0)
        .map(|(east, north)| (east - from.east_m, north - from.north_m))
        .min_by(|a, b| a.0.hypot(a.1).total_cmp(&b.0.hypot(b.1)))
}

/// Goes at whoever is nearest and strikes at them for `seconds`, or until
/// `done`. Returns whether it was done.
fn strike_until(
    session: &mut Session,
    seconds: f64,
    done: impl Fn(&StrikeWatch) -> bool,
) -> Result<bool, String> {
    let mut pressed_at = None;
    for frame in 0..(seconds * super::RATE_HZ) as u32 {
        let Some(moment) = session.step()? else {
            continue;
        };
        if done(&resource(session)) {
            session.set(|input| {
                input.forward = 0.0;
                input.guard = false;
            });
            return Ok(true);
        }
        let standing = resource::<ConflictWatch>(session).standing;
        let Some((east, north)) = nearest(session, &moment, &standing) else {
            continue;
        };
        let left = east.hypot(north);
        let press = left < STRIKE_FROM_M && pressed_at.is_none_or(|at| frame > at + 36);
        if press {
            pressed_at = Some(frame);
        }
        session.set(|input| {
            input.heading_rad = east.atan2(north) as f32;
            input.forward = if left > STRIKE_FROM_M * 0.8 {
                1.0
            } else {
                0.05
            };
            input.sprint = left > STRIKE_FROM_M * 2.0;
            input.strike_presses += u32::from(press);
            // The guard is up between blows.
            input.guard = left < STRIKE_FROM_M * 1.5;
        });
    }
    session.set(|input| {
        input.forward = 0.0;
        input.guard = false;
    });
    Ok(false)
}

/// Stands facing whoever is nearest, behind a guard or not. Returns what a
/// blow cost in health, and how the player was drawn.
fn stand(session: &mut Session, guard: bool) -> Result<(f64, Option<StandIn>), String> {
    session.set(|input| {
        input.guard = guard;
        input.forward = 0.0;
    });
    session.run("squaring up", 0.6)?;
    let before = f64::from(session.status().health);
    let taken = resource::<StrikeWatch>(session).taken;
    let mut drawn = None;
    for _ in 0..(STAND_SECONDS * super::RATE_HZ) as u32 {
        let Some(moment) = session.step()? else {
            continue;
        };
        drawn = moment.figure;
        let standing = resource::<StrikeWatch>(session).bold;
        if let Some((east, north)) = nearest(session, &moment, &standing) {
            session.set(|input| {
                input.heading_rad = east.atan2(north) as f32;
                // Just enough of a step to turn to face them.
                input.forward = 0.05;
            });
        }
    }
    session.set(|input| {
        input.guard = false;
        input.forward = 0.0;
    });
    let blows = resource::<StrikeWatch>(session).taken - taken;
    expect(blows >= 2, || {
        format!("someone bold landed {blows} blows on a player in {STAND_SECONDS} s")
    })?;
    let lost = before - f64::from(session.status().health);
    Ok((lost / f64::from(blows), drawn))
}

/// Goes to whoever is on the ground and gives them first aid. Returns
/// whether anyone was helped, and how long after it nobody was down, in
/// seconds.
fn give_first_aid(session: &mut Session) -> Result<(bool, f64), String> {
    let mut helped_at = None;
    for frame in 0..(HELP_SECONDS * super::RATE_HZ) as u32 {
        let Some(moment) = session.step()? else {
            continue;
        };
        let seen: ConflictWatch = resource(session);
        if let Some(at) = helped_at {
            if seen.down == 0 {
                return Ok((true, f64::from(frame - at) / super::RATE_HZ));
            }
            continue;
        }
        if resource::<StrikeWatch>(session).helped > 0 {
            session.set(|input| input.forward = 0.0);
            helped_at = Some(frame);
            continue;
        }
        let offered = session.status().prompt.contains("first aid");
        let way = nearest(session, &moment, &seen.lying);
        session.set(|input| {
            input.forward = 0.0;
            if offered {
                // One press, until it is seen to have been taken.
                input.use_presses += u32::from(frame % 20 == 0);
            } else if let Some((east, north)) = way {
                input.heading_rad = east.atan2(north) as f32;
                // Up to them and no further: walking on would push them along.
                if east.hypot(north) > STOPS_BESIDE_M {
                    input.forward = 1.0;
                }
            }
        });
    }
    Ok((helped_at.is_some(), f64::INFINITY))
}

/// Has people walk up and down the made-up street, so that the same few are about from the first
/// blow to the last: what is looked at here is what blows do, not who passes by.
fn keeps_to_the_street(config: &mut PlayConfig) {
    let _ = config.rules.set("living.goals", 0.0);
}

/// Strikes people on `physics` and reports what came of it, or says what
/// went wrong.
///
/// `physics` is asked for an adapter four times: for a session that is
/// saved with a first aid kit in hand, for a street of bold people, for one
/// of timid people, and for one with striking switched off.
pub fn check_strike(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<StrikeReport, String> {
    use PlayerActivity::OnFoot;
    // A save to begin from, with a first aid kit in it.
    let mut before = Session::start(physics(), Coast::with_town()?, |_| {})?;
    before.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    before.run("the game being kept", 3.0)?;
    let mut save = before
        .simulation
        .server()
        .and_then(|server| server.world().resource::<SaveGame>())
        .cloned()
        .ok_or("the session keeps no save")?;
    save.belongings.push((KIT.to_owned(), 1));
    let mut frames = before.frames;
    drop(before);

    // Everyone is bold, and keeps at it for longer than the check stands.
    let mut session = Session::start(physics(), Coast::with_town()?, |config| {
        config.load = Some(save);
        keeps_to_the_street(config);
        let _ = config.rules.set("strike.stands_ground_above", -1.0);
        let _ = config.rules.set("strike.cools_after_s", BOLD_FOR_S);
        // Officers come to such a fight, and nobody strikes whoever is in their hands.
        let _ = config.rules.set("law.holds_s", 0.0);
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    session.run("the town waking", 3.0)?;
    let people = resource::<ConflictWatch>(&session).people;
    let struck = strike_until(&mut session, CHASE_SECONDS, |seen| seen.landed >= 1)?;
    let seen: StrikeWatch = resource(&session);
    expect(struck && seen.fighting >= 1 && seen.hurt >= 1, || {
        format!("a blow at someone bold was not struck back at: {seen:?}")
    })?;
    // On until someone other than the player is on the ground.
    let mut down = false;
    for _ in 0..FALLS_AT_MOST {
        let floored = resource::<StrikeWatch>(&session).floored;
        strike_until(&mut session, FIGHT_SECONDS, |seen| seen.floored > floored)?;
        down = session.status().activity == OnFoot && resource::<ConflictWatch>(&session).down > 0;
        if down {
            break;
        }
        // It was the player: they come round and go on.
        session.until("coming round", 20.0, |m| m.activity == OnFoot)?;
    }
    let seen: StrikeWatch = resource(&session);
    expect(down, || format!("nobody was put down by blows: {seen:?}"))?;
    let (helped, up_after_s) = give_first_aid(&mut session)?;
    expect(helped, || {
        format!(
            "nobody could be given first aid: {}",
            session.status().prompt
        )
    })?;
    expect(up_after_s < UP_WITHIN_S, || {
        format!("someone given first aid was {up_after_s:.1} s getting up")
    })?;
    // Then someone else, first from behind a guard and then without one.
    let landed = resource::<StrikeWatch>(&session).landed;
    strike_until(&mut session, CHASE_SECONDS, |seen| {
        seen.landed > landed && seen.fighting >= 1
    })?;
    let (guarded_cost, guarding) = stand(&mut session, true)?;
    expect(guarding == Some(StandIn::Guarding), || {
        format!("a player with their guard up is drawn as {guarding:?}")
    })?;
    let blocked = resource::<StrikeWatch>(&session).blocked;
    expect(blocked >= 1, || "a raised guard stopped no blow".to_owned())?;
    let (open_cost, _) = stand(&mut session, false)?;
    expect(guarded_cost < open_cost * 0.6 && open_cost > 0.0, || {
        format!("a blow cost {guarded_cost:.3} behind a guard and {open_cost:.3} without one")
    })?;
    expect(
        session.status().injuries.iter().any(|sore| *sore > 0),
        || "a player who was struck was not told what hurts".to_owned(),
    )?;

    let health_left = f64::from(session.status().health);
    expect(health_left > 0.0, || "a player died of blows".to_owned())?;
    let seen: StrikeWatch = resource(&session);
    let law: LawWatch = resource(&session);
    let law_heard = law.warnings + law.searches;
    expect(law_heard >= 1, || {
        format!("nobody called the police about {} blows", seen.landed)
    })?;
    let after = resource::<ConflictWatch>(&session).people;
    expect(after == people, || {
        format!("{people} people were on the street before the fight and {after} after")
    })?;
    frames += session.frames;
    drop(session);

    // Nobody is bold: whoever is struck runs, and nobody strikes back.
    let mut timid = Session::start(physics(), Coast::with_town()?, |config| {
        keeps_to_the_street(config);
        let _ = config.rules.set("strike.stands_ground_above", 2.0);
    })?;
    timid.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    timid.run("the town waking", 3.0)?;
    let struck = strike_until(&mut timid, CHASE_SECONDS, |seen| seen.landed >= 1)?;
    timid.run("the blow being felt", 0.3)?;
    let ran = resource::<ConflictWatch>(&timid).fleeing;
    let quiet: StrikeWatch = resource(&timid);
    expect(
        struck && ran >= 1 && quiet.fighting == 0 && quiet.taken == 0,
        || format!("someone timid who was struck did not run: {ran} ran, {quiet:?}"),
    )?;
    frames += timid.frames;
    drop(timid);

    // Switched off, nothing comes of it.
    let mut off = Session::start(physics(), Coast::with_town()?, |config| {
        keeps_to_the_street(config);
        let _ = config.rules.set("strike.enabled", 0.0);
    })?;
    off.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    off.run("the town waking", 3.0)?;
    strike_until(&mut off, IDLE_SECONDS, |_| false)?;
    let idle: StrikeWatch = resource(&off);
    expect(idle.landed == 0 && idle.hurt == 0, || {
        format!("with striking off blows still landed: {idle:?}")
    })?;
    frames += off.frames;

    Ok(StrikeReport {
        landed: seen.landed,
        taken: seen.taken,
        blocked: seen.blocked,
        guarded_cost,
        open_cost,
        health_left,
        up_after_s,
        law_heard,
        ran,
        landed_when_off: idle.landed,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn blows_are_answered_blocked_and_mended() {
        let report = check_strike(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.landed >= 3 && report.taken >= 4, "{report:?}");
        assert!(report.guarded_cost < report.open_cost, "{report:?}");
        assert!(report.health_left > 0.0, "{report:?}");
        assert_eq!(report.landed_when_off, 0, "{report:?}");
    }
}
