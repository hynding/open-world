//! The headless check of two players at what there is one of: a tent, a purse and a question;
//! and of what one of them took, once the world is started anew.
//!
//! Bo sleeps in Ada's tent, which she does not pack up over him, and she lies down beside him.
//! Each climbs down into the storm drains under a cover of their own, and both find the same
//! purse, which one of them gets. Both answer at a guessing booth at once: one is told whether
//! they are right, and the other, who has not seen the next question, pays nothing. Ada picks
//! the flowers before a house, and they are not there again when the server is started again.
//! Two who come back to one and the same place stay on the ground.

use super::drains::covers;
use super::sharing::{ADA, BO, Two};
use super::{Coast, coast_height_m, expect, lock};
use crate::landmarks::{LandmarkModel, PlacedLandmark};
use crate::play::{CampWatch, DrainWatch, FlowerWatch, Lasting, PierWatch, PlayConfig};
use crate::{GameSpot, GameStand};
use ow_agents::Festival;
use ow_math::Vec3;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity::{InDrain, OnFoot, Sleeping};
use ow_session::SaveGame;
use ow_sky::WorldTime;
use std::sync::Arc;

/// Which way Ada faces to pitch her tent, in radians, away from the car and the water, and how
/// far to the side of its middle Bo comes up to it, in metres.
const PITCHES_TOWARD_RAD: f64 = -0.7;
const BESIDE_TENT_M: f64 = 1.7;
/// The least two in one tent lie apart, in metres.
const LIE_APART_M: f64 = 0.4;
/// How far before a plant somebody stands who picks from it, in metres, and how many flowers
/// it has in a day. The most plants that are in reach from one place.
const BEFORE_M: f64 = 0.7;
const A_DAY: u32 = 1;
const MOST_IN_REACH: u32 = 12;
/// How near to the middle of a cover somebody comes who stops beside whoever stands on it, in
/// metres.
const BESIDE_COVER_M: f64 = 0.85;
/// How near somebody comes to where they go before they slow down from a sprint, in metres.
const STOPS_WITHIN_M: f64 = 4.0;
/// The most somebody is raised who comes back to where another stands, in metres.
const RISES_M: f64 = 1.0;
/// What a guess costs, in cents.
const GUESS_CENTS: i64 = 200;
/// How far the drains go from a cover here, as a share of the way between two covers: as far as
/// the next one and no farther.
const DRAINS_REACH: f64 = 1.2;

/// What the check of two players at one thing measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FindsTogetherReport {
    /// How far apart the two lay in the tent, in metres.
    pub lay_apart_m: f64,
    /// What was in the purse both found, in cents.
    pub purse_cents: i64,
    /// How many flowers were picked before the server was started again.
    pub picked: u32,
    /// How far up either came of two who came back to one and the same place, in metres.
    pub rose_m: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

fn set_all(config: &mut PlayConfig, rules: &[(&str, f64)]) {
    for (rule, value) in rules {
        let _ = config.rules.set(rule, *value);
    }
}

/// What the server tells of something for checks to read.
fn watched<T: Clone + Default + Send + Sync + 'static>(two: &Two) -> T {
    let world = two.table.server.world();
    world.resource::<T>().cloned().unwrap_or_default()
}

/// Has a player turn to a heading, in radians, on the spot.
fn faces(two: &mut Two, seat: usize, heading_rad: f64) {
    two.set(seat, |input| input.heading_rad = heading_rad as f32);
    two.run(0.5);
}

/// Returns how far apart the two lay, in metres, and how many frames it took.
fn in_one_tent(physics: Box<dyn PhysicsPort>) -> Result<(f64, u32), String> {
    let coast = Coast::new()?;
    let mut two = Two::strangers(&coast, physics, |config| {
        config.set_local_hour(22.0);
        config.carries = vec![("tent".to_owned(), 1)];
        set_all(
            config,
            &[("time.fixed_hour", -1.0), ("economy.starter_gear", 0.0)],
        );
    })?;
    // Bo makes room for it.
    let here = two.at(ADA);
    let aside = (here.0 - 4.0, here.1);
    two.walk(BO, aside, 0.5)?;
    faces(&mut two, ADA, PITCHES_TOWARD_RAD);
    two.set(ADA, |input| input.bag_presses += 1);
    let said = two.says(ADA, "Tent")?.panel;
    let tents = watched::<CampWatch>(&two).tents;
    expect(tents.len() == 1, || format!("no tent is up: {said:?}"))?;
    two.set(ADA, |input| input.bag_presses += 1);
    two.run(0.3);
    let middle = two.table.frame.to_local(tents[0].to_ecef());
    two.walk(BO, (middle.x - BESIDE_TENT_M, -middle.z), 0.3)?;
    two.uses(BO, "Press E to sleep in this tent")?;
    two.doing("Bo sleeping", BO, 2.0, Sleeping)?;
    // She does not take it down over him.
    two.set(ADA, |input| input.crouch = true);
    two.press(ADA);
    two.set(ADA, |input| input.crouch = false);
    let (told, tents) = (two.status(ADA).prompt, watched::<CampWatch>(&two).tents);
    expect(
        told == "Somebody is asleep in your tent." && tents.len() == 1,
        || format!("Ada packing up over Bo: {told:?}, {tents:?}"),
    )?;
    expect(two.status(BO).activity == Sleeping, || {
        format!("Bo is awake: {:?}", two.status(BO))
    })?;
    two.uses(
        ADA,
        "Press E to sleep in your tent, or C with E to pack it up",
    )?;
    two.doing("Ada sleeping", ADA, 2.0, Sleeping)?;
    // Each is where the other sees them.
    two.run(0.5);
    let seen = |seat: usize| {
        let people = lock(&two.table.seats[seat].shared).people.clone();
        people.first().map(|at| at.to_ecef())
    };
    let (Some(bo), Some(ada)) = (seen(ADA), seen(BO)) else {
        return Err("one of the two in the tent is not seen".to_owned());
    };
    let apart_m = ada.distance(bo);
    expect((LIE_APART_M..1.5).contains(&apart_m), || {
        format!("the two lie {apart_m:.2} m apart in one tent")
    })?;
    for seat in [ADA, BO] {
        two.doing("waking", seat, 30.0, OnFoot)?;
    }
    Ok((apart_m, two.table.frames))
}

/// Returns what the purse that both found held, in cents, and how many frames it took.
fn one_purse(physics: Box<dyn PhysicsPort>) -> Result<(i64, u32), String> {
    let mut coast = Coast::with_town()?;
    coast.is_rough = true;
    let (covers, links) = covers(&coast)?;
    let long_m = |(a, b): &(usize, usize)| {
        let (a, b) = (covers[*a].1, covers[*b].1);
        (a.0 - b.0).hypot(a.1 - b.1)
    };
    // A chamber with a drain to either side.
    let (from, middle, to) = (links.iter())
        .flat_map(|(a, b)| links.iter().map(move |(c, d)| (*a, *b, *c, *d)))
        .find_map(|(a, b, c, d)| (b == c && a != d).then_some((a, b, d)))
        .ok_or_else(|| format!("no two drains meet: {links:?}"))?;
    let reach_m = long_m(&(from, middle)).max(long_m(&(middle, to))) * DRAINS_REACH;
    let spots = [from, middle, to].map(|cover| covers[cover].1);
    let mut two = Two::strangers(&coast, physics, |config| {
        config.set_local_hour(12.0);
        set_all(
            config,
            &[
                ("traffic.density", 0.0),
                ("traffic.parked_share", 0.0),
                ("conflict.enabled", 0.0),
                ("drains.finds_share", 1.0),
                ("drains.reach_m", reach_m),
            ],
        );
    })?;
    // Nobody is lifted off the street by whoever climbs through the cover under them.
    two.walk(ADA, spots[0], 0.2)?;
    two.walk(BO, spots[0], BESIDE_COVER_M)?;
    let refused = two.uses(BO, "Press E to lift the cover and climb down")?;
    expect(
        refused.activity == OnFoot && refused.prompt.contains("standing on the cover"),
        || format!("under somebody's feet: {refused:?}"),
    )?;
    let told = two.status(ADA).prompt;
    expect(told.contains("the cover you are standing on"), || {
        format!("whoever stands on the cover was told {told:?}")
    })?;
    two.set(BO, |input| input.sprint = true);
    two.walk(BO, spots[2], STOPS_WITHIN_M)?;
    two.set(BO, |input| input.sprint = false);
    for (seat, at) in [(ADA, spots[0]), (BO, spots[2])] {
        two.walk(seat, at, 0.25)?;
        two.uses(seat, "Press E to lift the cover and climb down")?;
    }
    for seat in [ADA, BO] {
        two.until("the floor of the drain", seat, 12.0, |told| {
            told.activity == InDrain
        })?;
    }
    two.run(8.0);
    let holds = |two: &Two| {
        let here = two.table.frame;
        let chambers = watched::<DrainWatch>(two).chambers;
        let near = chambers.into_iter().filter(|(at, _)| {
            let at = here.to_local(at.to_ecef());
            (at.x - spots[1].0).hypot(-at.z - spots[1].1) < 1.0
        });
        near.map(|(_, cents)| cents).collect::<Vec<i64>>()
    };
    let before = holds(&two);
    expect(before.len() == 2 && before[0] == before[1], || {
        format!("the chamber both can reach holds {before:?}")
    })?;
    for seat in [ADA, BO] {
        two.set(seat, |input| input.sprint = true);
        two.walk(seat, spots[1], 0.5)?;
    }
    let money = [ADA, BO].map(|seat| two.status(seat).money_cents);
    for seat in [ADA, BO] {
        two.press(seat);
    }
    let found = [ADA, BO].map(|seat| two.status(seat).money_cents - money[seat]);
    expect(
        found.contains(&0) && found.contains(&before[0]) && holds(&two).iter().all(|it| *it == 0),
        || {
            format!(
                "of a purse with {before:?} they got {found:?}: {:?}",
                holds(&two)
            )
        },
    )?;
    Ok((before[0], two.table.frames))
}

/// Returns how many frames it took.
fn one_question(physics: Box<dyn PhysicsPort>) -> Result<u32, String> {
    let coast = Coast::new()?;
    let stands_m = ow_games::PIER_STANDS_M;
    let mut foot = coast.place(0.0, stands_m);
    foot.height_m = coast_height_m(stands_m);
    let model = LandmarkModel {
        games: vec![GameSpot {
            stand: GameStand::Guess(Festival::Lanterns),
            at: Vec3::ZERO,
            turned_rad: 0.0,
        }],
        ..LandmarkModel::default()
    };
    let mut two = Two::strangers(&coast, physics, |config| {
        config.landmarks = vec![PlacedLandmark {
            name: "Test Booth".to_owned(),
            foot,
            facing_rad: 0.0,
            model: Arc::new(model),
            cleared: Vec::new(),
        }];
        set_all(
            config,
            &[("time.fixed_hour", 20.0), ("traffic.density", 0.0)],
        );
    })?;
    two.walk(ADA, (-0.5, -0.1), 0.3)?;
    two.walk(BO, (0.5, -0.1), 0.3)?;
    for seat in [ADA, BO] {
        two.uses(seat, "Press E to guess for a prize")?;
    }
    let before = [ADA, BO].map(|seat| two.status(seat));
    expect(
        before[ADA].panel.len() == 7 && before[ADA].panel == before[BO].panel,
        || format!("the two are not asked the same: {before:?}"),
    )?;
    for seat in [ADA, BO] {
        two.set(seat, |input| {
            input.choice = 1;
            input.choice_presses += 1;
        });
    }
    two.run(0.8);
    let after = [ADA, BO].map(|seat| two.status(seat));
    let paid = [ADA, BO].map(|seat| before[seat].money_cents - after[seat].money_cents);
    let quicker = (after.iter()).filter(|told| told.panel[0].starts_with("Somebody else"));
    let finished = watched::<PierWatch>(&two).finished;
    expect(
        paid.iter().sum::<i64>() == GUESS_CENTS && quicker.count() == 1 && finished == 1,
        || format!("both guessed at once and paid {paid:?}: {after:?}"),
    )?;
    // Whoever was slower answers what is asked now.
    two.run(2.0);
    let slower = if paid[ADA] == 0 { ADA } else { BO };
    two.choose(slower, 1);
    let paid_cents = before[slower].money_cents - two.status(slower).money_cents;
    expect(paid_cents == GUESS_CENTS, || {
        format!("the slower one then paid {paid_cents} cents")
    })?;
    Ok(two.table.frames)
}

/// Two who come back to one and the same place, as a friend does who joins where the other
/// stands: neither is put on the other's head, nor do they climb each other. Returns how far up
/// either came, in metres, and how many frames it took.
fn in_one_place(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<(f64, u32), String> {
    let coast = Coast::new()?;
    let begin = |load: Option<SaveGame>| {
        Two::strangers(&coast, physics(), |config| {
            config.lasting = Lasting::ForAll;
            config.load = load;
            set_all(config, &[("traffic.density", 0.0)]);
        })
    };
    let highest_m = |two: &Two| {
        let seats = two.table.seats.iter();
        seats
            .filter_map(|seat| lock(&seat.shared).followed)
            .map(|at| at.height_m)
            .fold(f64::NEG_INFINITY, f64::max)
    };
    let mut two = begin(None)?;
    two.run(2.0);
    let stood_m = highest_m(&two);
    let first = two.table.frames;
    let game = two.table.server.world().resource::<SaveGame>().cloned();
    let mut game = game.ok_or("the server keeps no world")?;
    let [one, other] = game.players.as_mut_slice() else {
        return Err(format!("{} players are kept", game.players.len()));
    };
    (other.latitude_rad, other.longitude_rad) = (one.latitude_rad, one.longitude_rad);
    other.height_m = one.height_m;
    drop(two);
    let mut two = begin(Some(game))?;
    let mut rose_m = highest_m(&two) - stood_m;
    for _ in 0..30 {
        two.run(0.1);
        rose_m = rose_m.max(highest_m(&two) - stood_m);
    }
    expect(rose_m < RISES_M, || {
        format!("two in one place climbed {rose_m:.1} m up each other")
    })?;
    Ok((rose_m, first + two.table.frames))
}

/// Two before some houses in June, in a world that is kept for all.
fn by_flowers(physics: Box<dyn PhysicsPort>, load: Option<SaveGame>) -> Result<Two, String> {
    let mut coast = Coast::new()?;
    (coast.homes, coast.has_gardens) = (true, true);
    Two::strangers(&coast, physics, |config| {
        config.start_time = WorldTime::from_utc(2024, 6, 10, 19, 0, 0.0);
        config.lasting = Lasting::ForAll;
        config.load = load;
        set_all(
            config,
            &[
                ("refresh.flowers", f64::from(A_DAY)),
                ("refresh.gardeners", 0.0),
                ("traffic.density", 0.0),
            ],
        );
    })
}

/// Returns how many flowers were picked, and how many frames it took.
fn picked_for_today(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<(u32, u32), String> {
    const OFFERED: &str = "Press E to pick a ";
    let mut two = by_flowers(physics(), None)?;
    two.run(2.0);
    let here = two.at(ADA);
    let frame = two.table.frame;
    let beds = watched::<FlowerWatch>(&two).in_beds;
    let before = |(at, out_rad): &(ow_geo::Geodetic, f64), out_m: f64| {
        let foot = frame.to_local(at.to_ecef());
        let (sin, cos) = out_rad.sin_cos();
        (foot.x + out_m * sin, -foot.z + out_m * cos)
    };
    let away_m = |bed: &(ow_geo::Geodetic, f64)| {
        let at = before(bed, 0.0);
        (at.0 - here.0).hypot(at.1 - here.1)
    };
    let bed = (beds.iter())
        .min_by(|a, b| away_m(a).total_cmp(&away_m(b)))
        .ok_or("nothing flowers before the houses")?;
    two.walk(ADA, before(bed, 5.0), 0.4)?;
    two.walk(ADA, before(bed, BEFORE_M), 0.25)?;
    // Every one in reach, until nothing is offered any more.
    let offers = |told: &ow_session::PlayerStatus| told.prompt.starts_with(OFFERED);
    let mut tries = 0;
    while tries < MOST_IN_REACH && two.until("a flower", ADA, 6.0, offers).is_ok() {
        two.press(ADA);
        tries += 1;
    }
    let at = two.at(ADA);
    let picked = watched::<FlowerWatch>(&two).picked;
    expect(picked >= 1 && tries < MOST_IN_REACH, || {
        format!("{picked} flowers picked in {tries} tries")
    })?;
    let game = two.table.server.world().resource::<SaveGame>().cloned();
    let game = game.ok_or("the server keeps no world")?;
    let read = SaveGame::decode(&game.encode()).map_err(|error| error.to_string())?;
    let first = two.table.frames;
    drop(two);
    let mut two = by_flowers(physics(), Some(read))?;
    two.walk(ADA, at, 0.25)?;
    let again = two.until("a flower", ADA, 6.0, offers);
    expect(again.is_err(), || {
        format!(
            "what was picked is there again after a restart: {:?}",
            two.status(ADA).prompt
        )
    })?;
    Ok((picked, first + two.table.frames))
}

/// Has two players share a tent, a purse and a question, and start a world anew, on the adapter
/// `physics` makes. Reports how it went, or says what went wrong.
pub fn check_finds_together(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<FindsTogetherReport, String> {
    let (lay_apart_m, first) = in_one_tent(physics())?;
    let (purse_cents, second) = one_purse(physics())?;
    let third = one_question(physics())?;
    let (picked, fourth) = picked_for_today(&physics)?;
    let (rose_m, fifth) = in_one_place(&physics)?;
    Ok(FindsTogetherReport {
        lay_apart_m,
        purse_cents,
        picked,
        rose_m,
        frames: first + second + third + fourth + fifth,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    fn null() -> Box<dyn PhysicsPort> {
        Box::new(NullPhysics::new())
    }

    #[test]
    fn two_sleep_side_by_side_in_one_tent() {
        in_one_tent(null()).unwrap();
    }

    #[test]
    fn a_purse_two_find_is_had_by_one() {
        one_purse(null()).unwrap();
    }

    #[test]
    fn whoever_answers_what_is_asked_no_more_pays_nothing() {
        one_question(null()).unwrap();
    }

    #[test]
    fn two_who_come_back_to_one_place_stay_on_the_ground() {
        in_one_place(null).unwrap();
    }

    #[test]
    fn flowers_picked_today_are_gone_after_a_restart() {
        picked_for_today(null).unwrap();
    }
}
