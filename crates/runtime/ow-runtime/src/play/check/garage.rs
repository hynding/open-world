//! The headless check of a heavy bag, of fuel and of better parts.
//!
//! A player weighed down by parts for their car walks to it, drives until
//! the tank is empty and rolls to a halt. They pour a can of petrol in and
//! fit a better engine: the car goes again, and the player walks the
//! lighter. The parts and the tank are in the game that is kept. In a second
//! session the same car pulls away from the same place with its better
//! engine, and must be faster. In a third it stands by a filling station and
//! is filled up there for money. In a last one a motorcycle and a boat run dry
//! too: the one rolls to a halt until a can is poured in, the other is
//! paddled. A helicopter whose tank runs dry in the air comes down by itself
//! without harm. A motorcycle is filled up at the filling station, and a
//! helicopter on a helipad.

use super::equipment::from_bag;
use super::strike::resource;
use super::town::{choice_for, choose};
use super::traversal::walk_to;
use super::{
    Coast, DECK_HALF_M, HELIPADS_NORTH_M, Moment, SHOP_EAST_M, SHOP_NORTH_M, Session, expect,
};
use crate::play::{EquipmentWatch, TrafficWatch};
use ow_economy::ShopKind;
use ow_port_physics::PhysicsPort;
use ow_session::{CarFit, KeptCraft, PlayerActivity, RideKind, SaveGame, SavedCar};
use ow_vehicles::{Parts, has_flat_tyres};

/// How long the car's pull is measured for, in seconds.
const PULLS_FOR_S: f64 = 4.0;
/// How full the tank of the car by the filling station is, as a share.
const HALF_FULL: f32 = 0.5;

/// What the check of a car's tank and parts measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GarageReport {
    /// The share of their pace the heavy bag took from the player.
    pub weighed: f64,
    /// How fast the car went after a few seconds as it was made, in metres
    /// per second.
    pub made_m_s: f64,
    /// How fast it went after as long with a better engine, in metres per
    /// second.
    pub tuned_m_s: f64,
    /// What filling up half a tank cost, in cents.
    pub filled_cents: i64,
    /// How fast a boat with an empty tank was paddled, in metres per second.
    pub paddled_m_s: f64,
    /// How fast a helicopter with an empty tank met the ground, in metres per
    /// second.
    pub came_down_m_s: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// The rules the car is driven by: a tank that is soon empty and that one
/// can fills, and nobody in the way.
const DRIVEN_BY: [(&str, f64); 5] = [
    ("traffic.density", 0.0),
    ("traffic.parked_share", 0.0),
    ("time.fixed_hour", 3.5),
    ("fuel.tank_l", 4.0),
    ("fuel.burns", 100.0),
];

/// Gets into the car, puts the foot down for a while, and says how fast it
/// went at the end.
fn pull_away(session: &mut Session) -> Result<Moment, String> {
    session.set(|input| input.use_presses += 1);
    session.until("getting in", 3.0, |m| m.activity == PlayerActivity::Driving)?;
    session.set(|input| input.forward = 1.0);
    session.run("pulling away", PULLS_FOR_S)
}

/// Where the motorcycle is, in metres east and north of the start.
const BIKE_AT_M: (f64, f64) = (-5.5, 2.0);
/// Where the boat is, in metres east and north of the start.
const BOAT_AT_M: (f64, f64) = (0.0, -78.0);
/// How fast a boat may be paddled, from and to, in metres per second.
const PADDLED_M_S: std::ops::Range<f64> = 0.5..4.0;

/// Rides a motorcycle and sails a boat until their tanks are empty. Returns
/// how fast the boat was paddled, in metres per second.
fn run_others_dry(session: &mut Session) -> Result<f64, String> {
    use PlayerActivity::{Boating, OnFoot, Riding};
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    walk_to(session, "walking to the motorcycle", BIKE_AT_M, 2.5, 60.0)?;
    session.set(|input| input.use_presses += 1);
    session.until("getting on the motorcycle", 3.0, |m| m.activity == Riding)?;
    session.set(|input| input.forward = 1.0);
    session.until("its tank running dry", 60.0, |m| m.fuel == 0.0)?;
    session.until("it rolling to a halt", 120.0, |m| m.speed_m_s < 0.2)?;
    let told = session.status().prompt;
    expect(told.contains("tank is empty"), || {
        format!("the rider is not told that the tank is empty: {told:?}")
    })?;
    let poured = from_bag(session, "Can of petrol", false)?;
    let again = session.run("riding on", 2.0)?;
    expect(again.speed_m_s > 5.0, || {
        format!("a can did not get the motorcycle going: {:?}", poured.panel)
    })?;
    session.set(|input| (input.forward, input.jump) = (0.0, true));
    session.until("braking", 15.0, |m| m.speed_m_s < 0.2)?;
    session.set(|input| {
        input.jump = false;
        input.use_presses += 1;
    });
    session.until("getting off", 3.0, |m| m.activity == OnFoot)?;
    walk_to(session, "going down to the boat", BOAT_AT_M, 2.5, 240.0)?;
    session.set(|input| input.use_presses += 1);
    session.until("getting into the boat", 3.0, |m| m.activity == Boating)?;
    session.set(|input| input.forward = 1.0);
    session.until("its tank running dry", 60.0, |m| m.fuel == 0.0)?;
    let paddled = session.run("slowing down and paddling", 60.0)?.speed_m_s;
    expect(PADDLED_M_S.contains(&paddled), || {
        format!("a boat is paddled at {paddled:.1} m/s")
    })?;
    Ok(paddled)
}

/// How high the helicopter is when its tank runs dry at the least, in metres.
const DRY_AT_M: f64 = 8.0;
/// The middle of the pier in the sea, in metres north of the start.
const PIER_NORTH_M: f64 = -140.0;

/// Gets into what a save has standing beside the player: its kind, how full its tank is and
/// how its parts are held.
pub(super) fn seated_in(
    physics: Box<dyn PhysicsPort>,
    mut coast: Coast,
    at_m: (f64, f64),
    kept: (RideKind, f32, Parts),
    rules: &[(&str, f64)],
) -> Result<Session, String> {
    let craft = coast.place(at_m.0, at_m.1);
    let here = coast.place(at_m.0, at_m.1 - 3.0);
    coast.helipads = 1;
    let save = SaveGame {
        latitude_rad: here.latitude_rad,
        longitude_rad: here.longitude_rad,
        health: 1.0,
        money_cents: 100_000,
        crafts: vec![KeptCraft {
            kind: kept.0,
            latitude_rad: craft.latitude_rad,
            longitude_rad: craft.longitude_rad,
            height_m: None,
            heading_rad: 0.0,
            fuel: kept.1,
            health: 1.0,
            parts: kept.2,
        }],
        ..SaveGame::default()
    };
    let mut session = Session::start(physics, coast, |config| {
        config.load = Some(save);
        for (rule, value) in rules {
            let _ = config.rules.set(rule, *value);
        }
    })?;
    let (arrives, seat) = match kept.0 {
        RideKind::Helicopter => (PlayerActivity::OnFoot, PlayerActivity::Helicopter),
        RideKind::Boat => (PlayerActivity::Swimming, PlayerActivity::Boating),
        _ => (PlayerActivity::OnFoot, PlayerActivity::Riding),
    };
    session.until("arriving", 20.0, |m| m.activity == arrives)?;
    session.run("the town settling", 1.0)?;
    session.set(|input| input.use_presses += 1);
    session.until("getting on", 3.0, |m| m.activity == seat)?;
    Ok(session)
}

/// Fills up what the player sits in and returns what it cost, in cents.
fn fill_up_aboard(session: &mut Session) -> Result<i64, String> {
    session.run("looking at the gauge", 0.3)?;
    let before = session.status();
    expect(before.prompt.contains("Press 3 to fill it up"), || {
        format!("nothing offers to fill it up: {before:?}")
    })?;
    let paid = choose(session, 3)?;
    let cents = before.money_cents - paid.money_cents;
    expect(cents > 0 && paid.fuel > 0.99, || {
        format!("{cents} cents did not fill it up: {paid:?}")
    })?;
    Ok(cents)
}

/// Flies a helicopter until its tank is empty and lets it come down. Returns
/// how fast it did just before the ground, in metres per second.
fn come_down_dry(physics: Box<dyn PhysicsPort>) -> Result<f64, String> {
    let rules = [("fuel.burns", 100.0), ("fuel.helicopter_tank_l", 40.0)];
    let mut session = seated_in(
        physics,
        Coast::new()?,
        (0.0, -20.0),
        (RideKind::Helicopter, 1.0, Parts::WHOLE),
        &rules,
    )?;
    session.set(|input| input.jump = true);
    let dry = session.until("its tank running dry", 90.0, |m| m.fuel == 0.0)?;
    expect(dry.above_m > DRY_AT_M, || {
        format!("the tank ran dry before it was up: {dry:?}")
    })?;
    let mut sank_m_s = 0.0;
    let down = session.until("coming down", 120.0, |m| {
        if m.above_m > 0.1 {
            sank_m_s = -m.climb_m_s;
        }
        m.above_m < 0.05
    })?;
    session.run("standing", 1.0)?;
    let after = session.status();
    expect(
        after.activity == PlayerActivity::Helicopter && after.health > 0.99,
        || format!("a helicopter with an empty tank came down hard: {down:?}, {after:?}"),
    )?;
    expect(after.prompt.contains("tank is empty"), || {
        format!("the pilot is not told: {:?}", after.prompt)
    })?;
    Ok(sank_m_s)
}

/// Where the car stands and where the spikes are laid across its way, in
/// metres east and north of the start.
const CAR_AT_M: (f64, f64) = (3.5, 7.0);
const SPIKES_NORTH_M: f64 = 20.0;
/// How long the car goes on for after the spikes, in seconds: long enough to
/// go as fast as it can on flat tyres.
const LIMPS_FOR_S: f64 = 12.0;
/// How far north of the start the near lane of the made-up street is, in
/// metres, and how long something may take to come along it, in seconds.
const LANE_NORTH_M: f64 = 12.2;
const DRIVEN_OVER_WITHIN_S: u32 = 90;

/// What a check of spikes measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpikesReport {
    /// How fast the car went on flat tyres, in metres per second.
    pub flat_m_s: f64,
    /// How fast it went with them mended, after as long, in metres per
    /// second.
    pub mended_m_s: f64,
    /// How many frames the session took.
    pub frames: u32,
}

/// Lays a spike strip before a car on the adapter `physics` makes, drives
/// over it, and has the flat tyres mended with a repair kit. Reports how the
/// car went, or says what went wrong.
pub fn check_spikes(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<SpikesReport, String> {
    use PlayerActivity::{Driving, OnFoot};
    let mut session = Session::start(physics(), Coast::new()?, |config| {
        config.carries = vec![("spike-strip".to_owned(), 1), ("repair-kit".to_owned(), 1)];
        let _ = config.rules.set("traffic.density", 0.0);
        let _ = config.rules.set("economy.starter_gear", 0.0);
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    session.run("the car being put out", 2.0)?;
    // Round the car, and up to the place from the south.
    let (east_m, north_m) = CAR_AT_M;
    walk_to(
        &mut session,
        "walking past the car",
        (east_m - 3.5, north_m + 6.0),
        0.5,
        20.0,
    )?;
    walk_to(
        &mut session,
        "walking in front of it",
        (east_m, SPIKES_NORTH_M - 4.0),
        0.3,
        20.0,
    )?;
    walk_to(
        &mut session,
        "walking on north",
        (east_m, SPIKES_NORTH_M),
        0.4,
        20.0,
    )?;
    let laid = from_bag(&mut session, "Spike strip", false)?;
    expect(
        laid.panel.iter().any(|line| line.contains("on the ground")),
        || format!("the strip was not laid: {:?}", laid.panel),
    )?;
    walk_to(
        &mut session,
        "stepping aside",
        (east_m - 3.5, north_m + 6.0),
        0.5,
        30.0,
    )?;
    walk_to(
        &mut session,
        "walking to the car",
        (east_m - 1.6, north_m),
        0.6,
        20.0,
    )?;
    session.set(|input| {
        input.use_presses += 1;
        input.heading_rad = 0.0;
    });
    session.until("getting in", 3.0, |m| m.activity == Driving)?;
    expect(!has_flat_tyres(session.status().stages), || {
        "the tyres are flat before the spikes".to_owned()
    })?;
    session.set(|input| input.forward = 1.0);
    session.until("driving over the spikes", 20.0, |m| {
        m.north_m > SPIKES_NORTH_M + 6.0
    })?;
    let told = session.status();
    expect(
        has_flat_tyres(told.stages) && told.prompt.contains("tyres are flat"),
        || {
            format!(
                "the spikes did nothing: {:?}, {:?}",
                told.stages, told.prompt
            )
        },
    )?;
    let flat_m_s = session.run("going on flat tyres", LIMPS_FOR_S)?.speed_m_s;
    session.set(|input| (input.forward, input.jump) = (0.0, true));
    session.until("braking", 30.0, |m| m.speed_m_s.abs() < 0.2)?;
    session.set(|input| {
        input.jump = false;
        input.use_presses += 1;
    });
    session.until("getting out", 3.0, |m| m.activity == OnFoot)?;
    session.run("standing by the car", 0.5)?;
    from_bag(&mut session, "Repair kit", false)?;
    session.set(|input| input.use_presses += 1);
    session.until("getting in again", 3.0, |m| m.activity == Driving)?;
    session.run("sitting", 0.2)?;
    let stages = session.status().stages;
    expect(!has_flat_tyres(stages), || {
        "a repair kit did not mend the tyres".to_owned()
    })?;
    session.set(|input| input.forward = 1.0);
    let mended_m_s = session.run("going on again", LIMPS_FOR_S)?.speed_m_s;
    expect(flat_m_s > 3.0 && flat_m_s < mended_m_s * 0.8, || {
        format!("{flat_m_s:.1} m/s on flat tyres and {mended_m_s:.1} m/s on whole ones")
    })?;
    let seen: EquipmentWatch = resource(&session);
    expect(seen.tyres_let_down == 1, || {
        format!("{} cars went over the spikes", seen.tyres_let_down)
    })?;
    Ok(SpikesReport {
        flat_m_s,
        mended_m_s,
        frames: session.frames,
    })
}

/// Lays spikes across a lane of the made-up street with the adapter
/// `physics` makes and returns how fast the first car over them then goes at
/// most, in metres per second, or says what went wrong.
pub fn check_spikes_in_traffic(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<f64, String> {
    let mut session = Session::start(physics(), Coast::with_town()?, |config| {
        config.carries = vec![("spike-strip".to_owned(), 1)];
        for (rule, value) in [
            ("economy.starter_gear", 0.0),
            ("traffic.parked_share", 0.0),
            ("traffic.density", 4.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    // To the side of the lane this side of the street, and facing along it.
    walk_to(
        &mut session,
        "walking to the road",
        (4.0, LANE_NORTH_M),
        0.4,
        20.0,
    )?;
    walk_to(&mut session, "turning", (6.0, LANE_NORTH_M), 0.6, 10.0)?;
    let laid = from_bag(&mut session, "Spike strip", false)?;
    expect(
        laid.panel.iter().any(|line| line.contains("on the ground")),
        || format!("the strip was not laid: {:?}", laid.panel),
    )?;
    walk_to(&mut session, "going off the road", (6.0, 0.0), 1.0, 20.0)?;
    for _ in 0..DRIVEN_OVER_WITHIN_S {
        session.run("the traffic going by", 1.0)?;
        let seen: EquipmentWatch = resource(&session);
        if seen.traffic_let_down > 0 {
            // Time enough to brake.
            session.run("going on flat tyres", 4.0)?;
            let traffic: TrafficWatch = resource(&session);
            let flat_m_s = traffic.flat_m_s;
            expect((1.0..4.5).contains(&flat_m_s), || {
                format!("it goes {flat_m_s:.1} m/s on flat tyres")
            })?;
            return Ok(flat_m_s);
        }
    }
    Err("nothing in the traffic went over the spikes".to_owned())
}

/// Uses up a tank, a can of petrol and an engine kit on the adapter
/// `physics` makes and reports what they did, or says what went wrong.
pub fn check_garage(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<GarageReport, String> {
    use PlayerActivity::OnFoot;
    // On loose ground the tyres give out before the engine does.
    let paved = || -> Result<Coast, String> {
        let mut coast = Coast::with_town()?;
        coast.driveway = true;
        Ok(coast)
    };
    let mut session = Session::start(physics(), paved()?, |config| {
        config.carries = vec![("engine-kit".to_owned(), 3), ("petrol-can".to_owned(), 1)];
        for (rule, value) in DRIVEN_BY {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    session.run("the car being put out", 2.0)?;
    let parked: SaveGame = resource(&session);
    let weighed = f64::from(session.status().slowed);
    expect((0.1..0.4).contains(&weighed), || {
        format!("a heavy bag takes {weighed:.2} of someone's pace")
    })?;
    walk_to(&mut session, "walking to the car", (2.0, 5.0), 0.5, 20.0)?;

    let made = pull_away(&mut session)?;
    expect((0.05..1.0).contains(&made.fuel), || {
        format!("the tank is {:.2} full after a few seconds", made.fuel)
    })?;
    session.until("the tank running dry", 60.0, |m| m.fuel <= 0.0)?;
    let halted = session.until("rolling to a halt", 90.0, |m| m.speed_m_s.abs() < 0.5)?;
    let told = session.status().prompt;
    expect(told.contains("tank is empty"), || {
        format!("the driver is not told that the tank is empty: {told:?}, {halted:?}")
    })?;
    session.set(|input| {
        input.forward = 0.0;
        input.use_presses += 1;
    });
    session.until("getting out", 3.0, |m| m.activity == OnFoot)?;
    session.run("standing by the car", 0.5)?;

    let poured = from_bag(&mut session, "Can of petrol", false)?;
    expect(
        poured
            .panel
            .iter()
            .any(|line| line.contains("The tank is 100% full")),
        || format!("a can did not fill the tank: {:?}", poured.panel),
    )?;
    for stage in 1..=3 {
        let fitted = from_bag(&mut session, "Engine tuning kit", false)?;
        let says = format!("Stage {stage} of 3");
        expect(fitted.panel.iter().any(|line| line.contains(&says)), || {
            format!("the engine kit was not fitted: {:?}", fitted.panel)
        })?;
    }
    session.run("the bag being weighed", 0.2)?;
    let lighter = f64::from(session.status().slowed);
    expect(lighter == 0.0, || {
        format!("with the parts gone the bag still takes {lighter:.2} of their pace")
    })?;
    let again = pull_away(&mut session)?;
    expect(again.speed_m_s > 5.0, || {
        format!("with petrol in it the car still does not go: {again:?}")
    })?;
    session.run("the game being kept", 2.0)?;
    let game: SaveGame = resource(&session);
    let kept = game.car.map(|car| car.fit);
    expect(
        kept.is_some_and(|fit| fit.stages == [3, 0, 0] && (0.0..1.0).contains(&fit.fuel)),
        || format!("the parts and the tank are not kept: {kept:?}"),
    )?;
    let mut frames = session.frames;
    drop(session);

    // From the same place with the better engine.
    let mut better = parked;
    let parts = kept.unwrap_or_default().stages;
    if let Some(car) = &mut better.car {
        car.fit = CarFit {
            fuel: 1.0,
            stages: parts,
            parts: ow_vehicles::Parts::WHOLE,
            dirt: 0.0,
        };
    }
    let mut session = Session::start(physics(), paved()?, |config| {
        config.load = Some(better);
        for (rule, value) in DRIVEN_BY {
            let _ = config.rules.set(rule, value);
        }
        // It must not run dry on the way.
        let _ = config.rules.set("fuel.burns", 1.0);
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    session.run("the car being put out", 2.0)?;
    walk_to(&mut session, "walking to the car", (2.0, 5.0), 0.5, 20.0)?;
    let tuned = pull_away(&mut session)?;
    expect(tuned.speed_m_s > made.speed_m_s * 1.05, || {
        format!(
            "a better engine reached {:.1} m/s and the old one {:.1}",
            tuned.speed_m_s, made.speed_m_s
        )
    })?;
    frames += session.frames;
    drop(session);

    // Beside a filling station.
    let mut coast = Coast::with_town()?;
    coast.shop_kind = ShopKind::Fuel;
    let at = |east_m: f64| coast.place(SHOP_EAST_M + east_m, SHOP_NORTH_M - 12.0);
    let (here, car) = (at(0.0), at(3.0));
    let save = SaveGame {
        latitude_rad: here.latitude_rad,
        longitude_rad: here.longitude_rad,
        health: 1.0,
        money_cents: 10_000,
        car: Some(SavedCar {
            latitude_rad: car.latitude_rad,
            longitude_rad: car.longitude_rad,
            height_m: None,
            heading_rad: 0.0,
            health: 1.0,
            look: None,
            fit: CarFit {
                fuel: HALF_FULL,
                stages: [0, 1, 0],
                parts: ow_vehicles::Parts::WHOLE,
                dirt: 0.0,
            },
            boot: Vec::new(),
        }),
        ..game
    };
    let mut pump = Session::start(physics(), coast, |config| config.load = Some(save))?;
    pump.until("standing by the car", 20.0, |m| m.activity == OnFoot)?;
    pump.run("the town settling", 1.0)?;
    pump.set(|input| input.use_presses += 1);
    pump.run("looking the car over", 0.3)?;
    let before = pump.status();
    let line = choice_for(&before, "Fill it up, it is 50% full")?;
    let paid = choose(&mut pump, line)?;
    let filled_cents = before.money_cents - paid.money_cents;
    expect((1_000..10_000).contains(&filled_cents), || {
        format!("filling up cost {filled_cents} cents: {:?}", paid.panel)
    })?;
    choose(&mut pump, 1)?;
    let driving = pump.status();
    expect(
        driving.activity == PlayerActivity::Driving
            && driving.fuel > 0.99
            && driving.stages == [0, 1, 0],
        || format!("the car that was filled up is not full: {driving:?}"),
    )?;
    frames += pump.frames;
    drop(pump);

    let mut others = Session::start(physics(), Coast::new()?, |config| {
        config.carries = vec![("petrol-can".to_owned(), 1)];
        for (rule, value) in [
            ("fuel.bike_tank_l", 2.0),
            ("fuel.boat_tank_l", 8.0),
            ("fuel.burns", 100.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    let paddled_m_s = run_others_dry(&mut others)?;
    frames += others.frames;
    drop(others);

    let came_down_m_s = come_down_dry(physics())?;
    let mut coast = Coast::with_town()?;
    coast.shop_kind = ShopKind::Fuel;
    let pump = (SHOP_EAST_M, SHOP_NORTH_M - 12.0);
    let mut session = seated_in(
        physics(),
        coast,
        pump,
        (RideKind::Motorcycle, 0.5, Parts::WHOLE),
        &[],
    )?;
    fill_up_aboard(&mut session)?;
    // The first of the row.
    let pad = (80.0, HELIPADS_NORTH_M);
    let on_pad = (RideKind::Helicopter, 0.5, Parts::WHOLE);
    let mut session = seated_in(physics(), Coast::new()?, pad, on_pad, &[])?;
    fill_up_aboard(&mut session)?;
    // A boat beside a pier, and one out of its reach.
    for (off_m, fills) in [(6.0, true), (30.0, false)] {
        let mut coast = Coast::new()?;
        coast.deck_north_m = Some(PIER_NORTH_M);
        let at = (DECK_HALF_M + off_m, PIER_NORTH_M);
        let mut session = seated_in(
            physics(),
            coast,
            at,
            (RideKind::Boat, 0.5, Parts::WHOLE),
            &[],
        )?;
        if fills {
            fill_up_aboard(&mut session)?;
        } else {
            session.run("looking at the gauge", 0.3)?;
            let prompt = session.status().prompt;
            expect(!prompt.contains("fill it up"), || {
                format!("a boat far from the pier is offered petrol: {prompt:?}")
            })?;
        }
    }
    Ok(GarageReport {
        weighed,
        made_m_s: made.speed_m_s,
        tuned_m_s: tuned.speed_m_s,
        filled_cents,
        paddled_m_s,
        came_down_m_s,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn traffic_goes_on_slowly_over_spikes() {
        check_spikes_in_traffic(|| Box::new(NullPhysics::new())).unwrap();
    }

    #[test]
    fn spikes_let_a_cars_tyres_down_and_a_kit_mends_them() {
        let report = check_spikes(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.mended_m_s > report.flat_m_s, "{report:?}");
    }

    #[test]
    fn a_car_runs_dry_is_filled_up_and_goes_better_with_better_parts() {
        let report = check_garage(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.tuned_m_s > report.made_m_s, "{report:?}");
    }
}
