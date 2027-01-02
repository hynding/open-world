//! A player plays tennis, shoots hoops, plays soccer, football and baseball and throws a ball
//! to others on courts and fields of the map.

use super::sound::heard_in;
use super::{Coast, Session, expect};
use crate::play::SportWatch;
use ow_built::PavedKind;
use ow_geo::Geodetic;
use ow_math::DVec3;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;
use ow_sound::NoiseKind;

/// Where the middle of either court is, in metres east and north of the start, and how long
/// and wide the ground of each is, in metres.
const COURT_M: (f64, f64) = (-20.0, -5.0);
const TENNIS_M: (f64, f64) = (27.0, 13.0);
const HALF_COURT_M: (f64, f64) = (14.0, 15.0);
const FIELD_M: (f64, f64) = (48.0, 32.0);
const DIAMOND_M: (f64, f64) = (60.0, 60.0);
const FOOTBALL_M: (f64, f64) = (60.0, 30.0);
const SMALL_DIAMOND_M: (f64, f64) = (13.0, 13.0);
const SAND_M: (f64, f64) = (23.0, 15.0);
/// How near the goal the player of soccer kicks, in metres.
const KICKS_WITHIN_M: f64 = 15.0;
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
    /// How many times a ball was kicked on the field, and how many were the player's.
    pub kicked: (u32, u32),
    /// How many goals there were, and how many were the player's.
    pub goals: (u32, u32),
    /// How many times a ball was hit on the diamond, and how many were the player's.
    pub hits: (u32, u32),
    /// How many were out there.
    pub outs: u32,
    /// How many passes were caught on the football field, and how many were the player's.
    pub passes: (u32, u32),
    /// How many tries there were at it, and how many touchdowns.
    pub tries: (u32, u32),
    /// How many times a ball was caught in a ring of friends, and how many were the player's.
    pub caught: (u32, u32),
    /// How many frames the sessions took.
    pub frames: u32,
}

fn watch(session: &Session) -> SportWatch {
    session.watched()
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
        for name in [
            "tennis.in_use_share",
            "basketball.in_use_share",
            "soccer.in_use_share",
            "baseball.in_use_share",
            "football.in_use_share",
            "catch.in_use_share",
        ] {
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
fn play(session: &mut Session, name: &str) -> Result<(), String> {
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
        let aim_m = (aim.0 - at.east_m).hypot(aim.1 - at.north_m);
        let shoots = match name {
            "basketball" => seen.may_play,
            "soccer" => seen.may_play && aim_m < KICKS_WITHIN_M,
            "baseball" | "football" | "catch" => seen.may_play,
            _ => false,
        };
        let goes = !shoots && away_m > STANDS_WITHIN_M;
        let heading = if goes {
            east.atan2(north)
        } else {
            (aim.0 - at.east_m).atan2(aim.1 - at.north_m)
        };
        let is_due = name == "tennis" && away_m < PRESSES_WITHIN_M;
        let ready = seen.may_play && (shoots || is_due);
        // A swing has one right moment.
        let press = ready && (name == "baseball" || since_press_s > PRESSES_EVERY_S);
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
    let is_told = ["You ", "Runs ", "In a row"]
        .iter()
        .any(|told| prompt.starts_with(told));
    expect(joined.joined == 1 && is_told, || {
        format!("the player is not in the game: {joined:?}, told {prompt:?}")
    })?;
    play(session, name)?;
    let seen = watch(session);
    session.set(|input| input.use_presses += 1);
    session.run("leaving", 0.3)?;
    let left = watch(session);
    let is_used = left.in_use != (0, 0) || left.soccer_in_use + left.baseball_in_use > 0;
    let is_used = is_used || left.football_in_use + left.catch_in_use > 0;
    expect(left.joined == 0 && is_used, || {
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
    let mut session = beside(physics(), (PavedKind::Soccer, FIELD_M), &[])?;
    let field = joins(&mut session, "soccer")?;
    let heard = [NoiseKind::FootKick, NoiseKind::NetCatches, NoiseKind::Cheer];
    heard_in(&session, &heard)?;
    frames += session.frames;
    let mut session = beside(physics(), (PavedKind::Baseball, DIAMOND_M), &[])?;
    let diamond = joins(&mut session, "baseball")?;
    let heard = [
        NoiseKind::BatCracks,
        NoiseKind::MittPops,
        NoiseKind::UmpireCalls,
    ];
    heard_in(&session, &heard)?;
    frames += session.frames;
    let mut session = beside(physics(), (PavedKind::Football, FOOTBALL_M), &[])?;
    let gridiron = joins(&mut session, "football")?;
    let heard = [
        NoiseKind::SnapCount,
        NoiseKind::PassThrown,
        NoiseKind::Whistle,
    ];
    heard_in(&session, &heard)?;
    frames += session.frames;
    let mut session = beside(physics(), (PavedKind::Baseball, SMALL_DIAMOND_M), &[])?;
    let ring = joins(&mut session, "catch")?;
    heard_in(&session, &[NoiseKind::PassThrown, NoiseKind::MittPops])?;
    frames += session.frames;
    let report = SportReport {
        struck: seen.struck,
        points: seen.points,
        shots: hoops.shots,
        made: hoops.made,
        kicked: field.kicked,
        goals: field.goals,
        hits: diamond.hits,
        outs: diamond.outs,
        passes: gridiron.passes,
        tries: (gridiron.tries, gridiron.touchdowns),
        caught: ring.caught,
        frames,
    };
    expect(report.struck.1 >= 4 && report.points >= 2, || {
        format!("there was no tennis to speak of: {report:?}")
    })?;
    expect(report.shots.1 >= 3 && report.made.0 >= 1, || {
        format!("there was no basketball to speak of: {report:?}")
    })?;
    expect(report.kicked.1 >= 2 && report.goals.0 >= 1, || {
        format!("there was no soccer to speak of: {report:?}")
    })?;
    expect(report.hits.1 >= 1 && report.outs >= 2, || {
        format!("there was no baseball to speak of: {report:?}")
    })?;
    expect(
        report.tries.0 >= 4 && report.passes.0 >= 2 && report.passes.1 >= 1,
        || format!("there was no football to speak of: {report:?}"),
    )?;
    expect(report.caught.0 >= 20 && report.caught.1 >= 4, || {
        format!("nobody threw a ball to the player: {report:?}")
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
    fn a_player_plays_tennis_hoops_soccer_and_baseball() {
        let report = check_sport(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.struck.0 > report.struck.1, "{report:?}");
    }
}
