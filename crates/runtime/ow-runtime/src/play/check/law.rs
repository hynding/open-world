//! The headless check of pushes and of the law's answer.
//!
//! A player walks up to people on the made-up street and pushes them
//! over. The first push must put someone on the ground and earn a
//! warning; a few more must send an officer, who must be shown to the
//! player, take a real time to cover a real distance, and hand out the
//! penalty on arriving. A second session with the law switched off
//! pushes people the same way and nobody comes. In a third the officer
//! is slow and short-sighted, and the player is lost.

use super::{Coast, HOUSE_HALF_DEPTH_M, SHOP_NORTH_M, Session, expect};
use crate::play::{ConflictWatch, LawWatch};
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;

/// How long the player may chase one person, in seconds.
const CHASE_SECONDS: f64 = 60.0;
/// How near someone the player presses the push control, in metres.
const PUSH_FROM_M: f64 = 1.2;
/// The most pushes the check makes before an officer must be coming.
const MOST_PUSHES: u32 = 6;
/// How long the officer is given to arrive, in seconds.
const ARRIVE_SECONDS: f64 = 90.0;

/// What the check of pushes and the law measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LawReport {
    /// How many pushes it took for an officer to set out.
    pub pushes_until_sought: u32,
    /// How far from the player the officer set out, in metres.
    pub officer_set_out_m: f64,
    /// How long the officer took to arrive, in seconds.
    pub officer_arrival_s: f64,
    /// What the player paid on being stopped, in cents.
    pub penalty_cents: i64,
    /// How many people the player pushed over with the law switched off.
    pub pushes_with_law_off: u32,
    /// How many officers set out with the law switched off.
    pub searches_with_law_off: u32,
    /// How many times the player of the last session was lost.
    pub lost: u32,
    /// How many frames the three sessions took.
    pub frames: u32,
}

fn law(session: &Session) -> LawWatch {
    session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<LawWatch>())
        .cloned()
        .unwrap_or_default()
}

fn people(session: &Session) -> ConflictWatch {
    session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<ConflictWatch>())
        .cloned()
        .unwrap_or_default()
}

/// Walks at whoever on the street is nearest and on their feet, and
/// pushes them over.
pub(super) fn push_someone(session: &mut Session) -> Result<(), String> {
    let pushes = law(session).pushes;
    let mut pressed_at = None;
    for frame in 0..(CHASE_SECONDS * super::RATE_HZ) as u32 {
        let Some(moment) = session.step()? else {
            continue;
        };
        if law(session).pushes > pushes {
            session.set(|input| input.forward = 0.0);
            return Ok(());
        }
        let seen = people(session);
        let nearest = seen
            .standing
            .iter()
            .map(|place| {
                let local = session.frame.to_local(place.to_ecef());
                (local.x, -local.z)
            })
            .filter(|(_, north)| *north < SHOP_NORTH_M - HOUSE_HALF_DEPTH_M - 1.0)
            .map(|(east, north)| (east - moment.east_m, north - moment.north_m))
            .min_by(|a, b| a.0.hypot(a.1).total_cmp(&b.0.hypot(b.1)));
        let Some((east, north)) = nearest else {
            continue;
        };
        let near = east.hypot(north) < PUSH_FROM_M;
        // One press, then a moment for it to be seen before another.
        let press = near && pressed_at.is_none_or(|at| frame > at + 45);
        if press {
            pressed_at = Some(frame);
        }
        session.set(|input| {
            input.heading_rad = east.atan2(north) as f32;
            input.forward = 1.0;
            input.sprint = !near;
            input.push_presses += u32::from(press);
        });
    }
    Err(format!(
        "the player reached nobody to push in {CHASE_SECONDS} s: {:?}",
        law(session)
    ))
}

/// Pushes people until an officer sets out. Returns how many pushes it took.
fn push_until_sought(session: &mut Session) -> Result<u32, String> {
    for pushes in 1..=MOST_PUSHES {
        push_someone(session)?;
        session.run("the push being seen", 0.6)?;
        if law(session).searches >= 1 {
            return Ok(pushes);
        }
    }
    Err(format!(
        "{MOST_PUSHES} pushes sent no officer: {:?}",
        law(session)
    ))
}

/// Pushes people over on `physics` and reports what the law did, or
/// says what went wrong.
///
/// `physics` is asked for an adapter three times: for the session with
/// the rules as shipped, for the one with the law switched off, and for
/// one in which the player is lost.
pub fn check_law(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<LawReport, String> {
    let mut session = Session::start(physics(), Coast::with_town()?, |_| {})?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("the town waking", 3.0)?;
    let money = session.status().money_cents;
    let people_before = people(&session).people;

    // One push: someone is on the ground and the player is warned.
    push_someone(&mut session)?;
    session.run("the push being seen", 0.6)?;
    let (first, down) = (law(&session), people(&session));
    expect(first.pushes == 1 && down.down >= 1, || {
        format!("after one push: {first:?}, {down:?}")
    })?;
    expect(first.warnings == 1 && first.searches == 0, || {
        format!("one push should earn a warning and no more: {first:?}")
    })?;
    let told = session.status().prompt;
    expect(told.contains("pushed") && told.contains("police"), || {
        format!("the player was not told about the warning: {told:?}")
    })?;
    expect(session.status().money_cents == money, || {
        "a warning cost money".to_owned()
    })?;

    // More of the same: an officer sets out, and the player is shown them.
    let pushes_until_sought = 1 + push_until_sought(&mut session)?;
    let sought = law(&session);
    let Some(officer) = sought.officers.first().copied() else {
        return Err(format!("an officer set out but is nowhere: {sought:?}"));
    };
    let officer_local = {
        let local = session.frame.to_local(officer.to_ecef());
        (local.x, -local.z)
    };
    let shown_m = session
        .people()
        .into_iter()
        .map(|(east, north)| (east - officer_local.0).hypot(north - officer_local.1))
        .fold(f64::INFINITY, f64::min);
    expect(shown_m < 6.0, || {
        format!("the player is shown nobody within {shown_m:.0} m of the officer")
    })?;

    // The player waits. The officer takes a real time to come.
    session.set(|input| {
        input.forward = 0.0;
        input.sprint = false;
    });
    let mut arrived = None;
    for _ in 0..(ARRIVE_SECONDS * super::RATE_HZ) as u32 {
        session.step()?;
        let seen = law(&session);
        if seen.stopped >= 1 {
            arrived = Some(seen);
            break;
        }
    }
    let Some(arrived) = arrived else {
        return Err(format!(
            "no officer arrived in {ARRIVE_SECONDS} s: {:?}",
            law(&session)
        ));
    };
    let rules = ow_agents::LawRules::default();
    let least_s = (arrived.last_set_out_m - rules.reach_m) / rules.officer_m_s * 0.8;
    expect(
        arrived.last_set_out_m > 40.0 && arrived.last_arrival_s >= least_s,
        || format!("the officer came too far too fast: {arrived:?}"),
    )?;
    session.run("being told", 0.2)?;
    let status = session.status();
    // So much for being stopped at all, and so much for each push.
    let owed = rules.penalty_dollars + rules.push_dollars * f64::from(pushes_until_sought);
    let owed_cents = (owed * 100.0) as i64;
    expect(
        arrived.penalties_cents == owed_cents && status.money_cents == money - owed_cents,
        || {
            format!(
                "the player had {money} cents and has {} after a penalty of {}",
                status.money_cents, arrived.penalties_cents
            )
        },
    )?;
    expect(
        status.prompt.contains("for pushing people. Penalty"),
        || {
            format!(
                "the player was not told of the penalty: {:?}",
                status.prompt
            )
        },
    )?;
    session.run("the officer going", 12.0)?;
    let (after, after_people) = (law(&session), people(&session));
    expect(after.officers.is_empty() && after.searches == 1, || {
        format!("the officer stayed, or another came: {after:?}")
    })?;
    expect(
        after_people.people == people_before && after_people.down == 0,
        || format!("{people_before} people were out before; afterwards: {after_people:?}"),
    )?;
    let frames = session.frames;
    drop(session);

    // With the law off the same pushes bring nobody.
    let mut lawless = Session::start(physics(), Coast::with_town()?, |config| {
        let _ = config.rules.set("law.enabled", 0.0);
    })?;
    lawless.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    lawless.run("the town waking", 3.0)?;
    let lawless_money = lawless.status().money_cents;
    for _ in 0..4 {
        push_someone(&mut lawless)?;
        lawless.run("the push being seen", 0.6)?;
    }
    let quiet = law(&lawless);
    expect(
        quiet.pushes == 4 && quiet.warnings == 0 && quiet.searches == 0,
        || format!("with the law off: {quiet:?}"),
    )?;
    expect(lawless.status().money_cents == lawless_money, || {
        "with the law off the player still paid".to_owned()
    })?;
    let lawless_frames = lawless.frames;
    drop(lawless);

    // A slow, short-sighted officer loses the player.
    let mut fled = Session::start(physics(), Coast::with_town()?, |config| {
        let _ = config.rules.set("law.officer_m_s", 0.5);
        let _ = config.rules.set("law.lose_beyond_m", 20.0);
        let _ = config.rules.set("law.search_seconds", 5.0);
    })?;
    fled.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    fled.run("the town waking", 3.0)?;
    let fled_money = fled.status().money_cents;
    push_until_sought(&mut fled)?;
    fled.run("staying out of sight", 8.0)?;
    let gone = law(&fled);
    expect(
        gone.lost == 1 && gone.stopped == 0 && gone.officers.is_empty(),
        || format!("the player should have been lost: {gone:?}"),
    )?;
    expect(fled.status().money_cents == fled_money, || {
        "a player who was lost still paid".to_owned()
    })?;

    Ok(LawReport {
        pushes_until_sought,
        officer_set_out_m: arrived.last_set_out_m,
        officer_arrival_s: arrived.last_arrival_s,
        penalty_cents: arrived.penalties_cents,
        pushes_with_law_off: quiet.pushes,
        searches_with_law_off: quiet.searches,
        lost: gone.lost,
        frames: frames + lawless_frames + fled.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn pushing_people_brings_a_warning_then_an_officer_and_a_penalty() {
        let report = check_law(|| Box::new(NullPhysics::new())).unwrap();
        assert!(
            (2..=MOST_PUSHES + 1).contains(&report.pushes_until_sought),
            "{report:?}"
        );
        assert_eq!(report.searches_with_law_off, 0, "{report:?}");
        assert_eq!(report.lost, 1, "{report:?}");
    }
}
