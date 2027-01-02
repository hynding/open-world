//! The headless check of music on the street.
//!
//! Somebody plays outside the made-up shop. People who walk by stop to
//! listen, some leave a coin, and they go on their way. The player gives a
//! coin too. Then someone else's turn comes, and at night there is nobody.

use super::strike::resource;
use super::town::{choice_for, choose};
use super::traversal::walk_to;
use super::{Coast, FOOTPATH_NORTH_M, SHOP_EAST_M, SHOP_NORTH_M, Session, expect, lock};
use crate::play::StreetWatch;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;

/// The longest it may take until somebody plays, in seconds.
const SET_OUT_WITHIN_S: u32 = 10;
/// The longest it may take until someone from the street has listened and
/// left a coin, and until it is night, in seconds.
const LISTENS_WITHIN_S: u32 = 600;
const TURNS_WITHIN_S: u32 = 300;
/// How far from its middle the shop's door may be from whoever plays, in
/// metres.
const BY_SHOP_M: f64 = 12.0;

/// What the check of music on the street measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BuskerReport {
    /// The most who listened at once.
    pub listened: usize,
    /// How long it took until one of them left a coin, in seconds.
    pub first_coin_s: f64,
    /// What the player gave, in cents.
    pub gave_cents: i64,
    /// How many turns at playing began while the day went by faster.
    pub turns: u32,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// Where whoever plays stands, in metres east and north of the start.
fn player_of_guitar(session: &Session) -> Option<(f64, f64)> {
    let shared = lock(&session.shared);
    let local = session.frame.to_local(shared.guitars.first()?.to_ecef());
    Some((local.x, -local.z))
}

/// Listens on the made-up street with the adapter `physics` makes and reports
/// what it heard of, or says what went wrong.
pub fn check_buskers(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<BuskerReport, String> {
    use PlayerActivity::OnFoot;
    let start = |hour: f64, speed: f64| {
        let mut coast = Coast::with_town()?;
        coast.footpath_north_m = Some(FOOTPATH_NORTH_M);
        Session::start(physics(), coast, |config| {
            for (rule, value) in [
                ("traffic.density", 0.0),
                ("traffic.parked_share", 0.0),
                ("street.busker_share", 1.0),
                ("street.busker_weather", 0.0),
                ("street.listener_share", 1.0),
                ("street.tip_share", 1.0),
                ("time.fixed_hour", hour),
                ("time.speed", speed),
            ] {
                let _ = config.rules.set(rule, value);
            }
        })
    };
    let mut session = start(14.0, 1.0)?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    let mut found = None;
    for _ in 0..SET_OUT_WITHIN_S {
        session.run("the street being set out", 1.0)?;
        found = player_of_guitar(&session);
        if found.is_some() {
            break;
        }
    }
    let (east_m, north_m) = found.ok_or_else(|| {
        let watch = resource::<StreetWatch>(&session);
        format!("nobody plays outside the shop: {watch:?}")
    })?;
    expect(
        (east_m - SHOP_EAST_M).hypot(north_m - SHOP_NORTH_M) < BY_SHOP_M,
        || format!("they play at {east_m:.1}, {north_m:.1}, away from the shop"),
    )?;
    let mut listened = 0;
    let mut first_coin_s = None;
    for second in 0..LISTENS_WITHIN_S {
        session.run("people stopping to listen", 1.0)?;
        let watch: StreetWatch = resource(&session);
        listened = listened.max(watch.listening);
        if watch.left_cents > 0 {
            first_coin_s = Some(f64::from(second + 1));
            break;
        }
    }
    let first_coin_s =
        first_coin_s.ok_or_else(|| format!("no coin was left; {listened} listened"))?;

    // The player walks up and gives one too.
    let before = session.status().money_cents;
    walk_to(
        &mut session,
        "walking up",
        (east_m, north_m - 1.9),
        0.9,
        60.0,
    )?;
    session.set(|input| input.use_presses += 1);
    session.run("a word with whoever plays", 0.3)?;
    let status = session.status();
    let line = choice_for(&status, "for the music")?;
    choose(&mut session, line)?;
    let gave_cents = before - session.status().money_cents;
    let given = resource::<StreetWatch>(&session).given_cents;
    expect(gave_cents == 100 && given == gave_cents, || {
        format!("the player gave {gave_cents} cents, and {given} were noted")
    })?;
    expect(player_of_guitar(&session).is_some(), || {
        "whoever played stopped for a coin".to_owned()
    })?;
    let mut frames = session.frames;

    // The day goes by at four minutes a second, from far enough off that nobody
    // is seen to appear.
    let mut later = start(-1.0, 240.0)?;
    later.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    walk_to(&mut later, "walking off", (-45.0, 5.0), 3.0, 60.0)?;
    let mut turns = 0;
    let mut quiet = false;
    for _ in 0..TURNS_WITHIN_S {
        later.run("the day going by", 1.0)?;
        let watch: StreetWatch = resource(&later);
        turns = watch.begun;
        quiet = turns >= 2 && watch.ended == turns && watch.playing == 0;
        if quiet {
            break;
        }
    }
    expect(quiet, || {
        format!("turns do not end: {:?}", resource::<StreetWatch>(&later))
    })?;
    expect(player_of_guitar(&later).is_none(), || {
        "someone is still drawn with a guitar".to_owned()
    })?;
    frames += later.frames;
    Ok(BuskerReport {
        listened,
        first_coin_s,
        gave_cents,
        turns,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn people_stop_for_music_on_the_street_and_leave_a_coin() {
        let report = check_buskers(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.listened >= 1 && report.turns >= 2, "{report:?}");
    }
}
