//! The headless check of a rescue, a race, a game and a quarrel with two friends.
//!
//! Both stand on a roof and call for a rescue crew: one fire engine comes, and its ladder stays
//! up until both are down. Ada runs a race through the streets, and Bo is told how she did. On
//! a soccer field and a football field Bo is put on her side. Somebody comes at her, and he
//! talks them down. She puts her handcuffs on somebody, and they are hers still in the world
//! that is kept.

use super::ladder_rescue::{HIGH_M, NORTH_M, RULES, UP_M, with_flats};
use super::lasting::game;
use super::sharing::{ADA, BO, Two};
use super::sport::{COURT_M, FOOTBALL_M};
use super::story_shops_together::{set_rules, spot, watch};
use super::street_race::{KEEPS_RIGHT_M, is_sunday, street};
use super::{Coast, RATE_HZ, TOWER_HALF_M, expect, lock};
use crate::play::server::CalmWatch;
use crate::play::{
    ConflictWatch, EquipmentWatch, FarRescueWatch, Lasting, SportWatch, StreetRaceWatch,
    StrikeWatch,
};
use ow_built::PavedKind;
use ow_geo::Geodetic;
use ow_port_physics::PhysicsPort;
use ow_session::{KeptPlayer, PlayerActivity, SaveGame};

/// The longest a crew may take for two who stand on one roof, in seconds.
const BOTH_DOWN_WITHIN_S: f64 = 300.0;
/// How near the line and the turn of a race a runner comes, in metres.
const AT_LINE_M: f64 = 1.5;
/// How long and wide a soccer field is, in metres.
const FIELD_M: (f64, f64) = (48.0, 32.0);
/// The longest somebody is gone after, in seconds, and the longest a friend takes to get to them.
const CHASES_S: f64 = 90.0;
/// From how near somebody is struck and taken hold of, in metres.
const STRIKES_FROM_M: f64 = 1.3;
const GRIPS_FROM_M: f64 = 1.0;
/// How many frames there are between two tries to take hold of somebody: longer than a press
/// takes to the server.
const GRIPS_EVERY: u32 = 40;
/// Where the two go to join a game, in metres east and north of the start.
const JOINS_AT_M: (f64, f64) = (-14.0, -5.0);
/// The token Ada says hello with.
const ADAS_TOKEN: u64 = 31;

/// What the check of a rescue, a race, a game and a quarrel with two friends measured.
#[derive(Debug, Clone, PartialEq)]
pub struct RescuesTogetherReport {
    /// How long it took to have both down from a roof, in seconds. Nothing on an engine where
    /// nothing of a building is solid.
    pub both_down_s: Option<f64>,
    /// What Bo was told of Ada's race.
    pub told_of_race: String,
    /// How many people were talked down for a friend.
    pub calmed: u32,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// How high a player's own screen has them over the start, in metres.
fn up_m(two: &Two, seat: usize) -> Option<f64> {
    let place = lock(&two.table.seats[seat].shared).followed?;
    Some(two.table.frame.to_local(place.to_ecef()).y)
}

fn call_from_a_roof(physics: Box<dyn PhysicsPort>) -> Result<(Option<f64>, u32), String> {
    if !physics.capabilities().collisions {
        return Ok((None, 0));
    }
    let coast = with_flats()?;
    let roof = coast.place(0.0, NORTH_M - TOWER_HALF_M * 0.5);
    let mut two = Two::friends(&coast, physics, |config| {
        config.start = roof;
        config.aloft_m = Some(f64::from(HIGH_M) + 1.0);
        set_rules(config, RULES);
    })?;
    two.run(3.0);
    let stand = [ADA, BO].map(|seat| up_m(&two, seat).unwrap_or(0.0));
    expect(stand.iter().all(|high_m| *high_m > UP_M), || {
        format!("the two stand so high up: {stand:?} m")
    })?;
    for seat in [ADA, BO] {
        two.set(seat, |input| input.phone_presses += 1);
        two.says(seat, "Call for a rescue crew")?;
    }
    // What either was told and how high up, at every change.
    let (mut told, frame) = (Vec::new(), two.table.frame);
    let waited = two
        .table
        .until("both being fetched", BOTH_DOWN_WITHIN_S, |table| {
            for (seat, held) in table.seats.iter().enumerate() {
                let shared = lock(&held.shared);
                let words = (shared.status.as_ref()).map_or("", |status| status.prompt.as_str());
                let last = told.iter().rev().find(|(of, _, _)| *of == seat);
                if last.is_none_or(|(_, _, before): &(_, _, String)| before != words) {
                    let up_m = shared.followed.map(|at| frame.to_local(at.to_ecef()).y);
                    told.push((seat, up_m.unwrap_or(f64::NAN).round(), words.to_owned()));
                }
            }
            let watch = table.server.world().resource::<FarRescueWatch>();
            watch.is_some_and(|watch| watch.players_fetched == 2)
        });
    let seen = watch::<FarRescueWatch>(&two);
    let waited_s = waited.map_err(|error| format!("{error}: {seen:?}, told {told:?}"))?;
    expect(seen.sent == 1 && seen.last_kind == 5, || {
        format!("one fire engine was enough for both: {seen:?}")
    })?;
    two.run(2.0);
    for (seat, stood_m) in [ADA, BO].into_iter().zip(stand) {
        let now_m = up_m(&two, seat).unwrap_or(f64::NAN);
        let does = two.status(seat).activity;
        expect(
            does == PlayerActivity::OnFoot && stood_m - now_m > UP_M,
            || format!("player {seat} stood {stood_m:.1} m up, is {now_m:.1} m up and {does:?}"),
        )?;
    }
    Ok((Some(waited_s), two.table.frames))
}

fn runs_a_race(physics: Box<dyn PhysicsPort>) -> Result<(String, u32), String> {
    let (coast, course) = street()?;
    let mut two = Two::friends(&coast, physics, |config| is_sunday(config, course))?;
    two.run(5.0);
    let race = watch::<StreetRaceWatch>(&two);
    let (Some(line), Some(turn)) = (race.line, race.turn) else {
        return Err(format!("there is no race: {race:?}"));
    };
    let (line, turn) = (spot(&two, line), spot(&two, turn));
    two.walk(ADA, line, AT_LINE_M)?;
    two.until("the race being offered", ADA, 10.0, |told| {
        told.prompt.contains("run the street race")
    })?;
    two.press(ADA);
    // On the right of the street out and on its other side back.
    two.walk(ADA, (turn.0 + KEEPS_RIGHT_M, turn.1), AT_LINE_M)?;
    two.walk(ADA, (turn.0 - KEEPS_RIGHT_M, turn.1), AT_LINE_M)?;
    let home = (line.0 - KEEPS_RIGHT_M, line.1 - 6.0);
    two.walk(ADA, home, AT_LINE_M)?;
    two.until("Bo being told of her race", BO, 5.0, |told| {
        told.prompt.starts_with("Ada is home from the race, ")
    })?;
    Ok((two.status(BO).prompt, two.table.frames))
}

fn play_on_one_side(
    physics: Box<dyn PhysicsPort>,
    (kind, size_m, name): (PavedKind, (f64, f64), &str),
) -> Result<u32, String> {
    let mut coast = Coast::new()?;
    coast.grounds.push((kind, COURT_M, size_m));
    let mut two = Two::friends(&coast, physics, |config| {
        set_rules(
            config,
            &[("soccer.in_use_share", 1.0), ("football.in_use_share", 1.0)],
        );
    })?;
    two.run(1.0);
    for seat in [ADA, BO] {
        two.walk(seat, JOINS_AT_M, 1.0)?;
        two.until("a place in the game", seat, 10.0, |told| {
            told.prompt.contains(&format!("play {name}"))
        })?;
        two.press(seat);
    }
    let seen = watch::<SportWatch>(&two);
    expect(matches!(seen.sides, (2, 0) | (0, 2)), || {
        format!("two friends at {name} are on these sides: {:?}", seen.sides)
    })?;
    // One of them leaves, and the other plays on.
    two.press(BO);
    let seen = watch::<SportWatch>(&two);
    expect(matches!(seen.sides, (1, 0) | (0, 1)), || {
        format!("once Bo has left {name}: {:?}", seen.sides)
    })?;
    Ok(two.table.frames)
}

/// Has a player go after whoever is nearest of some people until something is so. `near` is
/// what they do once they are as near as `within_m`, on each frame.
fn goes_after(
    two: &mut Two,
    (seat, within_m): (usize, f64),
    those: impl Fn(&Two) -> Vec<Geodetic>,
    near: impl Fn(&mut ow_session::PlayerInput, u32),
    is_done: impl Fn(&Two) -> bool,
) -> Result<(), String> {
    for frame in 0..(CHASES_S * RATE_HZ) as u32 {
        if is_done(two) {
            two.set(seat, |input| {
                input.forward = 0.0;
                input.sprint = false;
            });
            return Ok(());
        }
        let here = two.at(seat);
        let ways = those(two).into_iter().map(|at| {
            let to = spot(two, at);
            (to.0 - here.0, to.1 - here.1)
        });
        let nearest = ways
            .filter(|(east_m, north_m)| {
                here.1 + north_m < super::SHOP_NORTH_M - super::HOUSE_HALF_DEPTH_M - 1.0
                    && east_m.is_finite()
            })
            .min_by(|a, b| a.0.hypot(a.1).total_cmp(&b.0.hypot(b.1)));
        if let Some((east_m, north_m)) = nearest {
            let far_m = east_m.hypot(north_m);
            two.set(seat, |input| {
                input.heading_rad = east_m.atan2(north_m) as f32;
                input.pitch_rad = 0.0;
                input.forward = if far_m > within_m * 0.8 { 1.0 } else { 0.05 };
                input.sprint = far_m > within_m * 2.0;
                input.guard = false;
                if far_m < within_m * 1.2 {
                    near(input, frame);
                }
            });
        }
        two.table.step();
    }
    Err(format!(
        "player {seat} went after somebody for {CHASES_S} s: {:?}, {:?}",
        two.status(seat).prompt,
        watch::<CalmWatch>(two)
    ))
}

fn hold_somebody_back(physics: Box<dyn PhysicsPort>) -> Result<(u32, u32), String> {
    let coast = Coast::with_town()?;
    let ada = KeptPlayer {
        token: ADAS_TOKEN,
        latitude_rad: coast.start.latitude_rad,
        longitude_rad: coast.start.longitude_rad,
        health: 1.0,
        belongings: vec![("handcuffs".to_owned(), 1)],
        ..KeptPlayer::default()
    };
    let save = SaveGame {
        latitude_rad: coast.start.latitude_rad,
        longitude_rad: coast.start.longitude_rad,
        health: 1.0,
        players: vec![ada],
        ..SaveGame::default()
    };
    let mut two = Two::friends(&coast, physics, |config| {
        config.lasting = Lasting::ForAll;
        config.load = Some(save);
        set_rules(
            config,
            &[
                ("time.fixed_hour", 12.0),
                ("strike.stands_ground_above", -1.0),
                ("strike.cools_after_s", 60.0),
                ("strike.floors_at", 50.0),
                ("calm.hears_share", 2.0),
                ("law.enabled", 0.0),
                ("traffic.density", 0.0),
            ],
        );
    })?;
    two.run(3.0);
    let standing = |two: &Two| watch::<ConflictWatch>(two).standing;
    // Somebody comes at Ada, and Bo has a word with them.
    goes_after(
        &mut two,
        (ADA, STRIKES_FROM_M),
        standing,
        |input, frame| input.strike_presses += u32::from(frame % 36 == 0),
        |two| watch::<StrikeWatch>(two).fighting > 0,
    )?;
    goes_after(
        &mut two,
        (BO, STRIKES_FROM_M),
        |two| watch::<CalmWatch>(two).angry,
        |_, _| {},
        |two| {
            let prompt = two.status(BO).prompt;
            prompt.contains("Press E to talk ") && prompt.ends_with(" down")
        },
    )?;
    two.press(BO);
    let seen = watch::<CalmWatch>(&two);
    expect(seen.calmed == 1 && seen.angry.is_empty(), || {
        format!("nobody was talked down for Ada: {seen:?}")
    })?;
    // Ada takes hold of somebody and puts her handcuffs on them.
    goes_after(
        &mut two,
        (ADA, GRIPS_FROM_M),
        standing,
        |input, frame| {
            input.guard = true;
            // Another press that is still on its way would push them over.
            input.push_presses += u32::from(frame % GRIPS_EVERY == 0);
        },
        |two| watch::<EquipmentWatch>(two).taken_hold > 0,
    )?;
    two.until("handcuffs being offered", ADA, 6.0, |told| {
        told.prompt.contains("to put handcuffs on")
    })?;
    two.press(ADA);
    two.set(ADA, |input| input.guard = false);
    let seen = watch::<CalmWatch>(&two);
    expect(seen.in_cuffs.len() == 1, || {
        format!("nobody is in handcuffs: {seen:?}, {:?}", two.status(ADA))
    })?;
    // The world that is kept has them with her, for whoever wears them is not in it.
    let before = game(&two.table)?.encode();
    two.table.until("the world being kept", 90.0, |table| {
        game(table).is_ok_and(|game| game.encode() != before)
    })?;
    let still = watch::<CalmWatch>(&two).in_cuffs.len();
    let kept = game(&two.table)?;
    let hers = (kept.players.iter()).find(|player| player.token == ADAS_TOKEN);
    let hers = hers.ok_or("Ada is not kept")?.belongings.clone();
    expect(hers.contains(&("handcuffs".to_owned(), 1)), || {
        format!("{still} are in handcuffs, and Ada is kept with {hers:?}")
    })?;
    Ok((seen.calmed, two.table.frames))
}

/// Has two friends share a rescue, a race, a game and a quarrel on the adapter `physics` makes,
/// and reports how it went or says what went wrong.
pub fn check_rescues_together(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<RescuesTogetherReport, String> {
    let (both_down_s, fetched) = call_from_a_roof(physics())?;
    let (told_of_race, ran) = runs_a_race(physics())?;
    let soccer = play_on_one_side(physics(), (PavedKind::Soccer, FIELD_M, "soccer"))?;
    let football = play_on_one_side(physics(), (PavedKind::Football, FOOTBALL_M, "football"))?;
    let (calmed, held) = hold_somebody_back(physics())?;
    Ok(RescuesTogetherReport {
        both_down_s,
        told_of_race,
        calmed,
        frames: fetched + ran + soccer + football + held,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    fn null() -> Box<dyn PhysicsPort> {
        Box::new(NullPhysics::new())
    }

    #[test]
    fn whoever_stands_on_a_roof_of_nothing_solid_is_not_fetched() {
        assert_eq!(call_from_a_roof(null()).unwrap().0, None);
    }

    #[test]
    fn a_friend_hears_of_a_race() {
        let (told, _) = runs_a_race(null()).unwrap();
        assert!(told.contains(" in "), "{told:?}");
    }

    #[test]
    fn friends_play_on_one_side() {
        play_on_one_side(null(), (PavedKind::Soccer, FIELD_M, "soccer")).unwrap();
        play_on_one_side(null(), (PavedKind::Football, FOOTBALL_M, "football")).unwrap();
    }

    #[test]
    fn a_friend_calms_somebody_and_handcuffs_are_kept() {
        hold_somebody_back(null()).unwrap();
    }
}
