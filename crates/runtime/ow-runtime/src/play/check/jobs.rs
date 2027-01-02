//! The headless check of everyday jobs in a shop, and of owning one.
//!
//! The player takes orders from a shop to people's houses, where somebody comes out for each,
//! and serves customers behind the counter until the keeper knows them and asks less of them.
//! Then they buy the shop, wait while it sells, empty its till, and order goods. The game is
//! kept with orders in hand, and carried on from: the shop is still theirs, and so are the
//! orders. They sell it in the end.

use super::strike::resource;
use super::town::{choice_for, choose};
use super::traversal::walk_to;
use super::{
    Coast, HOUSE_HALF_DEPTH_M, SHOP_EAST_M, SHOP_NORTH_M, STREET_NORTH_M, Session, expect,
};
use crate::play::{CompanyWatch, RoundWatch, TillWatch};
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity::OnFoot;
use ow_session::{PlayerStatus, SaveGame};
use ow_sound::NoiseKind;

/// The door of the shop, in metres north of the start, and how far inside the player stands to
/// be served.
const DOOR_NORTH_M: f64 = SHOP_NORTH_M - HOUSE_HALF_DEPTH_M;
const STANDS_IN_M: f64 = 1.0;
/// What the player starts with, in dollars.
const MONEY: f64 = 6_000.0;
/// How long a way between two doors may take, in seconds.
const WAY_S: f64 = 90.0;
/// How long a stint behind the counter may take, in seconds.
const STINT_S: f64 = 150.0;
/// How many seconds of the world pass in one of play where the shop sells.
const FAST_CLOCK: f64 = 1_800.0;

/// What the check of everyday jobs measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JobsReport {
    /// How many orders were brought to a door.
    pub orders: usize,
    /// What they paid, in cents.
    pub orders_cents: i64,
    /// What serving customers paid, in cents.
    pub served_cents: i64,
    /// What a bottle of water cost before and after the keeper knew the player, in cents.
    pub water_cents: (i64, i64),
    /// What was in the till of the shop they bought, in cents.
    pub till_cents: i64,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// Starts a session at the counter of the shop.
fn at_the_counter(
    physics: Box<dyn PhysicsPort>,
    load: Option<SaveGame>,
    rules: &[(&str, f64)],
) -> Result<Session, String> {
    let mut coast = Coast::with_town()?;
    coast.homes = true;
    let start = coast.place(SHOP_EAST_M, DOOR_NORTH_M + STANDS_IN_M);
    let mut session = Session::start(physics, coast, |config| {
        config.start = start;
        config.load = load;
        for (rule, value) in [
            ("traffic.density", 0.0),
            ("traffic.parked_share", 0.0),
            ("economy.starting_money", MONEY),
            ("economy.starter_gear", 0.0),
            ("dog.present", 0.0),
            // Loose things lie before the shop, and what can be done with them is told first.
            ("handling.enabled", 0.0),
            // Every bottle costs the same, whatever the day's offer is.
            ("economy.offer_share", 0.0),
            // Others who look round the shop would stand in the way.
            ("daily.shopping", 0.0),
            // The made-up houses are near.
            ("rounds.least_m", 10.0),
        ]
        .iter()
        .chain(rules)
        {
            let _ = config.rules.set(rule, *value);
        }
    })?;
    session.until("standing in the shop", 20.0, |m| m.activity == OnFoot)?;
    session.run("the town settling", 2.0)?;
    Ok(session)
}

/// Asks to be served, and turns to what else there is to ask about.
fn asks(session: &mut Session) -> Result<PlayerStatus, String> {
    session.set(|input| input.use_presses += 1);
    session.run("asking to be served", 0.3)?;
    choose(session, 9)?;
    let asked = choose(session, 9)?;
    choice_for(&asked, "Serve customers")?;
    Ok(asked)
}

/// Buys a bottle of water at the counter. Returns what it cost, in cents.
fn buys_water(session: &mut Session) -> Result<i64, String> {
    session.set(|input| input.use_presses += 1);
    session.run("asking to be served", 0.3)?;
    let before = session.status();
    let after = choose(session, choice_for(&before, "Bottle of water")?)?;
    choose(session, 0)?;
    Ok(before.money_cents - after.money_cents)
}

/// Takes the orders of a round to their doors. Returns how many there were and what they paid,
/// in cents.
fn brings_orders(session: &mut Session) -> Result<(usize, i64), String> {
    let asked = asks(session)?;
    let sent = choose(session, choice_for(&asked, "Take orders")?)?;
    choice_for(&sent, "Give the orders back")?;
    choose(session, 0)?;
    let had_cents = session.status().money_cents;
    let orders = resource::<RoundWatch>(session).doors.len();
    expect(orders >= 2, || {
        format!("{orders} orders were given: {sent:?}")
    })?;
    // Out by the door of the shop, and along the street.
    let out = (SHOP_EAST_M, DOOR_NORTH_M - 3.0);
    walk_to(session, "walking out of the shop", out, 0.4, 15.0)?;
    session.run("standing before the shop", 0.3)?;
    let told = session.status().scenario_text;
    expect(told.starts_with("Order for "), || {
        format!("the way to the first door is not told: {told:?}")
    })?;
    for left in (0..orders).rev() {
        let door = resource::<RoundWatch>(session)
            .doors
            .first()
            .copied()
            .ok_or("no door is left")?;
        let at = session.frame.to_local(door.to_ecef());
        let (east_m, north_m) = (at.x, -at.z);
        // The houses stand in rows with their doors to the south: along the middle of the street,
        // since cars and fences stand in the front yards.
        let street_m = STREET_NORTH_M;
        for (what, to) in [
            ("walking to the street", None),
            ("walking along it", Some((east_m, street_m))),
            ("walking up to the door", Some((east_m, north_m - 1.6))),
        ] {
            let to = to.unwrap_or((SHOP_EAST_M, STREET_NORTH_M));
            walk_to(session, what, to, 0.6, WAY_S)?;
        }
        session.run("whoever ordered it standing there", 0.5)?;
        let waiting = resource::<RoundWatch>(session).waiting;
        let prompt = session.status().prompt;
        expect(
            waiting >= 1 && prompt.starts_with("Press E to hand "),
            || format!("nobody came out for their order: {waiting} {prompt:?}"),
        )?;
        session.set(|input| input.use_presses += 1);
        session.run("handing the order over", 0.3)?;
        let said = session.status().prompt;
        let rings = super::sound::said(session, NoiseKind::DoorBell);
        expect(rings >= 1, || "nobody rang at the door".to_owned())?;
        expect(said.contains("Here is $"), || {
            format!("whoever took the order said {said:?}")
        })?;
        let doors = resource::<RoundWatch>(session).doors.len();
        expect(doors == left, || {
            format!("{doors} orders are left and not {left}")
        })?;
        // Back to the street, clear of the walls.
        walk_to(
            session,
            "walking back to the street",
            (east_m, street_m),
            0.6,
            WAY_S,
        )?;
    }
    session.run("them going in", 8.0)?;
    let along = resource::<CompanyWatch>(session).along;
    expect(along.is_empty(), || {
        format!("somebody still waits for an order: {along:?}")
    })?;
    Ok((orders, session.status().money_cents - had_cents))
}

/// Serves customers until none come any more. Returns what that paid, in cents.
fn serves(session: &mut Session) -> Result<i64, String> {
    let asked = asks(session)?;
    let had_cents = asked.money_cents;
    choose(session, choice_for(&asked, "Serve customers")?)?;
    let mut waited_s = 0.0;
    loop {
        let status = session.status();
        expect(waited_s < STINT_S, || {
            format!("the stint never ended: {status:?}")
        })?;
        let is_over = status.panel.iter().any(|line| line.contains("Take orders"));
        if is_over {
            break;
        }
        let wanted = resource::<TillWatch>(session).wanted;
        let is_asked = status
            .panel
            .get(1)
            .is_some_and(|line| line.contains("please"));
        match wanted.first().filter(|_| is_asked) {
            Some(thing) => {
                let shelf = status.panel.iter().skip(2);
                let line = shelf
                    .filter_map(|line| line.split_once(' '))
                    .find(|(_, name)| name == thing)
                    .and_then(|(number, _)| number.parse().ok())
                    .ok_or_else(|| format!("{thing} is not in reach: {status:?}"))?;
                choose(session, line)?;
                waited_s += 0.2;
            }
            None => {
                session.run("waiting for a customer", 0.25)?;
                waited_s += 0.25;
            }
        }
    }
    let status = session.status();
    expect(status.panel[1].contains("Well done"), || {
        format!("the keeper was not pleased: {status:?}")
    })?;
    choose(session, 0)?;
    Ok(status.money_cents - had_cents)
}

/// Does everyday jobs on the adapter `physics` makes, owns a shop, and reports what came of
/// it, or says what went wrong.
pub fn check_jobs(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<JobsReport, String> {
    let mut frames = 0;
    let mut round = at_the_counter(physics(), None, &[("time.fixed_hour", 12.0)])?;
    let (orders, orders_cents) = brings_orders(&mut round)?;
    expect(orders_cents >= 500 * orders as i64, || {
        format!("{orders} orders paid {orders_cents} cents")
    })?;
    frames += round.frames;
    drop(round);

    let mut counter = at_the_counter(
        physics(),
        None,
        &[
            ("time.fixed_hour", 12.0),
            ("economy.price_moves", 0.0),
            ("till.customers", 3.0),
        ],
    )?;
    let before_cents = buys_water(&mut counter)?;
    let served_cents = serves(&mut counter)?;
    let after_cents = buys_water(&mut counter)?;
    expect(served_cents >= 3 * 150, || {
        format!("serving paid {served_cents} cents")
    })?;
    expect(after_cents < before_cents, || {
        format!("water costs a regular {after_cents} cents and anybody {before_cents}")
    })?;
    counter.run("the last one going out", 6.0)?;
    let inside = resource::<TillWatch>(&counter).inside;
    expect(inside == 0, || format!("{inside} customers stay"))?;
    frames += counter.frames;
    drop(counter);

    // A shop of their own.
    let mut own = at_the_counter(physics(), None, &[("time.speed", FAST_CLOCK)])?;
    let asked = asks(&mut own)?;
    let bought = choose(&mut own, choice_for(&asked, "Buy the shop")?)?;
    expect(
        bought.money_cents < asked.money_cents && bought.panel[0].contains("your shop"),
        || format!("the shop was not bought: {bought:?}"),
    )?;
    own.run("the shop selling", 4.0)?;
    let before = own.status();
    let emptied = choose(&mut own, choice_for(&before, "Empty the till")?)?;
    let till_cents = emptied.money_cents - before.money_cents;
    expect(till_cents > 0, || {
        format!("the till was empty: {before:?} {emptied:?}")
    })?;
    let ordered = choose(&mut own, choice_for(&emptied, "Order goods")?)?;
    expect(ordered.panel[1].contains("shelves are full"), || {
        format!("no goods came: {ordered:?}")
    })?;
    choose(&mut own, choice_for(&ordered, "Take orders")?)?;
    choose(&mut own, 0)?;
    own.run("the game being saved", 2.0)?;
    let doors = resource::<RoundWatch>(&own).doors;
    let save = own
        .simulation
        .server()
        .and_then(|server| server.world().resource::<SaveGame>())
        .cloned()
        .ok_or("the session keeps no save")?;
    frames += own.frames;
    drop(own);
    let kept = SaveGame::decode(&save.encode()).map_err(|error| error.to_string())?;
    expect(
        kept.work.shops.len() == 1 && kept.work.round.is_some(),
        || {
            format!(
                "the save does not hold the shop and the orders: {:?}",
                kept.work
            )
        },
    )?;

    let mut later = at_the_counter(physics(), Some(kept), &[("economy.keep_hours", 0.0)])?;
    let still = resource::<RoundWatch>(&later).doors;
    expect(still.len() == doors.len() && !still.is_empty(), || {
        format!("{} orders were kept as {}", doors.len(), still.len())
    })?;
    let asked = asks(&mut later)?;
    let sold = choose(&mut later, choice_for(&asked, "Sell the shop")?)?;
    expect(
        sold.money_cents > asked.money_cents && choice_for(&sold, "Buy the shop").is_ok(),
        || format!("the shop was not sold: {sold:?}"),
    )?;
    let back = choose(&mut later, choice_for(&sold, "Give the orders back")?)?;
    choice_for(&back, "Take orders")?;
    expect(resource::<RoundWatch>(&later).doors.is_empty(), || {
        "orders are left after they were given back".to_owned()
    })?;
    Ok(JobsReport {
        orders,
        orders_cents,
        served_cents,
        water_cents: (before_cents, after_cents),
        till_cents,
        frames: frames + later.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_player_does_everyday_jobs_and_owns_a_shop_on_the_null_engine() {
        let report = check_jobs(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.orders >= 2, "{report:?}");
    }
}
