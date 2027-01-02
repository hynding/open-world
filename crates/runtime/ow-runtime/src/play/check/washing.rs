//! The headless check of car washes and of the dirt they take off.
//!
//! One of two friends gets into a dirty car, drives it between the legs of a car wash, stops
//! under it and pays. Both see the dirt go, and the one who sits in it beside them is told too. Driven off over open ground it gets dirty again, and
//! the save of that world has the car as dirty as it was.

use super::sharing::befriend;
use super::sound::were_heard;
use super::together::{Table, press, table_on, walks};
use super::{Coast, expect, lock};
use crate::play::WashWatch;
use ow_port_physics::PhysicsPort;
use ow_session::{
    Appearance, CarFit, CarLook, PlayerActivity, PlayerStatus, SaveGame, SavedCar, StandIn,
};
use ow_sound::NoiseKind;
use ow_vehicles::dirt_of_paint;
use ow_weather::WeatherKind;

/// Where the car stands at first and where the arch is, in metres east and north of the start.
const CAR_M: (f64, f64) = (6.0, 20.0);
const ARCH_M: (f64, f64) = (6.0, 36.0);
/// How far beside the middle of the car the player gets in, in metres.
const BESIDE_M: f64 = 2.2;
/// How dirty it is at first, 0 to 1.
const DIRT: f32 = 0.9;
/// How near the middle of the arch the car is stopped, in metres.
const NEAR_M: f64 = 1.6;
/// How far it is driven afterwards, in metres.
const DRIVES_M: f64 = 40.0;
/// How many times sooner than in play a car gets dirty here, so that this takes no hour.
const SOONER: f64 = 300.0;
/// How long the two have to see what has changed, in seconds.
const SEEN_IN_S: f64 = 3.0;

/// What the check of car washes measured.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct WashReport {
    /// What the wash cost, in cents.
    pub cost_cents: i64,
    /// How long it took, in seconds.
    pub took_s: f64,
    /// How dirty the car was after the drive, 0 to 1.
    pub dirty_again: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

fn status(table: &Table) -> PlayerStatus {
    table.seats[0].client.status().cloned().unwrap_or_default()
}

/// How dirty the only car is for the player in a seat, 0 to 1.
fn seen_dirt(table: &Table, seat: usize) -> Option<f32> {
    let snapshot = table.seats.get(seat)?.client.snapshot();
    snapshot
        .entities
        .iter()
        .find_map(|entity| match entity.appearance {
            Appearance::Figure {
                kind: StandIn::Car,
                color,
                ..
            } => Some(dirt_of_paint(color[3])),
            _ => None,
        })
}

fn watch(table: &Table) -> WashWatch {
    let watch = table.server.world().resource::<WashWatch>();
    watch.cloned().unwrap_or_default()
}

/// Two players on the coast of a save.
fn two_on(physics: Box<dyn PhysicsPort>, save: SaveGame) -> Result<Table, String> {
    let mut coast = Coast::new()?;
    coast.wash_at_m = Some(ARCH_M);
    let mut table = table_on(&coast, physics, |config| {
        config.load = Some(save);
        for (rule, value) in [
            ("traffic.density", 0.0),
            ("traffic.parked_share", 0.0),
            ("ecology.plants", 0.0),
            ("dirt.road_m", 40_000.0 / SOONER),
            ("dirt.earth_m", 2_500.0 / SOONER),
            ("weather.fixed", f64::from(WeatherKind::Clear.number())),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    table.sit_as("Ada", 31);
    table.sit_as("Bo", 32);
    table.until("two players seeing each other", 30.0, |table| {
        table.everyone_sees(1)
    })?;
    table.until("both seeing the car", 20.0, |table| {
        (0..2).all(|seat| seen_dirt(table, seat).is_some())
    })?;
    befriend(&mut table)?;
    Ok(table)
}

/// Drives straight north until the car is there, and stops it.
fn drives_north(table: &mut Table, to_m: f64, fastest_m_s: f64) -> Result<(), String> {
    table.until("driving there", 40.0, |table| {
        let Some((_, north_m)) = table.seats[0].own(&table.frame) else {
            return false;
        };
        let speed = f64::from(status(table).speed_m_s);
        let wanted = (to_m - north_m).min(fastest_m_s);
        let mut shared = lock(&table.seats[0].shared);
        shared.input.forward = ((wanted - speed) * 0.5).clamp(-0.6, 0.6) as f32;
        // Standing there is braking there.
        to_m - north_m < 0.5
    })?;
    {
        let mut shared = lock(&table.seats[0].shared);
        (shared.input.forward, shared.input.jump) = (0.0, true);
    }
    table.until("standing there", 10.0, |table| {
        status(table).speed_m_s.abs() < 0.3
    })?;
    table.run(0.5);
    lock(&table.seats[0].shared).input.jump = false;
    Ok(())
}

/// Washes a car on `physics` and reports how it went, or says what went wrong.
pub fn check_car_wash(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<WashReport, String> {
    let coast = Coast::new()?;
    let car = coast.place(CAR_M.0, CAR_M.1);
    let save = SaveGame {
        latitude_rad: coast.start.latitude_rad,
        longitude_rad: coast.start.longitude_rad,
        health: 1.0,
        money_cents: 5_000,
        car: Some(SavedCar {
            latitude_rad: car.latitude_rad,
            longitude_rad: car.longitude_rad,
            height_m: None,
            heading_rad: 0.0,
            health: 1.0,
            look: Some(CarLook::as_made([0.62, 0.08, 0.07])),
            fit: CarFit {
                dirt: DIRT,
                ..CarFit::default()
            },
            boot: Vec::new(),
        }),
        ..SaveGame::default()
    };
    let mut table = two_on(physics(), save)?;
    table.run(1.0);
    let at_first = [seen_dirt(&table, 0), seen_dirt(&table, 1)];
    expect(
        at_first.iter().all(|seen| seen.is_some_and(|it| it > 0.7)),
        || format!("the dirt of a save is not seen: {at_first:?}"),
    )?;
    walks(&mut table, 0, (CAR_M.0 - BESIDE_M, CAR_M.1))?;
    press(&mut table, 0);
    table.run(0.3);
    if !status(&table).panel.is_empty() {
        picks(&mut table, 1);
    }
    table.until("getting in", 4.0, |table| {
        table.seats[0].activity() == Some(PlayerActivity::Driving)
    })?;
    walks(&mut table, 1, (CAR_M.0 + BESIDE_M, CAR_M.1))?;
    press(&mut table, 1);
    table.until("a friend getting in beside them", 4.0, |table| {
        table.seats[1].activity() == Some(PlayerActivity::Passenger)
    })?;
    drives_north(&mut table, ARCH_M.1, 3.0)?;
    let at = table.seats[0].own(&table.frame).unwrap_or_default();
    expect((at.1 - ARCH_M.1).abs() < NEAR_M, || {
        format!("the car did not get under the arch: {at:?}")
    })?;
    let before = status(&table);
    expect(before.prompt.contains("have the car washed"), || {
        format!(
            "no wash is offered: {:?} {:?}",
            before.prompt,
            watch(&table)
        )
    })?;
    picks(&mut table, 1);
    table.until("the wash beginning", 1.0, |table| watch(table).washing == 1)?;
    let took_s = table.until("the car being clean", 20.0, |table| {
        watch(table).washed == 1
    })?;
    were_heard(table.server.world(), &[NoiseKind::Washes])?;
    let cost_cents = before.money_cents - status(&table).money_cents;
    table.until("both seeing it clean", SEEN_IN_S, |table| {
        (0..2).all(|seat| seen_dirt(table, seat) == Some(0.0))
    })?;
    let told = table.seats[1].client.status().cloned().unwrap_or_default();
    expect(told.prompt.contains("clean"), || {
        format!("the friend in the car is told {:?}", told.prompt)
    })?;
    expect(
        cost_cents == watch(&table).paid_cents && cost_cents > 0,
        || format!("the wash cost {cost_cents} cents: {:?}", watch(&table)),
    )?;
    drives_north(&mut table, ARCH_M.1 + DRIVES_M, 9.0)?;
    let dirty_again = watch(&table).dirtiest;
    expect(dirty_again > 0.15, || {
        format!("the car is only {dirty_again:.3} dirty after the drive")
    })?;
    table.run(2.0);
    let kept = table.server.world().resource::<SaveGame>().cloned();
    let kept = kept.ok_or("the world has no save")?;
    let read = SaveGame::decode(&kept.encode()).map_err(|problem| problem.to_string())?;
    let dirt = read.car.map(|car| f64::from(car.fit.dirt));
    expect(
        dirt.is_some_and(|dirt| (dirt - dirty_again).abs() < 0.05),
        || format!("the save has a car {dirt:?} dirty, which is {dirty_again:.3}"),
    )?;
    Ok(WashReport {
        cost_cents,
        took_s,
        dirty_again,
        frames: table.frames,
    })
}

/// Presses a digit for the first player.
fn picks(table: &mut Table, line: u8) {
    {
        let mut shared = lock(&table.seats[0].shared);
        shared.input.choice = line;
        shared.input.choice_presses += 1;
    }
    table.run(0.3);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dirty_car_is_washed_for_all_to_see_and_gets_dirty_again() {
        let report = check_car_wash(|| Box::new(ow_null::NullPhysics::new())).unwrap();
        assert!(
            report.cost_cents == 900 && report.took_s < 9.0,
            "{report:?}"
        );
    }
}
