//! The headless checks of burning cars, broken bridges, sewers and yoga with two players.
//!
//! Two friends sit in one car when it loses fuel and burns: both are told, both come to harm,
//! and the one beside the wheel is told again when whoever drove has got out. A friend who
//! comes after the first to where a crew has hung its tape is asked to leave as well. Two go
//! down with a bridge in one car, and whoever joins later finds the bridge down. Two break up
//! what blocks a sewer and share what the city pays. Two join in the yoga on mats of their own,
//! and one goes on when the other has left the game. Two on a motorcycle that is ridden into the
//! sea both come off it.

use super::drains::{CLEARS_FROM_M, Spot, covers};
use super::exercise::LAWN_M;
use super::sharing::{ADA, BO, Two};
use super::together::Table;
use super::{BRIDGE_MIDDLE_M, BRIDGE_UP_M, Coast, coast_height_m, expect, lock};
use crate::play::{
    BlockSewer, BreakBridge, BridgeWatch, BurnCar, CordonWatch, DrainWatch, ExerciseWatch,
    PlayConfig,
};
use ow_built::{PavedKind, Pipe, RoadKind};
use ow_geo::Geodetic;
use ow_math::wrap_angle;
use ow_null::LinkQuality;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity::{Driving, Exercising, InSewer, OnFoot, Passenger, Riding};
use ow_weather::WeatherKind;
use std::any::Any;

/// Where the parked car is, in metres east and north of the start.
const CAR_M: (f64, f64) = (3.5, 7.0);
/// The same of the motorcycle.
const BIKE_M: (f64, f64) = (-5.5, 2.0);
/// The line that the motorcycle is ridden to the sea by, in metres east of the start: to its left,
/// where no car is parked.
const TO_SEA_EAST_M: f64 = -16.0;
/// How long the two in a car are given to be told of its fire, in seconds: a little more than
/// the time after which they are told again.
const TOLD_IN_S: f64 = 16.0;
/// How long a crew is given to come and to hang up its tape, in seconds.
const TAPED_IN_S: f64 = 150.0;
/// How far north of the car a friend waits, in metres: outside the tape.
const WAITS_OFF_M: f64 = 24.0;
/// How far ahead whoever drives to the bridge looks, in metres.
const AHEAD_M: f64 = 12.0;
/// What the city pays for a sewer that runs again, in cents.
const PAYS_CENTS: i64 = 12_000;

/// What the check of the newest features with two players measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NewestTogetherReport {
    /// The health that the fire left whoever drove and whoever sat beside them, as a share of
    /// all of it.
    pub health_left: [f64; 2],
    /// How far the two went down with the bridge, in metres. `None` on an adapter without
    /// solid meshes, where there is no deck.
    pub rode_down_m: Option<f64>,
    /// What each was paid for the sewer, in cents.
    pub paid_cents: [i64; 2],
    /// How many frames the sessions took.
    pub frames: u32,
}

/// Two friends who play over a line like this from then on, or over a good one.
fn friends(
    coast: &Coast,
    physics: Box<dyn PhysicsPort>,
    line: Option<LinkQuality>,
    adjust: impl FnOnce(&mut PlayConfig),
) -> Result<Two, String> {
    let two = Two::friends(coast, physics, adjust)?;
    if let Some(line) = line {
        two.table.hub.set_quality(line);
    }
    Ok(two)
}

fn watch<T: Any + Send + Sync + Clone + Default>(two: &Two) -> T {
    let watch = two.table.server.world().resource::<T>();
    watch.cloned().unwrap_or_default()
}

fn ask<T: Any + Send + Sync>(two: &mut Two, what: T) {
    two.table.server.world_mut().insert_resource(what);
}

/// A place, in metres east and north of the start.
fn spot(two: &Two, at: Geodetic) -> Spot {
    let at = two.table.frame.to_local(at.to_ecef());
    (at.x, -at.z)
}

fn set_rules(config: &mut PlayConfig, rules: &[(&str, f64)]) {
    for (rule, value) in rules {
        let _ = config.rules.set(rule, *value);
    }
}

/// Runs until each of these players has been told something with these words.
fn are_told(two: &mut Two, seats: &[usize], words: &str, seconds: f64) -> Result<(), String> {
    let mut left = seats.to_vec();
    let done = two.table.until(words, seconds, |table| {
        left.retain(|seat| {
            let shared = lock(&table.seats[*seat].shared);
            let told = shared.status.as_ref();
            !told.is_some_and(|told| told.prompt.contains(words))
        });
        left.is_empty()
    });
    done.map(|_| ())
        .map_err(|error| format!("{error} for the players {left:?}"))
}

/// Has Ada get into the parked car and Bo sit down beside her.
fn both_get_in(two: &mut Two) -> Result<(), String> {
    two.walk(ADA, CAR_M, 2.3)?;
    two.press(ADA);
    two.doing("Ada getting into the car", ADA, 3.0, Driving)?;
    two.walk(BO, CAR_M, 2.3)?;
    two.uses(BO, "Press E to ride with Ada")?;
    two.doing("Bo getting in", BO, 3.0, Passenger)?;
    Ok(())
}

/// Has Ada keep to a line that runs north or south, by the sign of the second number, so many
/// metres east of the start, until something is so of the table and of where she is.
fn steers(
    two: &mut Two,
    what: &str,
    (east_m, way): (f64, f64),
    done: impl Fn(&Table, Spot) -> bool,
) -> Result<(), String> {
    let mut from: Option<Spot> = None;
    two.table
        .until(what, 60.0, |table| {
            let Some(own) = table.seats[ADA].own(&table.frame) else {
                return false;
            };
            let was = *from.get_or_insert(own);
            let (east, north) = (own.0 - was.0, own.1 - was.1);
            if east.hypot(north) > 0.5 {
                let wanted_rad = (east_m - own.0).atan2(AHEAD_M * way);
                let off_rad = wrap_angle(wanted_rad - east.atan2(north));
                let right = (off_rad * 1.5).clamp(-1.0, 1.0);
                lock(&table.seats[ADA].shared).input.right = right as f32;
                from = Some(own);
            }
            done(table, own)
        })
        .map(|_| ())
        .map_err(|error| format!("{error}: she is at {from:?}"))
}

/// Two on a motorcycle that is ridden into the sea.
fn off_a_motorcycle(
    physics: Box<dyn PhysicsPort>,
    line: Option<LinkQuality>,
) -> Result<u32, String> {
    let mut two = friends(&Coast::new()?, physics, line, |config| {
        set_rules(config, &[("traffic.density", 0.0)]);
    })?;
    two.walk(ADA, BIKE_M, 1.5)?;
    two.press(ADA);
    two.doing("Ada getting on the motorcycle", ADA, 3.0, Riding)?;
    two.walk(BO, BIKE_M, 1.8)?;
    two.uses(BO, "Press E to ride with Ada")?;
    two.doing("Bo getting on behind her", BO, 3.0, Passenger)?;
    two.set(ADA, |input| input.forward = 1.0);
    steers(
        &mut two,
        "riding into the sea",
        (TO_SEA_EAST_M, -1.0),
        |table, _| table.seats[ADA].activity() != Some(Riding),
    )?;
    two.set(ADA, |input| (input.forward, input.right) = (0.0, 0.0));
    two.run(1.5);
    let (left, apart_m) = (two.status(BO).activity, two.apart_m());
    expect(left != Passenger && (0.5..8.0).contains(&apart_m), || {
        format!("whoever sat behind is {left:?}, {apart_m:.1} m from who was thrown off")
    })?;
    Ok(two.table.frames)
}

/// The rules under which nothing burns by itself and a car burns fast.
const BURNS: [(&str, f64); 9] = [
    ("car_fire.a_day", 0.0),
    ("car_fire.lights_a_minute", 0.0),
    ("car_fire.smokes_s", 4.0),
    ("car_fire.grows_s", 10.0),
    ("gas.enabled", 0.0),
    ("breakdown.enabled", 0.0),
    ("traffic.parked_share", 0.0),
    ("traffic.density", 0.0),
    ("time.fixed_hour", 14.0),
];

/// Two in a car that burns.
fn in_a_burning_car(
    physics: Box<dyn PhysicsPort>,
    line: Option<LinkQuality>,
) -> Result<([f64; 2], u32), String> {
    let mut two = friends(&Coast::new()?, physics, line, |config| {
        set_rules(config, &BURNS);
        set_rules(
            config,
            &[("brigade.enabled", 0.0), ("car_fire.runs_out_s", 200.0)],
        );
    })?;
    both_get_in(&mut two)?;
    ask(&mut two, BurnCar::OpenTank);
    are_told(&mut two, &[ADA, BO], "losing fuel", TOLD_IN_S)?;
    ask(&mut two, BurnCar::Own);
    are_told(&mut two, &[ADA, BO], "on fire", TOLD_IN_S)?;
    two.until("the flames hurting Ada", ADA, 20.0, |told| {
        told.health < 0.9
    })?;
    two.press(ADA);
    two.doing("Ada getting out of the flames", ADA, 3.0, OnFoot)?;
    two.walk(ADA, (CAR_M.0, CAR_M.1 + WAITS_OFF_M), 2.0)?;
    are_told(&mut two, &[BO], "on fire", TOLD_IN_S)?;
    let health_left = [ADA, BO].map(|seat| f64::from(two.status(seat).health));
    expect(
        health_left[1] < health_left[0] && health_left[1] > 0.0,
        || format!("the one who stayed in the flames is as well as the other: {health_left:?}"),
    )?;
    two.press(BO);
    two.doing("Bo getting out of the flames", BO, 3.0, OnFoot)?;
    Ok((health_left, two.table.frames))
}

/// One after the other goes to where a crew has closed the street.
fn behind_the_tape(
    physics: Box<dyn PhysicsPort>,
    line: Option<LinkQuality>,
) -> Result<u32, String> {
    let mut two = friends(&Coast::with_crossroads()?, physics, line, |config| {
        set_rules(config, &BURNS);
        set_rules(
            config,
            &[
                ("emergency.calls_an_hour", 0.0),
                // The made-up roads are short.
                ("emergency.comes_from_m", 100.0),
                ("emergency.out_of_sight_m", 60.0),
                ("brigade.reported_within_m", 200.0),
                ("cordon.told_every_s", 60.0),
                ("weather.fixed", f64::from(WeatherKind::Clear.number())),
            ],
        );
    })?;
    let off = (CAR_M.0, CAR_M.1 - WAITS_OFF_M);
    two.walk(ADA, off, 1.5)?;
    two.walk(BO, (off.0 + 2.0, off.1), 1.5)?;
    ask(&mut two, BurnCar::Own);
    two.table
        .until("the street being closed", TAPED_IN_S, |table| {
            let watch = table.server.world().resource::<CordonWatch>();
            watch.is_some_and(|watch| watch.closed == 1)
        })?;
    let middle = watch::<CordonWatch>(&two).place.ok_or("no tape is up")?;
    let (east_m, north_m) = spot(&two, middle);
    let inside = (east_m, north_m - 6.0);
    for seat in [ADA, BO] {
        two.walk(seat, inside, 2.5)?;
        are_told(&mut two, &[seat], "Stay behind the tape", 1.0)
            .map_err(|error| format!("{error}: {:?}", two.status(seat).prompt))?;
    }
    Ok(two.table.frames)
}

/// Two in one car go down with a bridge, and somebody joins when it is down.
fn down_with_a_bridge(
    physics: Box<dyn PhysicsPort>,
    line: Option<LinkQuality>,
) -> Result<(Option<f64>, u32), String> {
    let can = physics.capabilities();
    let has_deck = can.triangle_meshes && can.collisions;
    let mut coast = Coast::new()?;
    coast.bridge = true;
    let (east_m, middle_m) = BRIDGE_MIDDLE_M;
    let at = Geodetic {
        height_m: coast_height_m(middle_m) + BRIDGE_UP_M,
        ..coast.place(east_m, middle_m)
    };
    let mut two = friends(&coast, physics, line, |config| {
        set_rules(config, &[("traffic.density", 0.0)]);
    })?;
    if has_deck {
        both_get_in(&mut two)?;
        two.set(ADA, |input| input.forward = 0.6);
        steers(
            &mut two,
            "driving up onto the bridge",
            (east_m, 1.0),
            |_, own| own.1 >= middle_m - 12.0,
        )?;
        two.set(ADA, |input| (input.forward, input.right) = (-1.0, 0.0));
        two.until("stopping on the bridge", ADA, 10.0, |told| {
            told.speed_m_s < 0.5
        })?;
        two.set(ADA, |input| (input.forward, input.jump) = (0.0, true));
        two.run(1.0);
    }
    let high_m = |two: &Two| -> Result<f64, String> {
        let shared = lock(&two.table.seats[BO].shared);
        Ok(shared.followed.ok_or("Bo is nowhere")?.height_m)
    };
    let (before_m, health) = (high_m(&two)?, two.status(BO).health);
    ask(&mut two, BreakBridge { at, within_m: 30.0 });
    two.table.until("the bridge falling", 12.0, |table| {
        let watch = table.server.world().resource::<BridgeWatch>();
        watch.is_some_and(|watch| watch.fallen > 0)
    })?;
    two.run(3.0);
    let mut rode_down_m = None;
    if has_deck {
        let down_m = before_m - high_m(&two)?;
        let (ada, bo) = (two.status(ADA), two.status(BO));
        expect(
            bo.activity == Passenger && (1.0..BRIDGE_UP_M + 0.5).contains(&down_m),
            || format!("Bo went {down_m:.2} m down with the bridge: {bo:?}"),
        )?;
        // The fall is as hard on whoever sits beside as on whoever drives.
        expect(
            bo.health <= health && (bo.health - ada.health).abs() < 0.05,
            || format!("the fall left {} and {}", ada.health, bo.health),
        )?;
        rode_down_m = Some(down_m);
    }
    two.table.sit_as("Cy", 33);
    two.table
        .until("Cy finding the bridge down", 30.0, |table| {
            let shared = lock(&table.seats[2].shared);
            shared.mods.bridges_down.len() == 1
        })?;
    Ok((rode_down_m, two.table.frames))
}

/// Two go down into a sewer and share what is paid for clearing it.
fn down_a_sewer(
    physics: Box<dyn PhysicsPort>,
    line: Option<LinkQuality>,
) -> Result<([i64; 2], u32), String> {
    let mut coast = Coast::with_town()?;
    (coast.is_rough, coast.rough_kind) = (true, RoadKind::Minor);
    let (covers, _) = covers(&coast)?;
    expect(
        covers.iter().any(|(cover, _)| cover.pipe == Pipe::Sewer),
        || "the street has no sewer".to_owned(),
    )?;
    let mut two = friends(&coast, physics, line, |config| {
        config.set_local_hour(12.0);
        set_rules(
            config,
            &[
                ("traffic.density", 0.0),
                ("traffic.parked_share", 0.0),
                ("conflict.enabled", 0.0),
                ("sewers.foul_share", 0.0),
                ("sewers.finds_share", 0.0),
            ],
        );
    })?;
    ask(&mut two, BlockSewer);
    two.run(1.0);
    let (over, down) = watch::<DrainWatch>(&two)
        .runs_over
        .ok_or("nothing is blocked")?;
    let (over, down) = (spot(&two, over), spot(&two, down));
    let share = CLEARS_FROM_M / (over.0 - down.0).hypot(over.1 - down.1);
    let by = (
        down.0 + (over.0 - down.0) * share,
        down.1 + (over.1 - down.1) * share,
    );
    for seat in [ADA, BO] {
        two.walk(seat, down, 0.3)?;
        two.uses(
            seat,
            "Press E to lift the cover and climb down into the sewer",
        )?;
        two.doing("climbing down", seat, 3.0, InSewer)?;
        two.run(6.0);
        two.walk(seat, by, 0.3)?;
    }
    let had = [ADA, BO].map(|seat| two.status(seat).money_cents);
    for seat in [ADA, BO, ADA, BO] {
        two.press(seat);
    }
    let cleared: DrainWatch = watch(&two);
    let has = [ADA, BO].map(|seat| two.status(seat).money_cents);
    let paid = [has[0] - had[0], has[1] - had[1]];
    expect(
        cleared.blocked == (1, 1) && paid == [PAYS_CENTS / 2; 2],
        || format!("{paid:?} cents paid: {cleared:?}"),
    )?;
    Ok((paid, two.table.frames))
}

/// Two join in the yoga.
fn on_the_lawn(physics: Box<dyn PhysicsPort>, line: Option<LinkQuality>) -> Result<u32, String> {
    let mut coast = Coast::new()?;
    coast.grounds.push((PavedKind::Mown, LAWN_M.0, LAWN_M.1));
    let mut two = friends(&coast, physics, line, |config| {
        set_rules(
            config,
            &[
                ("exercise.meets_share", 1.0),
                ("exercise.holds_s", 3.0),
                ("time.fixed_hour", 8.0),
            ],
        );
    })?;
    let free = |two: &Two| {
        let group = watch::<ExerciseWatch>(two).groups.first().copied();
        group.and_then(|(.., free)| free).ok_or("no mat is free")
    };
    for seat in [ADA, BO] {
        let mat = spot(&two, free(&two)?);
        two.walk(seat, mat, 0.4)?;
        two.uses(seat, "Press E to join in the yoga")?;
        two.doing("joining in", seat, 2.0, Exercising)?;
    }
    two.run(1.0);
    let (apart_m, joined) = (two.apart_m(), watch::<ExerciseWatch>(&two).joined.0);
    expect(joined == 2 && apart_m > 1.5, || {
        format!("{joined} joined in, {apart_m:.2} m apart")
    })?;
    two.table.leave(ADA);
    two.run(2.0);
    // Whoever is left has the first seat now.
    let left = two.status(ADA).activity;
    expect(left == Exercising, || {
        format!("whoever stayed on their mat is {left:?}")
    })?;
    Ok(two.table.frames)
}

/// Has two players meet with the newest features on the adapter `physics` makes, and reports
/// how it went or says what went wrong.
pub fn check_newest_together(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<NewestTogetherReport, String> {
    let (health_left, burnt) = in_a_burning_car(physics(), None)?;
    let taped = behind_the_tape(physics(), None)?;
    let (rode_down_m, fell) = down_with_a_bridge(physics(), None)?;
    let (paid_cents, cleared) = down_a_sewer(physics(), None)?;
    let thrown = off_a_motorcycle(physics(), None)?;
    let stretched = on_the_lawn(physics(), None)?;
    Ok(NewestTogetherReport {
        health_left,
        rode_down_m,
        paid_cents,
        frames: burnt + taped + fell + cleared + thrown + stretched,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    /// A line from far away that loses some of what is sent.
    const FAR_AWAY: LinkQuality = LinkQuality {
        delay_seconds: 0.15,
        jitter_seconds: 0.03,
        loss: 0.05,
        sends_again: true,
        ..LinkQuality::PERFECT
    };

    fn null() -> Box<dyn PhysicsPort> {
        Box::new(NullPhysics::new())
    }

    #[test]
    fn both_in_a_burning_car_are_told() {
        for line in [None, Some(FAR_AWAY)] {
            in_a_burning_car(null(), line).unwrap();
        }
    }

    #[test]
    fn each_is_asked_to_stay_behind_the_tape() {
        for line in [None, Some(FAR_AWAY)] {
            behind_the_tape(null(), line).unwrap();
        }
    }

    #[test]
    fn whoever_joins_later_finds_the_bridge_down() {
        for line in [None, Some(FAR_AWAY)] {
            down_with_a_bridge(null(), line).unwrap();
        }
    }

    #[test]
    fn two_share_what_is_paid_for_a_sewer() {
        for line in [None, Some(FAR_AWAY)] {
            down_a_sewer(null(), line).unwrap();
        }
    }

    #[test]
    fn whoever_sits_behind_comes_off_as_well() {
        for line in [None, Some(FAR_AWAY)] {
            off_a_motorcycle(null(), line).unwrap();
        }
    }

    #[test]
    fn two_do_yoga_on_mats_of_their_own() {
        for line in [None, Some(FAR_AWAY)] {
            on_the_lawn(null(), line).unwrap();
        }
    }
}
