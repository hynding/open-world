//! The headless check of power, water and telephone that fail by quarter.
//!
//! On a server that keeps its world Ada stands in one quarter and Bo in the next. Lightning
//! takes the power of Ada's: hers is out and Bo's is on, both are sent which quarter it is,
//! and only Ada is told. She mends it with a wrench and is paid. Then the telephone fails and
//! a crew walks up and mends it. At last the water fails, and the server stops. Another goes
//! on with its world, and the water of that quarter, and of no other, is still gone.
//!
//! Then a player alone takes a pump apart with a wrench, which leaves their quarter dry, and
//! puts it together again, which brings the water back.

use super::equipment::from_bag;
use super::sound::{heard_in, were_heard};
use super::strike::resource;
use super::together::{Table, table_on};
use super::traversal::walk_to;
use super::{Coast, Session, expect, lock};
use crate::play::{FailSupply, Lasting, PlayConfig, SupplyWatch};
use ow_assembly::Cause;
use ow_built::{OutdoorKind, Supply};
use ow_geo::{Geodetic, Quarter};
use ow_math::hypot;
use ow_port_physics::PhysicsPort;
use ow_session::{KeptPlayer, PlayerActivity, SaveGame};
use ow_sound::NoiseKind;

/// The private numbers of the players' devices.
const ADA: u64 = 31;
const BO: u64 = 32;
/// Where what the quarter is supplied by stands, in metres east and north of the start.
/// The quarter ends a few metres east of it.
const YARD_M: (f64, f64) = (-6.0, 24.0);
const MAST_M: (f64, f64) = (-16.0, 24.0);
const PUMPS_M: (f64, f64) = (0.0, 30.0);
/// How far all round Bo it is the next quarter still, and how far away it is looked for, in
/// metres.
const WITHIN_M: f64 = 40.0;
const SOUGHT_M: f64 = 900.0;
/// How long a switch takes to bring back what fails by itself, and how long a crew works, in
/// seconds.
const RESET_S: f64 = 70.0;
const WORKS_S: f64 = 6.0;
/// How near to what they mend a crew kneels at most, in metres.
const KNEELS_WITHIN_M: f64 = 3.0;

/// What the check of the quarters measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QuartersReport {
    /// How far Bo stood from Ada, in metres.
    pub apart_m: f64,
    /// How long it took Ada to mend the power once she had begun, in seconds.
    pub by_hand_s: f64,
    /// How long the telephone was down before the crew had it mended, in seconds.
    pub by_crew_s: f64,
    /// What Ada was paid, in cents.
    pub paid_cents: i64,
}

/// Where on the land the next quarter is, so many metres east and north of the start.
fn next_quarter(coast: &Coast) -> Result<(f64, f64), String> {
    let own = Quarter::at(coast.start);
    let of = |east_m: f64, north_m: f64| Quarter::at(coast.place(east_m, north_m));
    let steps = (SOUGHT_M / WITHIN_M) as i32;
    let mut found: Option<(f64, (f64, f64))> = None;
    for north in 1..=steps {
        for east in -steps..=steps {
            let at = (f64::from(east) * WITHIN_M, f64::from(north) * WITHIN_M);
            let there = of(at.0, at.1);
            let is_well_inside = [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)]
                .iter()
                .all(|(x, y)| of(at.0 + x * WITHIN_M, at.1 + y * WITHIN_M) == there);
            let away_m = hypot(at.0, at.1);
            let is_nearer = found.is_none_or(|(m, _)| away_m < m);
            if there != own && is_well_inside && is_nearer {
                found = Some((away_m, at));
            }
        }
    }
    found
        .map(|(_, at)| at)
        .ok_or_else(|| "the coast lies in one quarter".to_owned())
}

fn supplied() -> Result<Coast, String> {
    let mut coast = Coast::new()?;
    coast.supplied_at_m = vec![
        (OutdoorKind::SwitchCabinets, YARD_M),
        (OutdoorKind::PhoneMast, MAST_M),
        (OutdoorKind::WaterValves, PUMPS_M),
    ];
    Ok(coast)
}

fn quiet(config: &mut PlayConfig) {
    for (rule, value) in [
        ("traffic.density", 0.0),
        ("traffic.parked_share", 0.0),
        ("utilities.fails_every_s", 0.0),
        ("utilities.reset_s", RESET_S),
        ("utilities.works_s", WORKS_S),
        ("signal.fails_every_s", 0.0),
    ] {
        let _ = config.rules.set(rule, value);
    }
}

fn kept_at(token: u64, place: Geodetic) -> KeptPlayer {
    KeptPlayer {
        token,
        latitude_rad: place.latitude_rad,
        longitude_rad: place.longitude_rad,
        health: 1.0,
        belongings: vec![("wrench".to_owned(), 1)],
        ..KeptPlayer::default()
    }
}

fn watch(table: &Table) -> SupplyWatch {
    let watch = table.server.world().resource::<SupplyWatch>().cloned();
    watch.unwrap_or_default()
}

fn fail(table: &mut Table, supply: Supply, cause: Cause) {
    let world = table.server.world_mut();
    world.insert_resource(FailSupply { supply, cause });
}

/// Whether the power is on where a player is, and what they are told.
fn told(table: &Table, seat: usize) -> (bool, String, i64) {
    let shared = lock(&table.seats[seat].shared);
    let status = shared.status.as_ref();
    status.map_or((true, String::new(), 0), |it| {
        (it.power_on, it.prompt.clone(), it.money_cents)
    })
}

fn go(table: &mut Table, to: (f64, f64)) -> Result<(), String> {
    let frame = table.frame;
    let shared = table.seats[0].shared.clone();
    lock(&shared).input.forward = 0.6;
    let came = table.until("walking there", 40.0, |table| {
        let Some(own) = table.seats[0].own(&frame) else {
            return false;
        };
        let (east, north) = (to.0 - own.0, to.1 - own.1);
        lock(&shared).input.heading_rad = east.atan2(north) as f32;
        hypot(east, north) < 1.0
    });
    lock(&shared).input.forward = 0.0;
    came.map(|_| ())
}

/// Two players in two quarters, and a restart.
fn two_quarters(physics: &impl Fn() -> Box<dyn PhysicsPort>) -> Result<QuartersReport, String> {
    let coast = supplied()?;
    let bo_at = next_quarter(&coast)?;
    let apart_m = hypot(bo_at.0, bo_at.1);
    let (own, next) = (
        Quarter::at(coast.start),
        Quarter::at(coast.place(bo_at.0, bo_at.1)),
    );
    let begins = SaveGame {
        latitude_rad: coast.start.latitude_rad,
        longitude_rad: coast.start.longitude_rad,
        health: 1.0,
        is_a_servers: true,
        players: vec![
            kept_at(ADA, coast.start),
            kept_at(BO, coast.place(bo_at.0, bo_at.1)),
        ],
        ..SaveGame::default()
    };
    let mut table = table_on(&coast, physics(), |config| {
        quiet(config);
        config.lasting = Lasting::ForAll;
        config.load = Some(begins);
    })?;
    table.sit_as("Ada", ADA);
    table.sit_as("Bo", BO);
    let both_stand = |table: &Table| {
        let stands = |seat: &super::together::Seat| seat.activity() == Some(PlayerActivity::OnFoot);
        table.seats.iter().all(stands)
    };
    table.until("both standing in the world", 30.0, both_stand)?;
    table.run(2.0);

    // Lightning takes the power of one quarter.
    fail(&mut table, Supply::Power, Cause::Lightning);
    table.run(2.0);
    let (ada, bo) = (told(&table, 0), told(&table, 1));
    expect(!ada.0 && bo.0, || {
        format!(
            "the power of one quarter failed, and is on for Ada: {}, for Bo: {}",
            ada.0, bo.0
        )
    })?;
    expect(
        ada.1.contains("power has gone out") && !bo.1.contains("power"),
        || format!("Ada was told {:?} and Bo {:?}", ada.1, bo.1),
    )?;
    for seat in &table.seats {
        let news = lock(&seat.shared).supply.clone();
        expect(
            news.dark.contains(&own) && !news.dark.contains(&next) && !news.is_all_dark,
            || format!("a player was sent {news:?}"),
        )?;
    }

    // Ada mends it.
    let seen = watch(&table);
    let at = seen.faults.first().and_then(|fault| fault.at);
    let at = at.ok_or("nothing is to be mended where the yard stands")?;
    let local = table.frame.to_local(at.to_ecef());
    expect(hypot(local.x - YARD_M.0, -local.z - YARD_M.1) < 3.0, || {
        format!("the fault is at {local:?}")
    })?;
    go(&mut table, (local.x, -local.z - 2.0))?;
    table.until("being offered the work", 12.0, |table| {
        told(table, 0).1.contains("Press E to mend the power line")
    })?;
    let before = told(&table, 0).2;
    lock(&table.seats[0].shared).input.use_presses += 1;
    let by_hand_s = table.until("the power coming back", 20.0, |table| told(table, 0).0)?;
    table.run(0.5);
    let paid_cents = told(&table, 0).2 - before;
    let seen = watch(&table);
    expect(
        seen.by_hand == 1 && seen.faults.is_empty() && paid_cents > 0,
        || format!("Ada was paid {paid_cents} cents, and the quarters are {seen:?}"),
    )?;

    let power = [NoiseKind::FuseBlows, NoiseKind::Arcs];
    were_heard(table.server.world(), &power)?;

    // A crew mends the telephone.
    fail(&mut table, Supply::Phone, Cause::Storm);
    table.run(0.5);
    let down = watch(&table);
    let mast = down.faults.first().and_then(|fault| fault.at);
    let mast = mast.ok_or("the telephone did not fail")?.to_ecef();
    were_heard(table.server.world(), &[NoiseKind::NoService])?;
    table.until("a crew kneeling at the mast", RESET_S * 2.0, |table| {
        let crews = watch(table).crews;
        let works =
            |(at, works): &(ow_math::DVec3, bool)| *works && at.distance(mast) < KNEELS_WITHIN_M;
        crews.iter().any(works)
    })?;
    let from_s = f64::from(table.frames) / super::RATE_HZ;
    table.until("the crew mending it", WORKS_S * 2.0, |table| {
        watch(table).faults.is_empty()
    })?;
    let by_crew_s = f64::from(table.frames) / super::RATE_HZ - from_s;
    expect(watch(&table).by_crews == 1, || {
        format!("no crew mended it: {:?}", watch(&table))
    })?;

    // The water fails, and the server is gone.
    fail(&mut table, Supply::Water, Cause::Worn);
    table.run(3.0);
    let was = watch(&table).faults;
    let save = table.server.world().resource::<SaveGame>().cloned();
    let save = save.ok_or("the server keeps no world")?;
    let read = SaveGame::decode(&save.encode()).map_err(|error| error.to_string())?;
    drop(table);
    let mut table = table_on(&coast, physics(), |config| {
        quiet(config);
        config.lasting = Lasting::ForAll;
        config.load = Some(read);
    })?;
    table.sit_as("Bo", BO);
    table.sit_as("Ada", ADA);
    table.until("both coming back", 30.0, both_stand)?;
    table.run(1.0);
    let is = watch(&table).faults;
    let same = |(was, is): (&ow_assembly::Fault, &ow_assembly::Fault)| {
        (was.quarter, was.supply, was.cause, was.at.is_some())
            == (is.quarter, is.supply, is.cause, is.at.is_some())
            && is.left_s <= was.left_s
    };
    expect(
        was.len() == 1 && is.len() == 1 && was.iter().zip(&is).all(same),
        || format!("{was:?} failed before the restart, and {is:?} after it"),
    )?;
    let news = lock(&table.seats[0].shared).supply.clone();
    expect(
        news.dry.contains(&own) && !news.dry.contains(&next) && news.dark.is_empty(),
        || format!("after the restart a player was sent {news:?}"),
    )?;
    Ok(QuartersReport {
        apart_m,
        by_hand_s,
        by_crew_s,
        paid_cents,
    })
}

/// A player takes the valves apart and puts them together.
fn by_wrench(physics: Box<dyn PhysicsPort>) -> Result<(), String> {
    let mut session = Session::start(physics, supplied()?, |config| {
        quiet(config);
        config.carries = vec![("wrench".to_owned(), 1)];
        let _ = config.rules.set("economy.starter_gear", 0.0);
        let _ = config.rules.set("law.enabled", 0.0);
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("the valves being there", 1.0)?;
    let before = (PUMPS_M.0, PUMPS_M.1 - 2.1);
    walk_to(&mut session, "walking to the valves", before, 0.5, 40.0)?;
    session.set(|input| input.heading_rad = 0.0);
    session.run("standing by them", 0.5)?;
    let said = from_bag(&mut session, "Wrench", false)?;
    session.run("the water stopping", 1.0)?;
    let seen: SupplyWatch = resource(&session);
    let of = |seen: &SupplyWatch| seen.faults.first().map(|it| (it.supply, it.cause));
    expect(of(&seen) == Some((Supply::Water, Cause::Broken)), || {
        format!("the valves are apart ({:?}), and {seen:?}", said.panel)
    })?;
    let said = from_bag(&mut session, "Wrench", false)?;
    session.run("the water running", 1.0)?;
    let seen: SupplyWatch = resource(&session);
    expect(seen.faults.is_empty() && seen.by_hand == 1, || {
        format!("the valves are together ({:?}), and {seen:?}", said.panel)
    })?;
    heard_in(&session, &[NoiseKind::Leaks])
}

/// Runs both parts on the adapter `physics` makes and reports how they went, or says what went
/// wrong.
pub fn check_quarters(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<QuartersReport, String> {
    by_wrench(physics())?;
    two_quarters(&physics)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn one_quarter_is_without_and_the_next_is_not() {
        let report = check_quarters(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.paid_cents > 0 && report.apart_m > 50.0, "{report:?}");
    }
}
