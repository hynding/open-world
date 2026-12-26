//! The headless check of a film crew.
//!
//! By day a crew sets up by the made-up footpath and people watch. The player steps
//! into the scene, stays to its end and is paid for it, once a day; one who walks out
//! of it is not. On another day nothing is there.

use super::medics::count;
use super::strike::resource;
use super::traversal::walk_to;
use super::{BACK_PATH_NORTH_M, Coast, Session, expect};
use crate::play::StreetWatch;
use ow_geo::Geodetic;
use ow_port_physics::PhysicsPort;
use ow_session::{Appearance, PlayerActivity, StandIn};

/// The longest it may take until the crew is there, in seconds.
const UP_WITHIN_S: u32 = 10;
/// How long a take is in the check, in seconds, and what it pays, in dollars.
const TAKE_S: f64 = 4.0;
const PAYS_DOLLARS: f64 = 50.0;

/// Where the way from the start to the path behind is clear of the shop, in metres east.
const CLEAR_OF_SHOP_EAST_M: f64 = 25.0;

/// What the check of a film crew measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FilmReport {
    /// How many people watched when it began.
    pub watching: usize,
    /// What the player was paid, in cents.
    pub paid_cents: i64,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// Where the set is, in metres east and north of the start.
fn set_at(session: &Session) -> Option<(f64, f64)> {
    let server = session.simulation.server()?;
    let world = server.world();
    let places: Vec<Geodetic> = world
        .iter::<Appearance>()
        .filter(|(_, look)| {
            matches!(
                look,
                Appearance::Figure {
                    kind: StandIn::FilmSet,
                    ..
                }
            )
        })
        .filter_map(|(entity, _)| world.get::<ow_math::Transform>(entity))
        .map(|transform| Geodetic::from_ecef(transform.translation))
        .collect();
    session.around(&places).first().copied()
}

/// Goes to a film set with the adapter `physics` makes and reports what came of it, or
/// says what went wrong.
pub fn check_film(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<FilmReport, String> {
    let start = |days: f64| {
        let mut coast = Coast::with_town()?;
        coast.footpath_north_m = Some(BACK_PATH_NORTH_M);
        let mut session = Session::start(physics(), coast, |config| {
            for (rule, value) in [
                ("traffic.density", 0.0),
                ("traffic.parked_share", 0.0),
                ("street.buskers", 0.0),
                ("street.markets", 0.0),
                ("street.concerts", 0.0),
                ("street.film_weather", 0.0),
                ("street.market_shops_least", 1.0),
                ("street.film_days_a_week", days),
                ("street.film_take_s", TAKE_S),
                ("street.film_pays_dollars", PAYS_DOLLARS),
                ("time.fixed_hour", 11.0),
            ] {
                let _ = config.rules.set(rule, value);
            }
        })?;
        session.until("standing on the ground", 20.0, |m| {
            m.activity == PlayerActivity::OnFoot
        })?;
        Ok::<Session, String>(session)
    };
    let mut session = start(7.0)?;
    let mut watch = StreetWatch::default();
    for _ in 0..UP_WITHIN_S {
        session.run("the crew setting up", 1.0)?;
        watch = resource(&session);
        if watch.shoots > 0 {
            break;
        }
    }
    let watching = watch.watching;
    expect(
        watch.shoots == 1 && watching >= 3 && watch.concerts == 0,
        || format!("no film is shot: {watch:?}"),
    )?;
    let (east_m, north_m) = set_at(&session).ok_or("nothing of the crew is there")?;

    // Behind the shop first, then from beside the set to its middle, round the lamps and the camera.
    let ahead = (BACK_PATH_NORTH_M - north_m).signum();
    for (going, to) in [
        ("round the shop", (CLEAR_OF_SHOP_EAST_M, BACK_PATH_NORTH_M)),
        ("along the path", (east_m - 1.9, BACK_PATH_NORTH_M)),
        ("onto the set", (east_m - 1.9, north_m + ahead * 0.6)),
        ("before the wall", (east_m, north_m + ahead * 0.4)),
    ] {
        walk_to(&mut session, going, to, 0.8, 90.0)
            .map_err(|fault| format!("{fault}, and the set is at {east_m}, {north_m}"))?;
    }
    session.set(|input| input.forward = 0.0);
    let before = session.status().money_cents;
    session.run("standing on the set", 0.5)?;
    let prompt = session.status().prompt;
    expect(prompt.contains("be in the scene"), || {
        format!("nobody asks the player in: {prompt:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.run("the take", TAKE_S * 0.5)?;
    expect(session.status().money_cents == before, || {
        "paid before the take is over".to_owned()
    })?;
    session.run("the end of the take", TAKE_S * 0.5 + 0.5)?;
    let paid_cents = session.status().money_cents - before;
    watch = resource(&session);
    expect(
        paid_cents == (PAYS_DOLLARS * 100.0) as i64 && watch.extras == 1,
        || format!("the player was paid {paid_cents} cents: {watch:?}"),
    )?;
    // Not twice in a day.
    session.set(|input| input.use_presses += 1);
    session.run("asking again", TAKE_S + 1.0)?;
    expect(session.status().money_cents == before + paid_cents, || {
        "paid twice for one film".to_owned()
    })?;
    let mut frames = session.frames;

    let mut other_day = start(0.0)?;
    other_day.run("a day without a film", 3.0)?;
    expect(count(&other_day, StandIn::FilmSet) == 0, || {
        "a film is shot on another day".to_owned()
    })?;
    frames += other_day.frames;
    Ok(FilmReport {
        watching,
        paid_cents,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_player_is_paid_for_a_scene_on_the_null_engine() {
        let report = check_film(|| Box::new(NullPhysics::new())).unwrap();
        assert_eq!(report.paid_cents, 5_000, "{report:?}");
    }
}
