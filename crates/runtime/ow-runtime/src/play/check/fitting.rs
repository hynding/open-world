//! The headless check of a new cut of hair, and of trying clothes on in a shop.
//!
//! Of two players one sits down to have their hair cut. The other sees each cut as it is tried. Who leaves
//! without paying has their own hair again, and who pays keeps the new one, here and in their own
//! settings. In a clothes shop a top is tried on, and is off again once the player walks away; then
//! one is paid for and kept.

use super::halls::NORTH_M;
use super::sound::were_heard;
use super::together::{Table, press, table_on, walks};
use super::town::choice_for;
use super::{Coast, HOUSE_HALF_DEPTH_M, SHOP_EAST_M, SHOP_NORTH_M, expect, lock};
use crate::play::{HallWatch, PlayConfig};
use ow_built::Hall;
use ow_economy::ShopKind;
use ow_port_physics::PhysicsPort;
use ow_session::{Feature, Guise, PlayerActivity, PlayerStatus};
use ow_sound::NoiseKind;

/// How long a choice may take to be seen by somebody else, in seconds.
const SEEN_IN_S: f64 = 3.0;
/// Where the door of the shop is, and where in it one is served, north of the start in metres.
const DOOR_NORTH_M: f64 = SHOP_NORTH_M - HOUSE_HALF_DEPTH_M;
const COUNTER: (f64, f64) = (SHOP_EAST_M, DOOR_NORTH_M + 1.0);
/// What each has on them, in dollars.
const MONEY: f64 = 500.0;

/// What the check of trying things on measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FittingReport {
    /// What the cut cost, in cents.
    pub cut_cents: i64,
    /// What the top cost, in cents.
    pub top_cents: i64,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// How one player looks on the screen of another.
fn seen(table: &Table, player: usize, by: usize) -> Option<Guise> {
    let id = table.seats.get(player)?.client.status()?.follow?;
    let snapshot = table.seats.get(by)?.client.snapshot();
    let entity = snapshot.entities.iter().find(|entity| entity.id == id)?;
    entity.guise
}

fn status(table: &Table) -> PlayerStatus {
    table.seats[0].client.status().cloned().unwrap_or_default()
}

fn rules(config: &mut PlayConfig) {
    for (rule, value) in [
        ("traffic.density", 0.0),
        ("traffic.parked_share", 0.0),
        ("ecology.plants", 0.0),
        ("time.fixed_hour", 12.0),
        ("halls.seats_taken", 0.0),
        ("handling.enabled", 0.0),
        ("daily.shopping", 0.0),
        ("dog.present", 0.0),
        ("economy.starting_money", MONEY),
        ("economy.starter_gear", 0.0),
    ] {
        let _ = config.rules.set(rule, value);
    }
}

/// Presses the number of a line that says something. Returns what is open then.
fn choose(table: &mut Table, words: &str) -> Result<PlayerStatus, String> {
    let line = choice_for(&status(table), words)?;
    press_line(table, line)
}

fn press_line(table: &mut Table, line: u8) -> Result<PlayerStatus, String> {
    {
        let mut shared = lock(&table.seats[0].shared);
        shared.input.choice = line;
        shared.input.choice_presses += 1;
    }
    table.run(0.5);
    Ok(status(table))
}

/// Cuts hair and sells clothes on `physics` and reports how it went, or says what went wrong.
pub fn check_fitting(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<FittingReport, String> {
    let (cut_cents, in_salon) = has_hair_cut(physics())?;
    let (top_cents, in_shop) = tries_a_top(physics())?;
    Ok(FittingReport {
        cut_cents,
        top_cents,
        frames: in_salon + in_shop,
    })
}

/// Two players who begin at a place, in metres east and north of the start.
fn two_on(coast: &Coast, at: (f64, f64), physics: Box<dyn PhysicsPort>) -> Result<Table, String> {
    let mut table = table_on(coast, physics, |config| {
        config.start = coast.place(at.0, at.1);
        rules(config);
    })?;
    table.sit_as("Ada", 11);
    table.sit_as("Bo", 12);
    // Whoever works there is seen too.
    table.until("both standing in the world", 30.0, |table| {
        (0..2).all(|seat| {
            table.seats[seat].activity() == Some(PlayerActivity::OnFoot)
                && !table.seats[seat].others(&table.frame).is_empty()
        })
    })?;
    table.run(3.0);
    Ok(table)
}

fn has_hair_cut(physics: Box<dyn PhysicsPort>) -> Result<(i64, u32), String> {
    let mut coast = Coast::new()?;
    coast.hall_north_m = Some((NORTH_M, Hall::Salon));
    let mut table = two_on(&coast, (0.0, 0.0), physics)?;
    let watch = table.server.world().resource::<HallWatch>().cloned();
    let watch = watch.unwrap_or_default();
    let (_, door, desk) = *watch.near.first().ok_or("no salon is near")?;
    let place = |at: ow_geo::Geodetic| {
        let local = table.frame.to_local(at.to_ecef());
        (local.x, -local.z)
    };
    let (door, desk) = (place(door), place(desk.ok_or("it has no desk")?));
    for to in [(door.0, door.1 - 1.5), (door.0, door.1 + 1.0), desk] {
        walks(&mut table, 0, to)?;
    }
    let own = table.seats[0].client.own_look();
    press(&mut table, 0);
    table.run(0.5);
    let before_cents = status(&table).money_cents;
    choose(&mut table, "Have your hair cut")?;
    choose(&mut table, "Hair: ")?;
    let tried = own.with(
        Feature::Hair,
        (own.kind(Feature::Hair) + 1) % Feature::Hair.kinds(),
    );
    table.until("the cut being seen by the other", SEEN_IN_S, |table| {
        seen(table, 0, 1) == Some(tried)
    })?;
    expect(status(&table).money_cents == before_cents, || {
        "trying a cut cost something".to_owned()
    })?;
    choose(&mut table, "9 Back")?;
    table.until("their own hair being back", SEEN_IN_S, |table| {
        seen(table, 0, 1) == Some(own) && seen(table, 0, 0) == Some(own)
    })?;
    choose(&mut table, "Have your hair cut")?;
    choose(&mut table, "Hair: ")?;
    let paid = choose(&mut table, "Keep it")?;
    let cut_cents = before_cents - paid.money_cents;
    expect(cut_cents > 1_000, || {
        format!("the cut cost {cut_cents} cents: {:?}", paid.panel)
    })?;
    press_line(&mut table, 0)?;
    walks(&mut table, 0, (door.0, door.1 + 1.0))?;
    table.run(1.0);
    let kept = table.seats[0].client.settings().look;
    expect(
        seen(&table, 0, 1) == Some(tried)
            && kept == Some(tried)
            && status(&table).fitting.is_none(),
        || format!("the cut was not kept: {kept:?} for {tried:?}"),
    )?;
    let heard = [NoiseKind::Scissors, NoiseKind::HairDryer];
    were_heard(table.server.world(), &heard)?;
    Ok((cut_cents, table.frames))
}

fn tries_a_top(physics: Box<dyn PhysicsPort>) -> Result<(i64, u32), String> {
    let mut coast = Coast::with_town()?;
    coast.shop_kind = ShopKind::Clothing;
    let mut table = two_on(&coast, COUNTER, physics)?;
    let own = table.seats[0].client.own_look();
    // What else there is at the counter comes after what can be bought and sold.
    let opens = |table: &mut Table| -> Result<(), String> {
        press(table, 0);
        table.run(0.5);
        for _ in 0..3 {
            if choice_for(&status(table), "Try something on").is_ok() {
                break;
            }
            press_line(table, 9)?;
        }
        choose(table, "Try something on")?;
        choose(table, "Top colour: ")?;
        Ok(())
    };
    opens(&mut table)?;
    let color = (own.kind(Feature::TopColor) + 1) % Feature::TopColor.kinds();
    let tried = own.with(Feature::TopColor, color);
    table.until("the top being seen by the other", SEEN_IN_S, |table| {
        seen(table, 0, 1) == Some(tried)
    })?;
    // Away with it, without having paid.
    walks(&mut table, 0, (SHOP_EAST_M, DOOR_NORTH_M - 5.0))?;
    table.until("the top being off again", SEEN_IN_S, |table| {
        seen(table, 0, 1) == Some(own)
    })?;
    walks(&mut table, 0, COUNTER)?;
    let before_cents = status(&table).money_cents;
    opens(&mut table)?;
    let paid = choose(&mut table, "Keep it")?;
    let top_cents = before_cents - paid.money_cents;
    press_line(&mut table, 0)?;
    table.run(1.0);
    let kept = table.seats[0].client.settings().look;
    expect(
        top_cents > 1_000 && kept == Some(tried) && seen(&table, 0, 1) == Some(tried),
        || format!("the top was not kept for {top_cents} cents: {kept:?}"),
    )?;
    were_heard(table.server.world(), &[NoiseKind::TriesOn])?;
    Ok((top_cents, table.frames))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hair_is_cut_and_clothes_are_tried_on_for_all_to_see() {
        let report = check_fitting(|| Box::new(ow_null::NullPhysics::new())).unwrap();
        assert!(report.cut_cents > report.top_cents, "{report:?}");
    }
}
