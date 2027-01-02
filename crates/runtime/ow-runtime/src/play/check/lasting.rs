//! The headless check of a world that outlives its server.
//!
//! A server that keeps its world for everyone has two players in it. Ada makes friends with
//! the dog and walks off with it; Bo drives the car away and leaves it. The world is written
//! down as a file would hold it, and another server goes on with it, on a map whose trees
//! have other numbers and with a tree that was broken weeks ago. Bo comes back first, before
//! Ada has: each is where they were, the dog is Ada's, and the car stands where Bo left it,
//! with no other put out in its stead. The broken tree that nobody is near is mended, and the
//! other one is still the same tree.
//!
//! Then a player alone walks away from a car they have used until the ground it stands on is
//! let go of: it is in the save all the same, and there again when they come back.

use super::together::{Table, table_on};
use super::traversal::walk_to;
use super::{Coast, LEVEL, SAPLING_GAP_M, SAPLINGS, SAPLINGS_EAST_M, Session, expect, lock};
use crate::play::{Lasting, MendingWatch, PetWatch, PlayConfig};
use ow_destruction::{Condition, ObjectKey, ObjectKind};
use ow_geo::TileId;
use ow_math::hypot;
use ow_port_physics::PhysicsPort;
use ow_session::{Appearance, CarFit, KeptMark, PlayerActivity, SaveGame, SavedCar, StandIn};

/// The private numbers of the players' devices.
const ADA: u64 = 21;
const BO: u64 = 22;
/// How far north of the start the row of young trees stands, in metres.
const TREES_NORTH_M: f64 = 110.0;
/// How high they are, in metres.
const TREES_HIGH_M: f32 = 4.0;
/// The tree of the row that is broken still, and the number it had on the older map.
const BROKEN: u32 = 2;
const BROKEN_ONCE: u32 = 5;
/// The one that has been broken for long, and since how many days.
const LONG_BROKEN: u32 = 12;
const LONG_BROKEN_DAYS: f64 = 60.0;
const DAY_S: f64 = 86_400.0;
/// How near to people nothing is mended on the second server, in metres.
const MINDED_WITHIN_M: f64 = 20.0;
/// How far east of the player the car of the second part is left, in metres, and how far
/// west they walk from it.
const LEFT_EAST_M: f64 = 400.0;
const WALKS_WEST_M: f64 = 215.0;

/// What the check of a lasting world measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LastingReport {
    /// How large the kept world was, in bytes.
    pub bytes: usize,
    /// How far from where they were either player came back, at worst, in metres.
    pub back_within_m: f64,
    /// How far from where it was left the car stood, in metres.
    pub car_within_m: f64,
    /// How far from Ada the dog was once she had been back for a moment, in metres.
    pub dog_within_m: f64,
    /// How many seconds the lone player walked.
    pub walked_s: f64,
}

pub(super) fn game(table: &Table) -> Result<SaveGame, String> {
    let game = table.server.world().resource::<SaveGame>().cloned();
    game.ok_or_else(|| "the server keeps no world".to_owned())
}

/// Has a player in a seat run to a place, in metres east and north of the start.
fn go(table: &mut Table, seat: usize, to: (f64, f64), seconds: f64) -> Result<(), String> {
    let frame = table.frame;
    let shared = table.seats[seat].shared.clone();
    lock(&shared).input.forward = 1.0;
    let came = table.until("walking there", seconds, |table| {
        let Some(own) = table.seats[seat].own(&frame) else {
            return false;
        };
        let (east, north) = (to.0 - own.0, to.1 - own.1);
        lock(&shared).input.heading_rad = east.atan2(north) as f32;
        hypot(east, north) < 1.4
    });
    lock(&shared).input.forward = 0.0;
    came.map(|_| ())
}

/// The coast the servers have, with a row of young trees north of the start.
fn coast() -> Result<Coast, String> {
    let mut coast = Coast::new()?;
    coast.saplings = Some((TREES_NORTH_M, TREES_HIGH_M, SAPLING_GAP_M));
    Ok(coast)
}

fn for_all(config: &mut PlayConfig) {
    config.lasting = Lasting::ForAll;
    let _ = config.rules.set("traffic.density", 0.0);
    let _ = config.rules.set("traffic.parked_share", 0.0);
}

/// Where a car of a save stands, in metres east and north of the start.
fn stands(table: &Table, car: &SavedCar) -> (f64, f64) {
    let at = ow_geo::Geodetic::new(car.latitude_rad, car.longitude_rad, f64::from(TREES_HIGH_M));
    let local = table.frame.to_local(at.to_ecef());
    (local.x, -local.z)
}

/// The cars a kept world has, the first by the start among them.
fn cars(save: &SaveGame) -> Vec<SavedCar> {
    save.car.iter().chain(&save.other_cars).cloned().collect()
}

/// A tree of the row that is broken on the older map: the record of it under the number it
/// had then, and what was noted of it.
fn break_tree(save: &mut SaveGame, coast: &Coast, number: u32, had: u32, days: f64) {
    let east_m = (f64::from(number) - f64::from(SAPLINGS - 1) * 0.5) * SAPLING_GAP_M;
    let at = coast.place(east_m + SAPLINGS_EAST_M, TREES_NORTH_M);
    let row = coast.place(SAPLINGS_EAST_M, TREES_NORTH_M);
    let tile = TileId::containing(LEVEL, row.latitude_rad, row.longitude_rad);
    let key = ObjectKey::new(ObjectKind::Tree, had);
    let mut condition = Condition::AS_BUILT;
    condition.hit(1.0);
    save.damage.set(tile, key, condition);
    save.marks.push(KeptMark {
        tile,
        key,
        since_s: save.world_seconds - days * DAY_S,
        stands: Some((at.latitude_rad, at.longitude_rad)),
    });
}

/// What the lone player's part of the check found.
fn far_car(physics: Box<dyn PhysicsPort>) -> Result<f64, String> {
    let coast = Coast::new()?;
    let left = coast.place(LEFT_EAST_M, 0.0);
    let save = SaveGame {
        latitude_rad: coast.start.latitude_rad,
        longitude_rad: coast.start.longitude_rad,
        health: 1.0,
        other_cars: vec![SavedCar {
            latitude_rad: left.latitude_rad,
            longitude_rad: left.longitude_rad,
            height_m: None,
            heading_rad: 1.0,
            health: 0.8,
            look: None,
            fit: CarFit {
                fuel: 0.5,
                ..CarFit::default()
            },
            boot: Vec::new(),
        }],
        ..SaveGame::default()
    };
    let mut session = Session::start(physics, coast, |config| {
        config.load = Some(save);
        let _ = config.rules.set("traffic.density", 0.0);
        let _ = config.rules.set("traffic.parked_share", 0.0);
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("the car being put out", 1.0)?;
    let cars_out = |session: &Session| {
        let server = session.simulation.server();
        server.map_or(0, |server| {
            let looks = server.world().iter::<Appearance>();
            looks
                .filter(|(_, look)| {
                    matches!(
                        look,
                        Appearance::Figure {
                            kind: StandIn::Car,
                            ..
                        }
                    )
                })
                .count()
        })
    };
    let kept = |session: &Session| {
        let server = session.simulation.server();
        let save = server.and_then(|server| server.world().resource::<SaveGame>());
        save.map_or(0, |save| cars(save).len())
    };
    let with_car = cars_out(&session);
    expect(kept(&session) == 1, || {
        format!("one car should be kept, not {}", kept(&session))
    })?;
    let before = session.frames;
    walk_to(
        &mut session,
        "walking away from the car",
        (-WALKS_WEST_M, 0.0),
        2.0,
        90.0,
    )?;
    session.run("the car being written down", 3.0)?;
    expect(kept(&session) == 1, || {
        "the car is not in the save once its owner is far away".to_owned()
    })?;
    let without = cars_out(&session);
    walk_to(&mut session, "walking back", (0.0, 0.0), 2.0, 90.0)?;
    session.run("the car being put out again", 3.0)?;
    let again = cars_out(&session);
    expect(kept(&session) == 1, || {
        "the car is kept twice, or no more, after its owner came back".to_owned()
    })?;
    expect(without < with_car && again == with_car, || {
        format!("{with_car} cars stood there by the car, {without} away from it and {again} after")
    })?;
    Ok(f64::from(session.frames - before) / super::RATE_HZ)
}

/// Runs both parts on the adapter `physics` makes and reports how they went, or says what
/// went wrong.
pub fn check_lasting(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<LastingReport, String> {
    let coast = coast()?;
    let mut table = table_on(&coast, physics(), for_all)?;
    table.sit_as("Ada", ADA);
    table.sit_as("Bo", BO);
    table.until("both standing in the world", 30.0, |table| {
        table.everyone_sees(1)
    })?;
    table.run(1.0);

    // Ada makes friends with the dog, and it comes along.
    let dog = |table: &Table| {
        let watch = table.server.world().resource::<PetWatch>().copied();
        watch.unwrap_or_default()
    };
    let sits = dog(&table).place.ok_or("there is no dog")?;
    let sits = table.frame.to_local(sits.to_ecef());
    go(&mut table, 0, (sits.x, -sits.z), 20.0)?;
    table.run(0.5);
    lock(&table.seats[0].shared).input.use_presses += 1;
    table.run(1.0);
    expect(dog(&table).owned, || "the dog is nobody's".to_owned())?;
    go(&mut table, 0, (-20.0, -12.0), 30.0)?;

    // Bo drives off in the car, and gets out.
    go(&mut table, 1, (2.0, 6.0), 20.0)?;
    table.run(0.3);
    let drives = |table: &Table| table.seats[1].activity() == Some(PlayerActivity::Driving);
    lock(&table.seats[1].shared).input.use_presses += 1;
    table.until("getting into the car", 5.0, drives)?;
    {
        let mut shared = lock(&table.seats[1].shared);
        shared.input.heading_rad = 0.0;
        shared.input.forward = 1.0;
    }
    table.run(5.0);
    lock(&table.seats[1].shared).input.forward = -1.0;
    let speed = |table: &Table| {
        let shared = lock(&table.seats[1].shared);
        shared
            .status
            .as_ref()
            .map_or(0.0, |status| status.speed_m_s)
    };
    table.until("the car stopping", 10.0, |table| speed(table).abs() < 1.0)?;
    lock(&table.seats[1].shared).input.forward = 0.0;
    table.run(2.0);
    lock(&table.seats[1].shared).input.use_presses += 1;
    table.until("getting out", 10.0, |table| {
        table.seats[1].activity() == Some(PlayerActivity::OnFoot)
    })?;
    table.run(3.0);
    let place = |table: &Table, seat: usize| {
        let own = table.seats[seat].own(&table.frame);
        own.ok_or("a player does not know where they are")
    };
    let (ada_at, bo_at) = (place(&table, 0)?, place(&table, 1)?);

    // The world is written down, and the server is gone.
    let first = game(&table)?;
    expect(
        first.is_a_servers && first.players.len() == 2 && first.pets.len() == 1,
        || {
            format!(
                "both players and the dog should be kept: {} and {:?}",
                first.players.len(),
                first.pets
            )
        },
    )?;
    let near = |car: &SavedCar| {
        let at = stands(&table, car);
        hypot(at.0 - bo_at.0, at.1 - bo_at.1)
    };
    let cars_at_first = cars(&first);
    let bos = cars_at_first
        .iter()
        .min_by(|a, b| near(a).total_cmp(&near(b)))
        .ok_or("no car is kept")?;
    let left_at = stands(&table, bos);
    expect(near(bos) < 6.0, || {
        format!("the car is kept at {left_at:?} and Bo is at {bo_at:?}")
    })?;
    let mut older = first;
    break_tree(&mut older, &coast, BROKEN, BROKEN_ONCE, 0.0);
    break_tree(
        &mut older,
        &coast,
        LONG_BROKEN,
        LONG_BROKEN,
        LONG_BROKEN_DAYS,
    );
    let file = older.encode();
    let read = SaveGame::decode(&file).map_err(|error| error.to_string())?;
    drop(table);

    // Another server goes on with it. Bo is back first.
    let mut table = table_on(&coast, physics(), |config| {
        for_all(config);
        config.load = Some(read);
        let _ = config.rules.set("mending.beyond_m", MINDED_WITHIN_M);
    })?;
    table.sit_as("Bo", BO);
    table.until("Bo coming back", 30.0, |table| table.everyone_sees(0))?;
    table.run(2.0);
    expect(!dog(&table).owned, || {
        "the dog went with somebody who is not its owner".to_owned()
    })?;
    let bo_back = place(&table, 0)?;
    let nobodys = dog(&table);
    table.sit_as("Ada", ADA);
    table.until("Ada coming back", 30.0, |table| table.everyone_sees(1))?;
    let ada_back = place(&table, 1)?;
    table.run(2.0);
    let now = dog(&table);
    expect(now.owned && nobodys.dogs == 1 && now.dogs == 1, || {
        format!("Ada's dog waited as {nobodys:?} and is now {now:?}")
    })?;
    let back_within_m = [(ada_at, ada_back), (bo_at, bo_back)]
        .iter()
        .map(|(was, is)| hypot(was.0 - is.0, was.1 - is.1))
        .fold(0.0, f64::max);
    expect(back_within_m < 1.0, || {
        format!("a player came back {back_within_m:.1} m from where they were")
    })?;

    let second = game(&table)?;
    let cars_now = cars(&second);
    let car_within_m = cars_now
        .iter()
        .map(|car| {
            let at = stands(&table, car);
            hypot(at.0 - left_at.0, at.1 - left_at.1)
        })
        .fold(f64::INFINITY, f64::min);
    expect(car_within_m < 1.0, || {
        format!("the car stands {car_within_m:.1} m from where Bo left it")
    })?;
    let mending = table.server.world().resource::<MendingWatch>().copied();
    let mending = mending.unwrap_or_default();
    let broken: Vec<ObjectKey> = second
        .damage
        .tiles()
        .flat_map(|(_, damage)| damage.iter().map(|(key, _)| key))
        .collect();
    expect(
        broken == [ObjectKey::new(ObjectKind::Tree, BROKEN)]
            && (mending.mended, mending.renumbered, mending.let_go) == (1, 1, 0),
        || format!("tree {BROKEN} alone should be broken, not {broken:?}: {mending:?}"),
    )?;
    let walked_s = far_car(physics())?;
    Ok(LastingReport {
        bytes: file.len(),
        back_within_m,
        car_within_m,
        dog_within_m: now.from_owner_m,
        walked_s,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_world_goes_on_when_its_server_is_started_again() {
        let report = check_lasting(|| Box::new(ow_null::NullPhysics::new())).unwrap();
        assert!(report.dog_within_m < 6.0, "{report:?}");
    }
}
