//! A player plays tennis and shoots hoops on courts of the map.

use super::{Coast, Session, expect};
use crate::play::SportWatch;
use ow_built::PavedKind;
use ow_geo::Geodetic;
use ow_math::DVec3;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;

/// Where the middle of either court is, in metres east and north of the start, and how long
/// and wide the ground of each is, in metres.
const COURT_M: (f64, f64) = (-20.0, -5.0);
const TENNIS_M: (f64, f64) = (27.0, 13.0);
const HALF_COURT_M: (f64, f64) = (14.0, 15.0);
const SAND_M: (f64, f64) = (23.0, 15.0);
/// Where the player walks up to it.
const WALKS_TO_M: (f64, f64) = (-12.0, -5.0);
/// How long the player plays each game for, in seconds.
const PLAYS_S: f64 = 150.0;
/// How near the player goes to where they should be, in metres, and how near the ball has to
/// come to there before they strike.
const STANDS_WITHIN_M: f64 = 0.35;
const PRESSES_WITHIN_M: f64 = 1.5;
/// How often they press for the ball at most, in seconds.
const PRESSES_EVERY_S: f64 = 0.3;

/// What the check of the courts measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SportReport {
    /// How often the tennis ball was struck, and how often by the player.
    pub struck: (u32, u32),
    /// How many points of tennis were won.
    pub points: u32,
    /// How many shots there were at the basket, and how many were the player's.
    pub shots: (u32, u32),
    /// How many of them went in, and how many of the player's.
    pub made: (u32, u32),
    /// How many frames the sessions took.
    pub frames: u32,
}

fn watch(session: &Session) -> SportWatch {
    session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<SportWatch>())
        .copied()
        .unwrap_or_default()
}

/// Starts a session beside a ground for a game.
fn beside(
    physics: Box<dyn PhysicsPort>,
    (kind, size_m): (PavedKind, (f64, f64)),
    rules: &[(&str, f64)],
) -> Result<Session, String> {
    let mut coast = Coast::new()?;
    coast.grounds.push((kind, COURT_M, size_m));
    let mut session = Session::start(physics, coast, |config| {
        for name in ["tennis.in_use_share", "basketball.in_use_share"] {
            let _ = config.rules.set(name, 1.0);
        }
        for (name, value) in rules {
            let _ = config.rules.set(name, *value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("people coming to the court", 1.0)?;
    Ok(session)
}

/// Where a place in Earth-centred metres is, in metres east and north of the start.
fn around(session: &Session, at: Option<DVec3>) -> Option<(f64, f64)> {
    let at = Geodetic::from_ecef(at?);
    session.around(&[at]).first().copied()
}

/// Plays for a while: goes to where the ball will be, looks at where it is to go, and presses.
fn play(session: &mut Session, stands_to_shoot: bool) -> Result<(), String> {
    let mut since_press_s = 0.0;
    for _ in 0..(PLAYS_S * super::RATE_HZ) as u32 {
        let Some(at) = session.step()? else {
            continue;
        };
        since_press_s += 1.0 / super::RATE_HZ;
        let seen = watch(session);
        let (Some(to), Some(aim)) = (around(session, seen.be_at), around(session, seen.aim_at))
        else {
            return Err(format!("the player is not in the game any more: {seen:?}"));
        };
        let (east, north) = (to.0 - at.east_m, to.1 - at.north_m);
        let away_m = east.hypot(north);
        let shoots = stands_to_shoot && seen.may_play;
        let goes = !shoots && away_m > STANDS_WITHIN_M;
        let heading = if goes {
            east.atan2(north)
        } else {
            (aim.0 - at.east_m).atan2(aim.1 - at.north_m)
        };
        let ready = seen.may_play && (shoots || away_m < PRESSES_WITHIN_M);
        let press = ready && since_press_s > PRESSES_EVERY_S;
        if press || !seen.may_play {
            since_press_s = if press {
                0.0
            } else {
                since_press_s.min(PRESSES_EVERY_S * 0.5)
            };
        }
        session.set(|input| {
            input.forward = if goes { 1.0 } else { 0.0 };
            input.sprint = away_m > 2.0;
            input.heading_rad = heading as f32;
            input.push_presses += u32::from(press);
        });
    }
    session.set(|input| {
        input.forward = 0.0;
        input.sprint = false;
    });
    Ok(())
}

/// Walks up to a game, joins it, plays it and leaves it.
fn joins(session: &mut Session, name: &str) -> Result<SportWatch, String> {
    super::traversal::walk_to(session, "walking to the court", WALKS_TO_M, 1.0, 30.0)?;
    session.run("standing by the court", 0.5)?;
    let prompt = session.status().prompt;
    expect(prompt.contains(&format!("play {name}")), || {
        format!(
            "nothing is offered by the court: {prompt:?}, {:?}",
            watch(session)
        )
    })?;
    session.set(|input| input.use_presses += 1);
    session.run("joining", 0.3)?;
    let joined = watch(session);
    let prompt = session.status().prompt;
    expect(joined.joined == 1 && prompt.starts_with("You "), || {
        format!("the player is not in the game: {joined:?}, told {prompt:?}")
    })?;
    play(session, name == "basketball")?;
    let seen = watch(session);
    session.set(|input| input.use_presses += 1);
    session.run("leaving", 0.3)?;
    let left = watch(session);
    expect(left.joined == 0 && left.in_use != (0, 0), || {
        format!("the player is still in the game: {left:?}")
    })?;
    Ok(seen)
}

/// Plays both games on the adapters `physics` makes and reports how they went, or says what
/// went wrong.
pub fn check_sport(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<SportReport, String> {
    let tennis = (PavedKind::Tennis, TENNIS_M);
    let mut session = beside(physics(), tennis, &[])?;
    let seen = joins(&mut session, "tennis")?;
    let mut frames = session.frames;
    let mut session = beside(physics(), (PavedKind::Basketball, HALF_COURT_M), &[])?;
    let hoops = joins(&mut session, "basketball")?;
    frames += session.frames;
    let report = SportReport {
        struck: seen.struck,
        points: seen.points,
        shots: hoops.shots,
        made: hoops.made,
        frames,
    };
    expect(report.struck.1 >= 4 && report.points >= 2, || {
        format!("there was no tennis to speak of: {report:?}")
    })?;
    expect(report.shots.1 >= 3 && report.made.0 >= 1, || {
        format!("there was no basketball to speak of: {report:?}")
    })?;
    // The map's volleyball courts are in use too, and have one net each.
    let sand = (PavedKind::Volleyball, SAND_M);
    let mut session = beside(physics(), sand, &[("volleyball.in_use_share", 1.0)])?;
    super::traversal::walk_to(&mut session, "walking to the sand", WALKS_TO_M, 1.0, 30.0)?;
    session.run("standing by the sand", 0.5)?;
    let prompt = session.status().prompt;
    expect(prompt.ends_with("to play volleyball"), || {
        format!("nothing is offered by the sand: {prompt:?}")
    })?;
    // Nobody plays by night, nor where the rules say there is no game.
    for rules in [[("time.fixed_hour", 23.0)], [("tennis.enabled", 0.0)]] {
        let empty = beside(physics(), tennis, &rules)?;
        let seen = watch(&empty);
        expect(seen.in_use == (0, 0), || {
            format!("there is a game with {rules:?}: {seen:?}")
        })?;
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_player_plays_tennis_and_shoots_hoops() {
        let report = check_sport(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.struck.0 > report.struck.1, "{report:?}");
    }
}
