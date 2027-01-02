//! The headless check of several groups on the same mission at the same time.
//!
//! Ada and Bo are strangers, and Cy only looks on. Ada takes a mission on, and Bo is offered it
//! as she was and takes it on too, in the same place. Each finds the bag for themselves, each has
//! Vera go along with them, and each ends it in their own way, while nobody ever sees two of her.
//! Then Ada and Bo, as friends, are on it together when the server goes down, and are again once
//! it is back. And Ada goes over to the server next door and back, and is on it with Bo again.

use super::handover::{CROSSER, pair_on};
use super::lasting::game;
use super::missions::on_the_coast;
use super::sharing::{ADA, BO, Two, befriend};
use super::together::{Table, table_on};
use super::{Coast, expect, lock};
use crate::play::{Lasting, MissionState, MissionWatch, PlayConfig};
use crate::{SECRETS_KEPT, Secrets};
use ow_geo::Geodetic;
use ow_port_net::PeerId;
use ow_port_physics::PhysicsPort;
use ow_scenario::Scenario;
use ow_session::SaveGame;

const CY: usize = 2;
/// Where Vera stands, where the bag lies and where she is to be brought, in metres east and north
/// of the start.
const VERA_M: (f64, f64) = (-9.0, 8.0);
const BAG_M: (f64, f64) = (-16.0, 20.0);
const TREE_M: (f64, f64) = (-24.0, 6.0);
/// Where the car of each stands that are on it, and how near to each other two may be, in metres.
const CAR_M: (f64, f64) = (30.0, 30.0);
const CARS_APART_M: f64 = 3.0;
/// Where Cy stands and looks on.
const LOOKS_ON_M: (f64, f64) = (-4.0, 12.0);
const TALKS_WITHIN_M: f64 = 1.8;
/// How near to where somebody is to be a figure stands that is taken for them, in metres.
const SAME_WITHIN_M: f64 = 1.0;
/// What whoever gives the bag back is paid, in cents.
const PAID_CENTS: i64 = 2_000;
/// How long a run to the next server and the rest there take at the longest, in seconds.
const TOGETHER_WITHIN_S: f64 = 20.0;

const BAG: &str = "scenario bag\ntitle The blue bag\n\
    place car {D} 90\n\
    cast vera {A} 180 | Vera Fennimore\n\
    thing bag {B} | the blue bag\n\
    step talk vera | Talk to Vera.\n\
    say Would you fetch my bag?\nanswer I will.\n\
    stage search\nstep take bag | Find the blue bag.\n\
    stage found\nstep talk vera | Take the bag back to Vera.\n\
    say That is the one! Will you walk me to the tree?\n\
    answer Come along.\ndo follow vera\n\
    answer I will keep it.\nthen kept\n\
    stage walk\nstep arrive vera {C} 4 | Walk Vera to the tree.\nthen paid\n\
    end paid | Vera sits down under the tree.\ndo pay 2000\n\
    end kept | Vera shakes her head.\n";

/// What the check of several groups on one mission measured.
#[derive(Debug, Clone, PartialEq)]
pub struct MissionsSideBySideReport {
    /// What the mission paid Ada and Bo, in cents.
    pub paid_cents: [i64; 2],
    /// How many were on the mission at the same time, each by themselves.
    pub at_once: usize,
    /// How many frames the sessions took.
    pub frames: u32,
}

fn watch(table: &Table) -> MissionWatch {
    let watch = table.server.world().resource::<MissionWatch>();
    watch.cloned().unwrap_or_default()
}

/// How the mission stands that somebody took on.
fn run_of(table: &Table, lead: PeerId) -> Option<MissionState> {
    let mut runs = watch(table).runs.into_iter();
    runs.find(|run| run.lead == Some(lead))
}

fn has(two: &mut Two, seat: usize, words: &str) -> Result<(), String> {
    two.until(words, seat, 6.0, |told| told.scenario_text.contains(words))?;
    Ok(())
}

/// How many figures stand at a place on somebody's screen.
fn seen_at(two: &Two, seat: usize, at: (f64, f64)) -> usize {
    let seen = two.table.seats[seat].others(&two.table.frame);
    let near = seen
        .iter()
        .filter(|it| (it.0 - at.0).hypot(it.1 - at.1) <= SAME_WITHIN_M);
    near.count()
}

/// Nobody has more than so many figures at a place on their screen.
fn all_see(two: &mut Two, at: (f64, f64), many: [usize; 3], when: &str) -> Result<(), String> {
    two.run(0.6);
    let seen = [ADA, BO, CY].map(|seat| seen_at(two, seat, at));
    expect(seen == many, || {
        format!("{when} Ada, Bo and Cy see {seen:?} at {at:?} and not {many:?}")
    })
}

fn takes_it_on(two: &mut Two, seat: usize) -> Result<(), String> {
    two.walk(seat, VERA_M, TALKS_WITHIN_M)?;
    two.uses(seat, "Press E to talk to Vera Fennimore")?;
    two.says(seat, "I will")?;
    has(two, seat, "Find the blue bag.")
}

fn finds_the_bag(two: &mut Two, seat: usize) -> Result<(), String> {
    two.walk(seat, BAG_M, 1.0)?;
    two.uses(seat, "Press E to pick up the blue bag")?;
    has(two, seat, "Take the bag back to Vera.")
}

/// Puts numbers there that groups are known by on every server.
fn with_secrets(table: &mut Table, from: u128) {
    let secrets = (from..from + SECRETS_KEPT as u128).map(|number| number << 64 | number);
    let world = table.server.world_mut();
    world.insert_resource(Secrets(secrets.collect()));
}

/// Goes through a mission with two groups at a time on the adapter `physics` makes. Reports how
/// it went, or says what went wrong.
pub fn check_missions_side_by_side(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<MissionsSideBySideReport, String> {
    let mission = on_the_coast(BAG, &[VERA_M, BAG_M, TREE_M, CAR_M])?;
    let (paid_cents, at_once, first) = two_at_once(&mission, physics())?;
    let second = over_a_restart(&mission, &physics)?;
    let third = over_to_the_next_server(&mission, &physics)?;
    Ok(MissionsSideBySideReport {
        paid_cents,
        at_once,
        frames: first + second + third,
    })
}

fn two_at_once(
    mission: &Scenario,
    physics: Box<dyn PhysicsPort>,
) -> Result<([i64; 2], usize, u32), String> {
    let mut two = Two::strangers(&Coast::new()?, physics, |config| {
        config.missions = vec![mission.clone()];
    })?;
    two.table.sit_as("Cy", 33);
    two.run(1.0);
    two.walk(CY, LOOKS_ON_M, 0.6)?;
    let had = [ADA, BO].map(|seat| two.status(seat).money_cents);
    takes_it_on(&mut two, ADA)?;
    expect(two.status(BO).scenario_text.is_empty(), || {
        "a stranger is on the mission".to_owned()
    })?;
    all_see(&mut two, VERA_M, [1, 1, 1], "once Ada has taken it on")?;
    two.walk(ADA, BAG_M, 1.0)?;
    all_see(&mut two, VERA_M, [1, 1, 1], "once Ada has gone")?;
    takes_it_on(&mut two, BO)?;
    let at_once = watch(&two.table).runs.len();
    expect(at_once == 2, || {
        format!("{at_once} are on the mission that two have taken on")
    })?;
    two.run(1.0);
    let cars: Vec<Geodetic> = (watch(&two.table).runs.iter())
        .flat_map(|run| run.vehicles.clone())
        .collect();
    let are_apart =
        |one: &Geodetic, other: &Geodetic| one.to_ecef().distance(other.to_ecef()) >= CARS_APART_M;
    expect(
        matches!(cars.as_slice(), [one, other] if are_apart(one, other)),
        || format!("the cars of the two stand at {cars:?}"),
    )?;
    finds_the_bag(&mut two, ADA)?;
    two.run(1.0);
    expect(
        two.status(BO).scenario_text.contains("Find the blue bag."),
        || "Ada has found the bag for Bo as well".to_owned(),
    )?;
    finds_the_bag(&mut two, BO)?;

    // Vera goes along with Ada, and is still there for the others.
    two.walk(ADA, VERA_M, TALKS_WITHIN_M)?;
    two.uses(ADA, "Press E to talk to Vera Fennimore")?;
    two.says(ADA, "Come along")?;
    has(&mut two, ADA, "Walk Vera to the tree.")?;
    two.walk(ADA, TREE_M, 1.0)?;
    has(&mut two, ADA, "Vera sits down")?;
    all_see(&mut two, VERA_M, [0, 1, 1], "once Ada has led Vera off")?;
    two.walk(BO, VERA_M, TALKS_WITHIN_M)?;
    two.uses(BO, "Press E to talk to Vera Fennimore")?;
    two.says(BO, "I will keep it")?;
    has(&mut two, BO, "Vera shakes her head.")?;
    let paid = [ADA, BO].map(|seat| two.status(seat).money_cents);
    let paid = [paid[ADA] - had[ADA], paid[BO] - had[BO]];
    expect(paid == [PAID_CENTS, 0], || {
        format!("Ada and Bo, who ended it otherwise, were paid {paid:?}")
    })?;

    // It is there for whoever comes by after them.
    takes_it_on(&mut two, CY)?;
    two.run(1.0);
    let now = watch(&two.table);
    expect(now.runs.len() == 1 && now.missions.len() == 1, || {
        format!("only Cy is on a mission now, and not {:?}", now.runs)
    })?;
    Ok((paid, at_once, two.table.frames))
}

fn lasting(config: &mut PlayConfig, mission: &Scenario, load: Option<SaveGame>) {
    config.missions = vec![mission.clone()];
    config.lasting = Lasting::ForAll;
    config.load = load;
}

fn over_a_restart(
    mission: &Scenario,
    physics: &impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<u32, String> {
    let coast = Coast::new()?;
    let mut table = table_on(&coast, physics(), |config| {
        let _ = config.rules.set("ecology.plants", 0.0);
        lasting(config, mission, None);
    })?;
    with_secrets(&mut table, 1);
    table.sit_as("Ada", 31);
    table.sit_as("Bo", 32);
    let mut two = Two { table };
    two.run(3.0);
    befriend(&mut two.table)?;
    two.table.sit_as("Cy", 33);
    two.run(1.0);
    takes_it_on(&mut two, CY)?;
    takes_it_on(&mut two, ADA)?;
    has(&mut two, BO, "Find the blue bag.")?;
    finds_the_bag(&mut two, BO)?;
    let is_kept = |table: &Table| {
        game(table).is_ok_and(|game| {
            let on = |it: &ow_session::KeptPlayer| it.missions.on.as_ref().map(|on| on.step);
            let all: Vec<_> = game.players.iter().filter_map(on).collect();
            all.len() == 3 && all.iter().filter(|step| **step == 2).count() == 2
        })
    };
    two.table
        .until("the missions of all being kept", 90.0, is_kept)?;
    let kept = SaveGame::decode(&game(&two.table)?.encode()).map_err(|it| it.to_string())?;
    let first = two.table.frames;
    drop(two);

    // Bo is the first to be back.
    let mut two = Two::strangers(&coast, physics(), |config| {
        lasting(config, mission, Some(kept));
    })?;
    two.table.sit_as("Cy", 33);
    let waited = two.table.until(
        "the friends being on it together",
        TOGETHER_WITHIN_S,
        |table| {
            let runs = watch(table).runs;
            let friends: usize = runs.iter().map(|run| run.friends).sum();
            runs.len() == 2 && friends == 1
        },
    );
    waited.map_err(|error| format!("{error}: {:?}", watch(&two.table).runs))?;
    for seat in [ADA, BO] {
        has(&mut two, seat, "Take the bag back to Vera.")?;
    }
    has(&mut two, CY, "Find the blue bag.")?;
    Ok(first + two.table.frames)
}

fn over_to_the_next_server(
    mission: &Scenario,
    physics: &impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<u32, String> {
    let (mut pair, _) = pair_on(&Coast::new()?, physics, |config| {
        config.missions = vec![mission.clone()];
    })?;
    for (number, table) in (1..).zip(&mut pair.servers) {
        with_secrets(table, number * 1_000);
    }
    pair.servers[0].sit_as("Ada", CROSSER);
    pair.servers[0].sit_as("Bo", 32);
    pair.run(3.0);
    befriend(&mut pair.servers[0])?;
    let bo = pair.servers[0].seats[BO].peer;
    pair.walk_to(VERA_M, TALKS_WITHIN_M)?;
    lock(&pair.servers[0].seats[ADA].shared).input.use_presses += 1;
    pair.run(0.8);
    {
        let mut shared = lock(&pair.servers[0].seats[ADA].shared);
        shared.input.choice = 1;
        shared.input.choice_presses += 1;
    }
    pair.run(1.0);
    let begun = watch(&pair.servers[0]).runs;
    expect(begun.len() == 1 && begun[0].friends == 1, || {
        format!("Ada and Bo are not on it together: {begun:?}")
    })?;
    pair.cross(1, std::f32::consts::FRAC_PI_2)?;
    pair.set_heading(0.0, 0.0);
    pair.run(1.0);
    let (left, there) = (run_of(&pair.servers[0], bo), watch(&pair.servers[1]).runs);
    expect(left.is_some() && there.len() == 1, || {
        format!("once Ada has gone over, Bo is on {left:?} and she on {there:?}")
    })?;
    pair.cross(0, -std::f32::consts::FRAC_PI_2)?;
    pair.set_heading(0.0, 0.0);
    pair.run(2.0);
    let (left, now) = (watch(&pair.servers[1]).runs, watch(&pair.servers[0]).runs);
    expect(
        left.is_empty() && now.len() == 1 && now[0].friends == 1,
        || format!("once Ada is back there are {now:?} here and {left:?} there"),
    )?;
    Ok(pair.servers[0].frames)
}
