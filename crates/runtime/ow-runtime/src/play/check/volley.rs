//! A player joins a game of volleyball on the beach, plays the ball and
//! leaves again.

use super::traversal::walk_to;
use super::{Coast, Session, expect};
use crate::play::{PlacedCourt, VolleyWatch};
use ow_geo::Geodetic;
use ow_math::Transform;
use ow_port_physics::PhysicsPort;
use ow_session::{Appearance, PlayerActivity, StandIn};

/// Where the middle of the court is, in metres east and north of the
/// start. It runs east and west, on the flat before the beach.
const COURT_M: (f64, f64) = (-25.0, -5.0);
/// Where the player walks up to it.
const WALKS_UP_TO_M: (f64, f64) = (-20.0, -5.0);
/// How long the player plays for, in seconds.
const PLAYS_S: f64 = 150.0;
/// How near the ball must be to where the player stands, in metres, and
/// how high at most, before they press for it.
const PRESSES_WITHIN_M: f64 = 1.6;
const PRESSES_UNDER_M: f64 = 3.0;
/// How near to where the ball comes down the player walks, in metres.
const STANDS_WITHIN_M: f64 = 0.35;

/// What the check of the volleyball court measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VolleyReport {
    /// How often the ball was touched by anyone while the player played.
    pub touches: u32,
    /// How often the player served or touched it.
    pub by_player: u32,
    /// How many points were won.
    pub points: u32,
    /// How many frames the session took.
    pub frames: u32,
}

fn watch(session: &Session) -> VolleyWatch {
    session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<VolleyWatch>())
        .copied()
        .unwrap_or_default()
}

/// Starts a session in the middle of a court, and looks that neither the
/// player's car nor the crates and balls beside it lie within its lines.
fn starts_on_a_court(physics: Box<dyn PhysicsPort>) -> Result<(), String> {
    let coast = Coast::new()?;
    let court = PlacedCourt {
        name: "the Test Beach".to_owned(),
        middle: coast.start,
        facing_rad: std::f64::consts::FRAC_PI_2,
    };
    let mut session = Session::start(physics, coast, |config| {
        config.courts = vec![court];
        let _ = config.rules.set("traffic.parked_share", 0.0);
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("the car being parked", 2.0)?;
    let world = session.simulation.server().ok_or("no server")?.world();
    let put_out: Vec<Geodetic> = world
        .iter::<Appearance>()
        .filter(|(_, look)| match look {
            // Crates and balls, and not the net or the ball of the game.
            Appearance::Primitive { size, .. } => (0.4..0.7).contains(&size.y),
            Appearance::Figure { kind, .. } => *kind == StandIn::Car,
            _ => false,
        })
        .filter_map(|(entity, _)| world.get::<Transform>(entity))
        .map(|at| Geodetic::from_ecef(at.translation))
        .collect();
    let places = session.around(&put_out);
    expect(!places.is_empty(), || "no car was parked".to_owned())?;
    let inside = places
        .iter()
        .find(|(east_m, north_m)| east_m.abs() < 8.0 && north_m.abs() < 4.0);
    expect(inside.is_none(), || {
        format!("something stands on the court at {inside:?}")
    })
}

/// Lays a court beside the start of a session and walks the player to it.
fn beside_a_court(physics: Box<dyn PhysicsPort>, rules: &[(&str, f64)]) -> Result<Session, String> {
    let coast = Coast::new()?;
    let court = PlacedCourt {
        name: "the Test Beach".to_owned(),
        middle: coast.place(COURT_M.0, COURT_M.1),
        facing_rad: std::f64::consts::FRAC_PI_2,
    };
    let mut session = Session::start(physics, coast, |config| {
        config.courts = vec![court];
        for (name, value) in rules {
            let _ = config.rules.set(name, *value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    walk_to(
        &mut session,
        "walking to the court",
        WALKS_UP_TO_M,
        0.6,
        40.0,
    )?;
    session.run("standing on the court", 0.5)?;
    Ok(session)
}

/// Plays for a while: goes to where the ball will come down, and presses
/// for it when it is near.
fn play(session: &mut Session) -> Result<(), String> {
    let mut pressed_for = u32::MAX;
    for _ in 0..(PLAYS_S * super::RATE_HZ) as u32 {
        let Some(at) = session.step()? else {
            continue;
        };
        let seen = watch(session);
        // The court runs east, so across it to the right is south.
        let (east, north) = if seen.player_may_touch {
            (
                COURT_M.0 + seen.ball_comes_to.0 - at.east_m,
                COURT_M.1 - seen.ball_comes_to.1 - at.north_m,
            )
        } else {
            (WALKS_UP_TO_M.0 - at.east_m, WALKS_UP_TO_M.1 - at.north_m)
        };
        let away_m = east.hypot(north);
        let press = seen.player_may_touch
            && away_m < PRESSES_WITHIN_M
            && seen.ball_up_m < PRESSES_UNDER_M
            && pressed_for != seen.touches + seen.points * 1_000;
        if press {
            pressed_for = seen.touches + seen.points * 1_000;
        }
        session.set(|input| {
            input.forward = if away_m > STANDS_WITHIN_M { 1.0 } else { 0.0 };
            input.sprint = away_m > 2.0;
            input.heading_rad = east.atan2(north) as f32;
            input.push_presses += u32::from(press);
        });
    }
    session.set(|input| {
        input.forward = 0.0;
        input.sprint = false;
    });
    Ok(())
}

/// Plays volleyball on the adapters `physics` makes and reports how it
/// went, or says what went wrong.
pub fn check_volley(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<VolleyReport, String> {
    starts_on_a_court(physics())?;
    let mut session = beside_a_court(physics(), &[])?;
    let prompt = session.status().prompt;
    expect(prompt.contains("volleyball at the Test Beach"), || {
        format!("nothing is offered beside the court: {prompt:?}")
    })?;
    let before = watch(&session);
    expect(before.in_use == 1 && before.joined == 0, || {
        format!("the court is not in use by its locals: {before:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.run("joining the game", 0.2)?;
    let joined = watch(&session);
    let prompt = session.status().prompt;
    expect(joined.joined == 1 && prompt.starts_with("You "), || {
        format!("the player is not in the game: {joined:?}, told {prompt:?}")
    })?;

    play(&mut session)?;
    let seen = watch(&session);
    let report = VolleyReport {
        touches: seen.touches - joined.touches,
        by_player: seen.by_players - joined.by_players,
        points: seen.points - joined.points,
        frames: session.frames,
    };
    expect(report.by_player >= 3, || {
        format!("the player hardly played the ball: {report:?}")
    })?;
    expect(report.points >= 3 && report.touches > report.points, || {
        format!("there was no game to speak of: {report:?}")
    })?;

    // Out again, and a local takes the place.
    session.set(|input| input.use_presses += 1);
    session.run("leaving the game", 0.2)?;
    let left = watch(&session);
    expect(left.joined == 0 && left.in_use == 1, || {
        format!("the player is still in the game: {left:?}")
    })?;
    // Whoever wanders off has left as well.
    walk_to(&mut session, "walking back", WALKS_UP_TO_M, 0.6, 20.0)?;
    session.set(|input| input.use_presses += 1);
    session.run("joining again", 0.2)?;
    expect(watch(&session).joined == 1, || {
        "the player could not join a second time".to_owned()
    })?;
    walk_to(&mut session, "wandering off", (30.0, -5.0), 1.0, 40.0)?;
    let left = watch(&session);
    expect(left.joined == 0, || {
        format!("a player who wandered off is still in the game: {left:?}")
    })?;

    // Nobody plays by night, nor where the rules say there is no game.
    for rules in [[("time.fixed_hour", 23.0)], [("volleyball.enabled", 0.0)]] {
        let empty = beside_a_court(physics(), &rules)?;
        let seen = watch(&empty);
        let prompt = empty.status().prompt;
        expect(seen.in_use == 0 && !prompt.contains("volleyball"), || {
            format!("there is a game with {rules:?}: {seen:?}, told {prompt:?}")
        })?;
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_player_joins_a_game_of_volleyball_and_plays_the_ball() {
        let report = check_volley(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.by_player >= 3, "{report:?}");
    }
}
