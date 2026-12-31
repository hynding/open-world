//! The headless check of what friends do for each other besides missions.
//!
//! Ada hands Bo money and a thing. Then she takes orders from a shop: there are more of them for
//! two, Bo brings one of them, and both are paid for it. At last the police look for her while
//! she sits in Bo's car: he is told to pull over, is sought as well for driving on, and the
//! officer who comes when he stops is after her.

use super::sharing::{ADA, BO, Two};
use super::town::choice_for;
use super::{Coast, HOUSE_HALF_DEPTH_M, SHOP_EAST_M, SHOP_NORTH_M, STREET_NORTH_M, expect};
use crate::play::{LawWatch, RoundWatch, Seek};
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity::{Driving, Passenger};
use ow_session::Police;

/// How near a friend a player goes to hand them something, in metres.
const HANDS_WITHIN_M: f64 = 1.2;
/// The door of the shop, in metres north of the start, and how far inside the two stand.
const DOOR_NORTH_M: f64 = SHOP_NORTH_M - HOUSE_HALF_DEPTH_M;
const STANDS_IN_M: f64 = 1.0;
/// Where the car for the getaway stands, in metres east and north of the middle of the made-up
/// roads, and where it is from where the two start. There is room to drive in a circle: nothing
/// stands at the kerb.
const CAR_AT_M: (f64, f64) = (-64.0, 55.0);
const CAR_FROM_START_M: (f64, f64) = (3.5, 7.0);
/// The longest the police may take, in seconds.
const POLICE_S: f64 = 150.0;

/// What the check of friends who share measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FriendsShareReport {
    /// How many orders the two were given at once.
    pub orders: usize,
    /// What Ada and Bo were paid for the one that he brought, in cents.
    pub shares_cents: [i64; 2],
    /// How long Bo drove on before he was sought as well, in seconds.
    pub fled_s: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// Has two friends share what they have and what they get into on the adapter `physics` makes.
/// Reports how it went, or says what went wrong.
pub fn check_friends_share(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<FriendsShareReport, String> {
    let first = hand_things_over(physics())?;
    let (orders, shares_cents, second) = bring_orders(physics())?;
    let (fled_s, third) = get_away(physics())?;
    Ok(FriendsShareReport {
        orders,
        shares_cents,
        fled_s,
        frames: first + second + third,
    })
}

fn watch<T: Clone + Default + Send + Sync + 'static>(two: &Two) -> T {
    let world = two.table.server.world();
    world.resource::<T>().cloned().unwrap_or_default()
}

fn hand_things_over(physics: Box<dyn PhysicsPort>) -> Result<u32, String> {
    let mut two = Two::friends(&Coast::new()?, physics, |config| {
        let _ = config.rules.set("economy.starting_money", 50.0);
        let _ = config.rules.set("economy.starter_gear", 0.0);
        let _ = config.rules.set("handling.enabled", 0.0);
        config.carries = vec![("water".to_owned(), 2)];
    })?;
    let out = (8.0, -9.0);
    two.walk(BO, out, 0.8)?;
    let to = two.at(BO);
    two.walk(ADA, to, HANDS_WITHIN_M)?;
    two.uses(ADA, "Press E to hand Bo something")?;
    two.says(ADA, "$20")?;
    let money = [ADA, BO].map(|seat| two.status(seat).money_cents);
    expect(money == [3_000, 7_000], || {
        format!("$20 changed hands and the two have {money:?} cents")
    })?;
    two.says(ADA, "$100")?;
    let told = two.status(ADA).panel;
    expect(
        told.iter().any(|line| line.contains("not have that")),
        || format!("Ada handed over what she does not have: {told:?}"),
    )?;
    two.says(ADA, "Bottle of water")?;
    two.says(ADA, "Leave")?;
    two.until("Bo being told", BO, 3.0, |told| {
        told.prompt.contains("Ada hands you this: Bottle of water")
    })?;
    // He has three now, and hands one back.
    two.uses(BO, "Press E to hand Ada something")?;
    let his = two.status(BO).panel;
    choice_for(&two.status(BO), "Bottle of water, 3 of them")
        .map_err(|_| format!("Bo has {his:?}"))?;
    Ok(two.table.frames)
}

fn bring_orders(physics: Box<dyn PhysicsPort>) -> Result<(usize, [i64; 2], u32), String> {
    let mut coast = Coast::with_town()?;
    coast.homes = true;
    let start = coast.place(SHOP_EAST_M, DOOR_NORTH_M + STANDS_IN_M);
    let mut two = Two::friends(&coast, physics, |config| {
        config.start = start;
        for (rule, value) in [
            ("time.fixed_hour", 12.0),
            ("traffic.density", 0.0),
            ("traffic.parked_share", 0.0),
            ("economy.starter_gear", 0.0),
            ("dog.present", 0.0),
            ("handling.enabled", 0.0),
            ("daily.shopping", 0.0),
            ("rounds.least_m", 10.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    // One takes the orders, and the other goes ahead.
    two.press(ADA);
    two.choose(ADA, 9);
    two.choose(ADA, 9);
    two.says(ADA, "Take orders")?;
    let orders = watch::<RoundWatch>(&two).doors.len();
    expect(orders >= 3, || format!("there are {orders} orders for two"))?;
    two.says(ADA, "Leave")?;
    let had = [ADA, BO].map(|seat| two.status(seat).money_cents);
    let door = watch::<RoundWatch>(&two).doors.first().copied();
    let at = two
        .table
        .frame
        .to_local(door.ok_or("there is no door")?.to_ecef());
    let (east_m, north_m) = (at.x, -at.z);
    for (to, within_m) in [
        ((SHOP_EAST_M, DOOR_NORTH_M - 3.0), 0.4),
        ((SHOP_EAST_M, STREET_NORTH_M), 0.6),
        ((east_m, STREET_NORTH_M), 0.6),
        ((east_m, north_m - 1.6), 0.6),
    ] {
        two.walk(BO, to, within_m)?;
    }
    two.until("somebody coming out for Bo", BO, 5.0, |told| {
        told.prompt.starts_with("Press E to hand ")
    })?;
    two.press(BO);
    let shares = [ADA, BO].map(|seat| two.status(seat).money_cents - had[seat]);
    expect(
        shares[0] >= 250 && (0..=1).contains(&(shares[1] - shares[0])),
        || format!("the two were paid {shares:?} cents for an order"),
    )?;
    let told = two.status(ADA).prompt;
    expect(told.starts_with("Bo brought an order."), || {
        format!("Ada is told {told:?}")
    })?;
    let left = watch::<RoundWatch>(&two).doors.len();
    expect(left + 1 == orders, || {
        format!("{left} of {orders} orders are left")
    })?;
    Ok((orders, shares, two.table.frames))
}

fn get_away(physics: Box<dyn PhysicsPort>) -> Result<(f64, u32), String> {
    let coast = Coast::with_crossroads()?;
    let start = coast.place(
        CAR_AT_M.0 - CAR_FROM_START_M.0,
        CAR_AT_M.1 - CAR_FROM_START_M.1,
    );
    let mut two = Two::friends(&coast, physics, |config| {
        config.start = start;
        for (rule, value) in [
            ("emergency.calls_an_hour", 0.0),
            ("emergency.comes_from_m", 100.0),
            ("emergency.out_of_sight_m", 60.0),
            ("time.fixed_hour", 15.0),
            ("traffic.density", 0.0),
            ("traffic.parked_share", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    two.walk(BO, CAR_AT_M, 2.3)?;
    two.press(BO);
    two.doing("Bo getting into the car", BO, 3.0, Driving)?;
    two.walk(ADA, CAR_AT_M, 2.3)?;
    two.uses(ADA, "Press E to ride with Bo")?;
    two.doing("Ada getting in", ADA, 3.0, Passenger)?;
    // The law looks for whoever came first, who is Ada.
    two.table.server.world_mut().insert_resource(Seek);
    two.until("the police looking for Ada", ADA, 4.0, |told| {
        told.police != Police::Calm
    })?;
    expect(two.status(BO).police == Police::Calm, || {
        "the police look for Bo before he has done anything".to_owned()
    })?;
    two.run(1.0);
    let sent: LawWatch = watch(&two);
    expect(sent.cars_sent == 1, || {
        format!("no police car comes for somebody in a car: {sent:?}")
    })?;
    // Round and round, slowly enough to stay on the made-up roads.
    two.set(BO, |input| {
        input.forward = 0.35;
        input.right = 1.0;
    });
    two.until("Bo being told to pull over", BO, POLICE_S, |told| {
        told.prompt.starts_with("Police! Pull over and stop.")
    })?;
    let sought_s = two.until("Bo being sought as well", BO, POLICE_S, |told| {
        told.police != Police::Calm
    })?;
    two.set(BO, |input| {
        input.forward = 0.0;
        input.right = 0.0;
        input.jump = true;
    });
    // They go round so slowly that the officer may have reached her by now.
    if watch::<LawWatch>(&two).stopped == 0 {
        two.until("an officer stopping Ada", ADA, POLICE_S, |told| {
            told.prompt.starts_with("An officer stopped you")
        })?;
    }
    two.run(0.5);
    let done: LawWatch = watch(&two);
    expect(done.stopped == 1 && done.lost == 0, || {
        format!("Ada was not stopped, or more than once: {done:?}")
    })?;
    Ok((sought_s, two.table.frames))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn friends_hand_each_other_things() {
        hand_things_over(Box::new(NullPhysics::new())).unwrap();
    }

    #[test]
    fn two_friends_bring_more_orders_and_are_both_paid() {
        bring_orders(Box::new(NullPhysics::new())).unwrap();
    }

    #[test]
    fn whoever_drives_a_friend_from_the_police_is_sought_too() {
        get_away(Box::new(NullPhysics::new())).unwrap();
    }
}
