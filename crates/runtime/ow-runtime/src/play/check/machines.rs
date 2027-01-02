//! The headless check of machines that lift, carry and dig.
//!
//! Two players go to a yard. One drives a forklift under a stack of bricks, lifts it, carries
//! it off and sets it down, while the other takes the pallet truck beside it and sees all of
//! that happen. Then the first digs a hole with the small digger and lifts timber on its
//! chain. In the end a crane that stands on the map is worked, and takes pipes that stand there
//! from one side of it to the other.

use super::sharing::{ADA, BO, Two};
use super::sound::were_heard;
use super::{Coast, expect, lock};
use crate::play::{DigWatch, MachineWatch, Yard, YardKind};
use ow_built::{Building, BuiltTile, GeoPoint, OutdoorKind, Road, RoadKind, RoadPoint, Roof};
use ow_geo::Geodetic;
use ow_port_physics::PhysicsPort;
use ow_session::{NetId, PlayerActivity, PlayerInput};
use ow_sound::NoiseKind;
use ow_terrain::Formation;

/// Where the yard is, in metres east and north of the start: its forklift stands to the left of
/// that and its digger to the right.
const YARD_AT_M: (f64, f64) = (60.0, 60.0);
const APART_M: f64 = 3.4;
/// Where the crane and the pipes stand.
const CRANE_AT_M: (f64, f64) = (60.0, 30.0);
const PIPES_AT_M: (f64, f64) = (63.6, 31.0);
/// How far the forklift takes the bricks, in metres, and how high.
const CARRIES_M: f64 = 9.0;
const LIFTS_M: f64 = 0.9;

/// What the check of machines measured. `None` with an adapter in which nothing collides and
/// nothing can be lifted.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MachinesReport {
    /// How high the forklift lifted the bricks and how far it took them, in metres.
    pub bricks: Option<(f64, f64)>,
    /// The most the bricks were off their place on the forks on the way, in metres.
    pub wandered_m: Option<f64>,
    /// How many litres the hole of the digger is across, in metres.
    pub hole_m: f64,
    /// How high the crane lifted the pipes and how far it took them, in metres.
    pub pipes: Option<(f64, f64)>,
}

/// What the check plays on.
struct Site {
    two: Two,
    lifts: bool,
}

impl Site {
    fn watch(&self) -> MachineWatch {
        let world = self.two.table.server.world();
        world
            .resource::<MachineWatch>()
            .cloned()
            .unwrap_or_default()
    }

    /// A place in metres east, north and up from the start.
    fn local(&self, place: &Geodetic) -> (f64, f64, f64) {
        let local = self.two.table.frame.to_local(place.to_ecef());
        (local.x, -local.z, local.y)
    }

    /// The machine nearest to a place.
    fn nearest(&self, at: (f64, f64)) -> Result<NetId, String> {
        let watch = self.watch();
        let far_m = |place: &Geodetic| {
            let here = self.local(place);
            (here.0 - at.0).hypot(here.1 - at.1)
        };
        let near = (watch.machines.iter()).min_by(|a, b| far_m(&a.1).total_cmp(&far_m(&b.1)));
        Ok(near.ok_or("there is no machine")?.0)
    }

    /// Where a machine is, in metres east, north and up from the start.
    fn machine(&self, id: NetId) -> (f64, f64, f64) {
        let watch = self.watch();
        let found = watch.machines.iter().find(|(of, ..)| *of == id);
        found.map_or((f64::NAN, f64::NAN, f64::NAN), |(_, place, _)| {
            self.local(place)
        })
    }

    fn load(&self) -> Option<(f64, f64, f64)> {
        self.watch().loads.last().map(|at| self.local(at))
    }

    /// Walks a player up to a place.
    fn walk(&mut self, seat: usize, to: (f64, f64), within_m: f64) -> Result<(), String> {
        for _ in 0..(90.0 * super::RATE_HZ) as u32 {
            let at = self.two.at(seat);
            let (east, north) = (to.0 - at.0, to.1 - at.1);
            let there = east.hypot(north) <= within_m;
            self.two.set(seat, |input| {
                input.forward = if there { 0.0 } else { 1.0 };
                input.sprint = !there && east.hypot(north) > 6.0;
                input.heading_rad = east.atan2(north) as f32;
            });
            if there {
                return Ok(());
            }
            self.two.table.step();
        }
        Err(format!(
            "{seat} does not get to {to:?}: is at {:?}",
            self.two.at(seat)
        ))
    }

    /// Has a player take the controls of the machine they stand by.
    fn take(&mut self, seat: usize, words: &str) -> Result<(), String> {
        self.two
            .until(words, seat, 12.0, |told| told.prompt == words)?;
        self.two.set(seat, |input| input.use_presses += 1);
        self.two
            .doing("taking the controls", seat, 3.0, PlayerActivity::Operating)
            .map(|_| ())
    }

    /// Holds controls until something is so.
    fn hold(
        &mut self,
        what: &str,
        seat: usize,
        seconds: f64,
        controls: impl Fn(&mut PlayerInput),
        mut is_so: impl FnMut(&Self) -> bool,
    ) -> Result<(), String> {
        self.two.set(seat, controls);
        for _ in 0..(seconds * super::RATE_HZ) as u32 {
            self.two.table.step();
            if is_so(self) {
                self.rest(seat);
                return Ok(());
            }
        }
        Err(format!(
            "{what} did not happen within {seconds} s: {:?}, {:?}",
            self.two.status(seat).prompt,
            self.watch()
        ))
    }

    fn rest(&mut self, seat: usize) {
        self.two.set(seat, |input| {
            (input.forward, input.right) = (0.0, 0.0);
            (input.jump, input.crouch) = (false, false);
        });
    }

    /// Whether a player's screen shows something where the load is.
    fn sees_load(&self, seat: usize) -> bool {
        let Some(load) = self.load() else {
            return false;
        };
        let shared = lock(&self.two.table.seats[seat].shared);
        shared.things.iter().any(|at| {
            let at = self.local(at);
            (at.0 - load.0).hypot(at.1 - load.1) < 0.6 && (at.2 - load.2).abs() < 0.3
        })
    }
}

/// Where something was set down, in metres east and north of the start, and how high it was
/// lifted, in metres.
type SetDown = ((f64, f64), f64);

/// Ada drives the forklift to the bricks, lifts them, takes them on and sets them down.
fn forklift(site: &mut Site) -> Result<Option<SetDown>, String> {
    let stands = (YARD_AT_M.0 - APART_M, YARD_AT_M.1);
    site.walk(ADA, (stands.0 - 1.4, stands.1), 0.8)?;
    site.take(ADA, "Press E to drive the forklift")?;
    site.walk(BO, (YARD_AT_M.0, stands.1 - 2.4), 0.8)?;
    let lift = site.nearest(stands)?;
    // The bricks are seven metres ahead of it.
    let under = YARD_AT_M.1 + 7.0 - 1.55;
    site.hold(
        "driving under the bricks",
        ADA,
        12.0,
        |input| input.forward = 0.6,
        |site| site.machine(lift).1 > under - 0.35,
    )?;
    site.two.run(1.0);
    if !site.lifts {
        return Ok(None);
    }
    site.two
        .until("the bricks being offered", ADA, 3.0, |told| {
            told.prompt == "Space lifts what is on the forks"
        })?;
    site.two.set(ADA, |input| input.jump = true);
    site.two.run(0.3);
    let from = site.load().ok_or("the forks take nothing up")?;
    site.hold(
        "lifting the bricks",
        ADA,
        10.0,
        |input| input.jump = true,
        |site| site.load().is_some_and(|at| at.2 > from.2 + LIFTS_M),
    )?;
    let high_m = site.load().map_or(0.0, |at| at.2 - from.2);
    let began = site.machine(lift);
    let off = site
        .load()
        .map_or((0.0, 0.0), |at| (at.0 - began.0, at.1 - began.1));
    let long_m = off.0.hypot(off.1);
    let mut wandered_m: f64 = 0.0;
    site.two.set(ADA, |input| input.forward = 0.7);
    let mut seen = 0;
    for frame in 0..(12.0 * super::RATE_HZ) as u32 {
        site.two.table.step();
        let at = site.machine(lift);
        let load = site
            .load()
            .ok_or_else(|| format!("the bricks fell off on the way: {:?}", site.watch()))?;
        wandered_m = wandered_m.max(((load.0 - at.0).hypot(load.1 - at.1) - long_m).abs());
        seen += u32::from(frame % 20 == 0 && site.sees_load(BO));
        if at.1 - began.1 > CARRIES_M {
            break;
        }
    }
    expect(seen >= 3, || {
        format!("the other sees the bricks move {seen} times")
    })?;
    site.rest(ADA);
    site.two.run(1.5);
    site.hold(
        "setting the bricks down",
        ADA,
        12.0,
        |input| input.crouch = true,
        |site| site.watch().set_down == 1,
    )?;
    site.two.run(1.0);
    let lies = site.watch().lies_at.ok_or("nobody knows where they lie")?;
    let lies = site.local(&lies);
    let far_m = (lies.0 - from.0).hypot(lies.1 - from.1);
    expect(
        // The ground rises to the north.
        (lies.2 - from.2 - super::coast_height_m(lies.1) + super::coast_height_m(from.1)).abs()
            < 0.25
            && site.watch().slipped == 0,
        || format!("the bricks do not lie on the ground: {from:?}, {lies:?}"),
    )?;
    Ok(Some(((high_m, far_m), wandered_m)))
}

/// Bo takes the pallet truck while the forklift is away, and nobody else can.
fn pallet_truck(site: &mut Site) -> Result<(), String> {
    site.take(BO, "Press E to take the pallet truck")?;
    let truck = site.nearest(YARD_AT_M)?;
    let begins = site.machine(truck);
    site.hold(
        "the pallet truck rolling",
        BO,
        10.0,
        |input| input.forward = -1.0,
        |site| begins.1 - site.machine(truck).1 > 2.0,
    )?;
    site.two.run(1.0);
    site.two.set(BO, |input| input.use_presses += 1);
    site.two
        .doing("stepping off", BO, 3.0, PlayerActivity::OnFoot)
        .map(|_| ())
}

/// Ada goes to the digger, takes it over and has its bucket on the ground beside it.
fn take_the_digger(site: &mut Site) -> Result<(), String> {
    let stands = (YARD_AT_M.0 + APART_M, YARD_AT_M.1);
    site.walk(ADA, (stands.0 + 5.0, stands.1 - 5.0), 1.0)?;
    site.walk(ADA, (stands.0 + 1.6, stands.1), 0.8)?;
    site.take(ADA, "Press E to work the digger")?;
    site.two.set(ADA, |input| {
        input.heading_rad = std::f32::consts::FRAC_PI_2;
        input.pitch_rad = -0.3;
        input.gear_presses += 1;
    });
    site.two.run(0.8);
    let told = site.two.status(ADA).prompt;
    expect(told.starts_with("The bucket is in the air"), || {
        format!("it digs in the air: {told:?}")
    })?;
    site.two.set(ADA, |input| input.crouch = true);
    site.two.run(4.0);
    Ok(())
}

/// Ada digs a bucket of earth and empties it on the other side. Returns what she was told when
/// she dug.
fn dig_a_bucket(site: &mut Site) -> String {
    site.two.set(ADA, |input| input.gear_presses += 1);
    site.two.run(0.5);
    let told = site.two.status(ADA).prompt;
    site.two.set(ADA, |input| input.heading_rad = 2.6);
    site.two.run(3.5);
    site.two.set(ADA, |input| input.gear_presses += 1);
    site.two.run(0.5);
    site.two
        .set(ADA, |input| input.heading_rad = std::f32::consts::FRAC_PI_2);
    site.two.run(3.5);
    told
}

/// Ada digs a hole with the digger and empties the bucket beside it.
fn digger(site: &mut Site) -> Result<f64, String> {
    site.two.set(ADA, |input| input.use_presses += 1);
    site.two
        .doing("getting out", ADA, 4.0, PlayerActivity::OnFoot)?;
    take_the_digger(site)?;
    for _ in 0..3 {
        dig_a_bucket(site);
    }
    site.rest(ADA);
    let watch = site.watch();
    expect(watch.dug == 3 && watch.emptied == 3, || {
        format!(
            "three buckets were to be dug: {watch:?}, {:?}",
            site.two.status(ADA).prompt
        )
    })?;
    let holes = site.two.table.server.world().resource::<DigWatch>();
    let holes = holes.map(|watch| watch.holes.clone()).unwrap_or_default();
    expect(holes.len() == 1, || {
        format!("there is not one hole: {holes:?}")
    })?;
    Ok(holes.first().map_or(0.0, |(_, across_m)| *across_m))
}

/// Bo works the crane that stands on the map.
fn crane(site: &mut Site) -> Result<Option<(f64, f64)>, String> {
    site.walk(BO, (CRANE_AT_M.0 - 1.2, CRANE_AT_M.1 - 1.8), 0.8)?;
    site.take(BO, "Press E to work the crane")?;
    if !site.lifts {
        return Ok(None);
    }
    // Round to the pipes, out over them and down.
    site.hold(
        "the crane turning to the pipes",
        BO,
        25.0,
        |input| input.right = 0.5,
        |site| {
            let status = site.two.status(BO).prompt;
            status == "Press G to hook up what is below"
        },
    )?;
    site.two.run(1.0);
    site.two.set(BO, |input| input.grapple_presses += 1);
    site.two.run(0.5);
    let from = site
        .load()
        .ok_or_else(|| format!("nothing is hooked up: {:?}", site.two.status(BO).prompt))?;
    were_heard(site.two.table.server.world(), &[NoiseKind::CraneHorn])?;
    site.hold(
        "the pipes going up",
        BO,
        15.0,
        |input| input.jump = true,
        |site| site.load().is_some_and(|at| at.2 > from.2 + 1.5),
    )?;
    site.two.set(BO, |input| input.right = 1.0);
    site.two.run(3.5);
    site.rest(BO);
    site.two.run(2.5);
    let high = site.load().ok_or("the pipes were lost")?;
    site.hold(
        "the pipes coming down",
        BO,
        25.0,
        |input| input.crouch = true,
        |site| site.load().is_some_and(|at| at.2 < from.2 + 0.15),
    )?;
    let before = site.watch().set_down;
    site.two.set(BO, |input| input.grapple_presses += 1);
    site.two.run(1.0);
    expect(site.watch().set_down == before + 1, || {
        "the pipes stay on the hook".to_owned()
    })?;
    Ok(Some((
        high.2 - from.2,
        (high.0 - from.0).hypot(high.1 - from.1),
    )))
}

/// How many buckets Ada digs at the most to come to where a hole gets no deeper, and how much
/// one takes then, in litres.
const MOST_BUCKETS: u32 = 8;
const LARGE_BUCKET_L: f64 = 500.0;

/// Has Ada dig with the digger on ground that is all `formation` until the hole gets no deeper,
/// and returns how deep it is in metres and what she was told.
pub(super) fn dig_to_the_end(
    physics: Box<dyn PhysicsPort>,
    formation: Formation,
) -> Result<(f64, String), String> {
    let coast = Coast::new()?.over(formation)?;
    let two = Two::strangers(&coast, physics, |config| {
        config.yards = vec![yard_on(&coast)];
        for (rule, value) in [
            ("traffic.density", 0.0),
            ("machine.workers", 0.0),
            ("machine.bucket_l", LARGE_BUCKET_L),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    let mut site = Site { two, lifts: false };
    take_the_digger(&mut site)?;
    let mut told = String::new();
    for _ in 0..MOST_BUCKETS {
        told = dig_a_bucket(&mut site);
        if told.contains("no deeper") {
            break;
        }
    }
    let world = site.two.table.server.world();
    were_heard(world, &[NoiseKind::BucketBites])?;
    if told.contains("scrapes") {
        were_heard(world, &[NoiseKind::BucketScrapes])?;
    }
    let holes = world.resource::<DigWatch>();
    let deep_m = holes.and_then(|watch| Some(watch.below.first()?.1));
    Ok((deep_m.ok_or("the digger digs no hole")?, told))
}

/// A yard with machines to work.
fn yard_on(coast: &Coast) -> Yard {
    Yard {
        name: "A yard".to_owned(),
        kind: YardKind::Machines,
        place: coast.place(YARD_AT_M.0, YARD_AT_M.1),
        heading_rad: 0.0,
        count: 3,
    }
}

/// Plays two players with machines on the adapter `physics` and reports how it went, or says
/// what went wrong.
pub fn check_machines(physics: Box<dyn PhysicsPort>) -> Result<MachinesReport, String> {
    let lifts = physics.capabilities().collisions;
    let mut coast = Coast::new()?;
    coast.outdoors = vec![
        (OutdoorKind::QuayCrane, CRANE_AT_M),
        (OutdoorKind::PipeStack, PIPES_AT_M),
    ];
    let yard = yard_on(&coast);
    let two = Two::strangers(&coast, physics, |config| {
        config.yards = vec![yard];
        for (rule, value) in [("traffic.density", 0.0), ("machine.workers", 0.0)] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    let mut site = Site { two, lifts };
    let bricks = forklift(&mut site)?;
    pallet_truck(&mut site)?;
    let hole_m = digger(&mut site)?;
    let pipes = crane(&mut site)?;
    Ok(MachinesReport {
        bricks: bricks.map(|(bricks, _)| bricks),
        wandered_m: bricks.map(|(_, wandered_m)| wandered_m),
        hole_m,
        pipes,
    })
}

/// What the check of townspeople who work machines found.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct WorkersReport {
    /// How high over its own ground the crane of a building site held something, in metres.
    pub crane_m: f64,
    /// How far the forklift of a yard moved something, in metres.
    pub moved_m: f64,
    /// How many things machines took up and set down again.
    pub lifted: u32,
    /// See `lifted`.
    pub set_down: u32,
}

/// Where the building site is, in metres east and north of the start, and how far from there
/// its street runs.
const SITE_AT_M: (f64, f64) = (60.0, 120.0);
const STREET_OFF_M: f64 = 26.0;
/// How long the townspeople are watched, in seconds.
const WATCHED_S: f64 = 150.0;

/// A building with its street near a place that everybody takes for a building site.
fn site_near(coast: &Coast, (east_m, north_m): (f64, f64)) -> Option<(Building, Road)> {
    let point = |east_m: f64, north_m: f64| {
        let at = coast.place(east_m, north_m);
        GeoPoint::new(at.longitude_rad.to_degrees(), at.latitude_rad.to_degrees())
    };
    let base_m = super::coast_height_m(north_m) as f32;
    (0..200).map(f64::from).find_map(|step| {
        let east_m = east_m + step * 0.5;
        let corners = [(-10.0, -12.0), (-10.0, 12.0), (10.0, 12.0), (10.0, -12.0)];
        let building = Building {
            footprint: corners
                .map(|(east, north)| point(east_m + east, north_m + north))
                .to_vec(),
            base_m,
            height_m: 14.0,
            roof: Roof::Flat,
            roof_height_m: 0.0,
            wall_color: [200, 190, 180],
            roof_color: [120, 120, 120],
            purpose: ow_built::Purpose::Other,
            style: ow_built::Style::Plain,
            ground_m: Vec::new(),
            courts: Vec::new(),
            stilts: None,
        };
        let on = |east: f64| RoadPoint {
            point: point(east_m + east, north_m + STREET_OFF_M),
            height_m: base_m,
        };
        let road = Road {
            points: vec![on(-50.0), on(50.0)],
            width_m: 8.0,
            kind: RoadKind::Minor,
            ..Road::default()
        };
        let middle = coast.place(east_m, north_m);
        let id =
            ow_geo::TileId::containing(super::LEVEL, middle.latitude_rad, middle.longitude_rad);
        let mut tile = BuiltTile::empty(id);
        tile.buildings.push(building.clone());
        tile.roads.push(road.clone());
        // As it is read: its corners are a little elsewhere in a file.
        let mut tile = BuiltTile::decode(&tile.encode()).ok()?;
        (ow_built::begin_sites(&mut tile) == 1 && tile.cranes.len() == 1)
            .then_some((building, road))
    })
}

/// Watches townspeople work the crane of a building site and the forklift of a yard, and has a
/// player take the forklift from the one who drives it.
pub fn check_machine_workers(physics: Box<dyn PhysicsPort>) -> Result<WorkersReport, String> {
    let lifts = physics.capabilities().collisions;
    let mut coast = Coast::new()?;
    coast.site = site_near(&coast, SITE_AT_M);
    expect(coast.site.is_some(), || {
        "there is no building site".to_owned()
    })?;
    let yard = yard_on(&coast);
    let two = Two::strangers(&coast, physics, |config| {
        config.yards = vec![yard];
        for (rule, value) in [("traffic.density", 0.0), ("time.fixed_hour", 12.0)] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    let mut site = Site { two, lifts };
    site.two.run(2.0);
    let cranes = site.watch().machines.len();
    expect(cranes == 4, || format!("{cranes} machines instead of four"))?;
    let mut report = WorkersReport::default();
    let mut first: Option<(f64, f64)> = None;
    for _ in 0..WATCHED_S as u32 {
        site.two.run(1.0);
        for at in &site.watch().loads {
            let (east_m, north_m, up_m) = site.local(at);
            if north_m > YARD_AT_M.1 + 25.0 {
                let ground_m = site.local(&coast.place(east_m, north_m)).2
                    + super::coast_height_m(north_m)
                    - coast.place(east_m, north_m).height_m;
                report.crane_m = report.crane_m.max(up_m - ground_m);
            } else {
                let from = *first.get_or_insert((east_m, north_m));
                let moved_m = (east_m - from.0).hypot(north_m - from.1);
                report.moved_m = report.moved_m.max(moved_m);
            }
        }
    }
    let watch = site.watch();
    (report.lifted, report.set_down) = (watch.lifted, watch.set_down);
    // Whoever drives the forklift makes way.
    let lift = site.nearest((YARD_AT_M.0 - APART_M, YARD_AT_M.1))?;
    let at = site.machine(lift);
    site.walk(ADA, (at.0 - 1.4, at.1), 0.9)?;
    site.take(ADA, "Press E to drive the forklift")?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn two_players_work_machines_on_the_null_engine() {
        let report = check_machines(Box::new(NullPhysics::new())).unwrap();
        assert!(report.hole_m > 0.4, "{report:?}");
        assert_eq!(report.bricks, None);
    }

    #[test]
    fn a_player_takes_the_forklift_from_who_drives_it_on_the_null_engine() {
        let report = check_machine_workers(Box::new(NullPhysics::new())).unwrap();
        // The crane and the forklift may each have something up when the time is over.
        let up = report.lifted - report.set_down;
        assert!(report.set_down > 0 && up <= 2, "{report:?}");
    }
}
