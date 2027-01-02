//! The headless check of people who are hired and people who remember.
//!
//! The player hires someone on the street, who must walk where they walk,
//! get into their car, get out of it with them, and go when told to. Then
//! the player pushes someone over, who must remember it until they are given
//! a hand up, and pushes another, which the save must hold. In a second
//! session everyone is wary, and nobody will do anything for the player.

use super::strike::{nearest, resource};
use super::town::{choice_for, choose};
use super::{Coast, Moment, STREET_NORTH_M, Session, expect};
use crate::play::{CompanyWatch, ConflictWatch, LawWatch, StrikeWatch};
use ow_math::wrap_angle;
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, SaveGame};
use std::f64::consts::{FRAC_PI_2, PI};

/// How far the player walks with someone along, in metres.
const WALKS_M: f64 = 30.0;
/// How far the player drives with someone in the car, in metres.
const DRIVES_M: f64 = 60.0;
/// How near a player someone who is along keeps, in metres.
const KEEPS_WITHIN_M: f64 = 5.0;
/// How long the player may go after somebody, in seconds.
const CHASE_SECONDS: f64 = 90.0;
/// How near someone the player pushes them, in metres.
const PUSH_FROM_M: f64 = 1.0;
/// Slower than this the player stands against something, in metres a second.
const STANDS_M_S: f64 = 0.3;
/// How long they stand against it before they step aside, in seconds.
const STANDS_FOR_S: f64 = 1.0;
/// How long they back off and then step aside, in seconds.
const ASIDE_FOR_S: f64 = 0.8;

/// What the check of company measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CompanyReport {
    /// What the company cost, in cents.
    pub wage_cents: i64,
    /// The farthest behind they were on foot, in metres.
    pub behind_m: f64,
    /// How far from the player they got out of the car, in metres.
    pub got_out_m: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// How far from the player whoever is along is, in metres.
fn along_m(session: &Session, at: &Moment) -> Option<f64> {
    let place = *resource::<CompanyWatch>(session).along.first()?;
    let local = session.frame.to_local(place.to_ecef());
    Some((local.x - at.east_m).hypot(-local.z - at.north_m))
}

/// Goes up to whoever is nearest and talks to them. Returns where the player
/// stands.
pub(super) fn talk_to_someone(session: &mut Session) -> Result<Moment, String> {
    let (mut stood_s, mut asides, mut last) = (0.0, 0_u32, None);
    for _ in 0..(CHASE_SECONDS * super::RATE_HZ) as u32 {
        let Some(at) = session.step()? else {
            continue;
        };
        if session.status().prompt.starts_with("Press E to talk to") {
            session.set(|input| {
                input.forward = 0.0;
                input.sprint = false;
                input.use_presses += 1;
            });
            return session.run("stopping someone", 0.3);
        }
        stood_s = if at.speed_m_s < STANDS_M_S {
            stood_s + 1.0 / super::RATE_HZ
        } else {
            0.0
        };
        let standing = resource::<ConflictWatch>(session).standing;
        if let Some((east, north)) = nearest(session, &at, &standing) {
            last = Some((at, east, north));
            if stood_s > STANDS_FOR_S {
                // Against a wall, or in under a helicopter: back out of it,
                // and round it by either side in turn.
                let towards_rad = east.atan2(north);
                let side = if asides % 2 == 0 { 1.0 } else { -1.0 };
                session.set(|input| input.heading_rad = (towards_rad + PI) as f32);
                session.run("backing off", ASIDE_FOR_S)?;
                session.set(|input| {
                    input.heading_rad = (towards_rad + side * FRAC_PI_2) as f32;
                });
                session.run("stepping aside", ASIDE_FOR_S * f64::from(1 + asides / 2))?;
                asides += 1;
                stood_s = 0.0;
                continue;
            }
            session.set(|input| {
                input.heading_rad = east.atan2(north) as f32;
                input.forward = 1.0;
                input.sprint = true;
            });
        }
    }
    Err(format!(
        "nobody could be talked to; the player and the way to the nearest: {last:?}, \
         told {:?}, stepped aside {asides} times",
        session.status().prompt
    ))
}

/// Goes up to whoever is nearest and pushes them over.
fn push_someone(session: &mut Session) -> Result<(), String> {
    let before = resource::<LawWatch>(session).pushes;
    for frame in 0..(CHASE_SECONDS * super::RATE_HZ) as u32 {
        let Some(at) = session.step()? else {
            continue;
        };
        if resource::<LawWatch>(session).pushes > before {
            session.set(|input| {
                input.forward = 0.0;
                input.sprint = false;
            });
            return Ok(());
        }
        let standing = resource::<ConflictWatch>(session).standing;
        if let Some((east, north)) = nearest(session, &at, &standing) {
            let left = east.hypot(north);
            session.set(|input| {
                input.heading_rad = east.atan2(north) as f32;
                input.forward = if left > PUSH_FROM_M * 0.8 { 1.0 } else { 0.05 };
                input.sprint = left > PUSH_FROM_M * 1.5;
                input.push_presses += u32::from(left < PUSH_FROM_M && frame % 6 == 0);
            });
        }
    }
    Err("nobody could be pushed over".to_owned())
}

/// Hires someone and walks and drives with them on `physics`, then wrongs
/// and helps people, and reports how it went, or says what went wrong.
pub fn check_company(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<CompanyReport, String> {
    use PlayerActivity::{Driving, OnFoot};
    let mut session = Session::start(physics(), Coast::with_town()?, |config| {
        // Nobody stops the player half way, and nobody strikes back.
        for (rule, value) in [
            ("law.sought_at", 1_000.0),
            ("strike.stands_ground_above", 2.0),
            ("traffic.density", 0.0),
            ("traffic.parked_share", 0.0),
            // Only whoever is wronged minds: `check_daily` sees to those who look on.
            ("daily.sees_within_m", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    session.run("the town waking", 1.0)?;

    // Hire the first who has time.
    let had_cents = session.status().money_cents;
    let mut said = Vec::new();
    for _ in 0..4 {
        talk_to_someone(&mut session)?;
        let line = choice_for(&session.status(), "Come along")?;
        said = choose(&mut session, line)?.panel;
        choose(&mut session, 0)?;
        if resource::<CompanyWatch>(&session).hired == 1 {
            break;
        }
        session.run("waiting for them to have time", 4.0)?;
    }
    let wage_cents = had_cents - session.status().money_cents;
    expect(
        resource::<CompanyWatch>(&session).along.len() == 1 && wage_cents == 3_000,
        || format!("nobody could be hired, for {wage_cents} cents: {said:?}"),
    )?;

    // They come along on foot.
    let from = session.run("setting out", 0.1)?;
    let mut at = from;
    let mut behind_m: f64 = 0.0;
    session.set(|input| {
        input.heading_rad = FRAC_PI_2 as f32;
        input.forward = 1.0;
        input.sprint = true;
    });
    for _ in 0..(40.0 * super::RATE_HZ) as u32 {
        if at.distance_m(&from) > WALKS_M {
            break;
        }
        if let Some(moment) = session.step()? {
            at = moment;
        }
        behind_m = behind_m.max(along_m(&session, &at).unwrap_or(f64::INFINITY));
    }
    session.set(|input| (input.forward, input.sprint) = (0.0, false));
    at = session.run("standing", 2.0)?;
    let near_m = along_m(&session, &at).unwrap_or(f64::INFINITY);
    expect(
        at.distance_m(&from) > WALKS_M * 0.9 && behind_m < 10.0 && near_m < KEEPS_WITHIN_M,
        || format!("they were up to {behind_m:.1} m behind, and {near_m:.1} m at the end"),
    )?;

    // To the car, which stands ahead of the start, and off in it.
    super::traversal::walk_to(&mut session, "walking to the car", (1.5, 7.0), 0.5, 60.0)?;
    session.run("them catching up", 2.0)?;
    // Whoever catches up may push past: back to the door.
    super::traversal::walk_to(
        &mut session,
        "stepping up to the car",
        (1.5, 7.0),
        0.5,
        20.0,
    )?;
    session.set(|input| input.use_presses += 1);
    let from = session.until("getting in", 3.0, |m| m.activity == Driving)?;
    session.run("them getting in", 1.0)?;
    let seen: CompanyWatch = resource(&session);
    expect(seen.in_cars == 1 && seen.along.is_empty(), || {
        format!("they did not get into the car: {seen:?}")
    })?;
    // Out onto the street, and east along it.
    at = from;
    let mut heading_rad = 0.0;
    session.set(|input| input.forward = 0.4);
    for _ in 0..(60.0 * super::RATE_HZ) as u32 {
        if at.distance_m(&from) > DRIVES_M {
            break;
        }
        let wanted = 9.0_f64.atan2(STREET_NORTH_M - at.north_m);
        heading_rad = at.course_rad.unwrap_or(heading_rad);
        let off = wrap_angle(wanted - heading_rad);
        session.set(|input| input.right = (off * 2.0).clamp(-1.0, 1.0) as f32);
        if let Some(moment) = session.step()? {
            at = moment;
        }
    }
    expect(at.distance_m(&from) > DRIVES_M, || {
        format!("the car did not get along the street: {at:?}")
    })?;
    session.set(|input| (input.forward, input.right, input.jump) = (0.0, 0.0, true));
    session.until("stopping", 20.0, |m| m.speed_m_s < 0.2)?;
    session.set(|input| {
        input.jump = false;
        input.use_presses += 1;
    });
    at = session.until("getting out", 3.0, |m| m.activity == OnFoot)?;
    let got_out_m = along_m(&session, &at).unwrap_or(f64::INFINITY);
    expect(got_out_m < KEEPS_WITHIN_M, || {
        format!("they did not get out with the player: {got_out_m:.1} m away")
    })?;

    // Away from the car, and tell them that is all.
    session.set(|input| {
        input.heading_rad = 0.0;
        input.forward = 1.0;
    });
    session.until("walking off", 20.0, |m| m.distance_m(&at) > 8.0)?;
    session.set(|input| input.forward = 0.0);
    session.run("them catching up", 3.0)?;
    let offered = session.status().prompt;
    expect(offered.contains("manage from here"), || {
        format!("whoever is along cannot be let go: {offered:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.run("letting them go", 0.5)?;
    let seen: CompanyWatch = resource(&session);
    expect(seen.along.is_empty(), || {
        format!("they did not go: {seen:?}")
    })?;

    // The car may have caught somebody on the way.
    let before = seen.wary;
    // Push someone over: they mind. Give them a hand up: they mind less.
    push_someone(&mut session)?;
    session.run("them minding", 0.1)?;
    let minded = resource::<CompanyWatch>(&session).wary;
    for _ in 0..20 {
        if resource::<StrikeWatch>(&session).helped > 0 {
            break;
        }
        session.set(|input| input.use_presses += 1);
        session.run("helping them up", 0.1)?;
        choose(&mut session, 0)?;
    }
    let helped = resource::<StrikeWatch>(&session).helped;
    let after = resource::<CompanyWatch>(&session).wary;
    expect(
        minded == before + 1 && helped == 1 && after == before,
        || {
            format!(
                "{before}, {minded} and {after} minded before, pushed over and helped up: {helped}"
            )
        },
    )?;
    push_someone(&mut session)?;
    session.run("the game being kept", 3.0)?;
    let save = resource::<SaveGame>(&session);
    expect(save.regard.iter().any(|(_, thinks)| *thinks < -0.5), || {
        format!("the save does not say who minds what: {:?}", save.regard)
    })?;
    let frames = session.frames;

    // Carried on, they mind still. With everyone wary nobody is any help.
    let mut again = Session::start(physics(), Coast::with_town()?, |config| {
        config.load = Some(save);
        let _ = config.rules.set("regard.wary_below", 0.5);
    })?;
    again.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    again.run("the town waking", 1.0)?;
    expect(resource::<CompanyWatch>(&again).wary >= 1, || {
        "it was forgotten with the save".to_owned()
    })?;
    talk_to_someone(&mut again)?;
    let greeted = again.status();
    let had_cents = greeted.money_cents;
    let asked = choose(&mut again, choice_for(&greeted, "any work")?)?;
    let hired = choose(&mut again, choice_for(&asked, "Come along")?)?;
    expect(
        resource::<CompanyWatch>(&again).hired == 0
            && hired.money_cents == had_cents
            && !asked.panel.iter().any(|line| line.contains("parcel")),
        || format!("someone wary helped all the same: {asked:?}, {hired:?}"),
    )?;
    Ok(CompanyReport {
        wage_cents,
        behind_m,
        got_out_m,
        frames: frames + again.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn someone_hired_comes_along_and_someone_wronged_remembers() {
        let report = check_company(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.behind_m < 10.0, "{report:?}");
    }
}
