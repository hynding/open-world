//! The headless check of a story, goods in a shop and a burning boat with two friends.
//!
//! Ada goes through the first mission of a story while Bo is a stranger, and he is rung up with
//! her for the second as her friend: he then knows what came before. Somebody who goes along with
//! Bo goes along with Ada once he gives the mission up. In a shop both reach for the same thing
//! and nobody takes it twice; Ada hands hers on, and Bo pays for both. What is not paid for when the world
//! is kept is back on its shelf in the next one. Both are in the water when a boat burns down.
//! Who comes in by the invitation of a friend in a parked helicopter starts beside it.

use super::lasting::game;
use super::missions::on_the_coast;
use super::sharing::{ADA, BO, Two, befriend};
use super::together::{Table, table_on};
use super::{Coast, HOUSE_HALF_DEPTH_M, SHOP_EAST_M, SHOP_NORTH_M, expect, lock};
use crate::play::{BurnCar, CarFireWatch, GoodsWatch, Lasting, MissionState, MissionWatch};
use crate::{SECRETS_KEPT, Secrets};
use ow_destruction::ObjectKind;
use ow_geo::Geodetic;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity::{Boating, Helicopter, OnFoot, Passenger, Swimming};
use ow_session::{KeptCraft, KeptDone, RideKind, SaveGame};
use ow_vehicles::Parts;

/// Where Vera stands and where she is to be brought, in metres east and north of the start.
const VERA_M: (f64, f64) = (-9.0, 8.0);
const TREE_M: (f64, f64) = (-18.0, 20.0);
const TALKS_WITHIN_M: f64 = 1.8;
/// The longest the phone takes to ring, in seconds.
const RINGS_WITHIN_S: f64 = 20.0;

const WALK: &str = "scenario walk\ntitle To the tree\nstory vera\n\
    cast vera {A} 180 | Vera Fennimore\n\
    step talk vera | Talk to Vera.\n\
    say Will you two help me?\n\
    answer Gladly.\n\
    stage asks\nstep talk vera | Hear what Vera wants.\n\
    say Will you walk me to the tree?\n\
    answer Come along.\ndo follow vera\ndo mark kind\n\
    stage walk\nstep arrive vera {B} 4 | Walk Vera to the tree.\nthen there\n\
    end there | Vera sits down under the tree.\n";
const CALL: &str = "scenario call\ntitle After the walk\nstory vera\nafter walk\n\
    cast vera {A} 180 | Vera Fennimore\n\
    step call vera | Answer your phone.\n\
    say It is Vera. Thank you for the walk.\n\
    answer I am coming.\n\
    stage comes\nstep near vera 3 1 | Go to Vera.\nthen over\n\
    end over | Vera is glad to see you.\n";

/// How near a shelf and the counter of the shop they go, in metres.
const SHELF_WITHIN_M: f64 = 1.05;
const COUNTER_WITHIN_M: f64 = 1.6;
/// How high the eyes of somebody are who looks at a shelf, in metres.
const LOOKS_FROM_M: f64 = 1.25;
/// How many goods of the shop they try to get at before they give up.
const TRIES: usize = 24;
/// For how long they try to get up to one of them, in seconds.
const TRIES_S: f64 = 6.0;
/// How far before the door Ada goes with nothing of the shop's on her, in metres.
const AWAY_M: f64 = 9.0;
/// The line of the first thing among what can be handed to a friend, after two sums of money.
const FIRST_THING: u8 = 3;

/// Where the boat lies, in metres north of the start.
const BOAT_NORTH_M: f64 = -240.0;
/// How far the two go in it before it burns, in metres.
const SAILS_M: f64 = 25.0;
/// How long it burns until it has gone down at the longest, in seconds.
const SINKS_WITHIN_S: f64 = 40.0;
/// How far from the middle of a helicopter Ada stands when she gets in, in metres.
const HELICOPTER_OFF_M: f64 = 2.0;
/// How near a friend who sits in one somebody starts, at the nearest and the farthest, in metres.
const BESIDE_M: (f64, f64) = (5.0, 30.0);

/// What the check of a story, a shop and a boat with two friends measured.
#[derive(Debug, Clone, PartialEq)]
pub struct StoryShopsTogetherReport {
    /// What Bo is kept to have been through, who came to the story half way.
    pub been_through: Vec<KeptDone>,
    /// What Bo paid for what Ada and he took, in cents.
    pub paid_cents: i64,
    /// How many frames the sessions took.
    pub frames: u32,
}

pub(super) fn set_rules(config: &mut crate::play::PlayConfig, rules: &[(&str, f64)]) {
    for (rule, value) in rules {
        let _ = config.rules.set(rule, *value);
    }
}

pub(super) fn watch<T: Clone + Default + Send + Sync + 'static>(two: &Two) -> T {
    let watch = two.table.server.world().resource::<T>();
    watch.cloned().unwrap_or_default()
}

fn mission(two: &Two, id: &str) -> MissionState {
    let mut all = watch::<MissionWatch>(two).missions.into_iter();
    all.find(|it| it.id == id).unwrap_or_default()
}

fn is_told(two: &mut Two, seat: usize, words: &str) -> Result<(), String> {
    two.until(words, seat, 6.0, |told| told.scenario_text.contains(words))?;
    Ok(())
}

/// Ada goes to Vera, and whoever asks her along is the one she follows.
fn vera_comes_along(two: &mut Two, asks: usize) -> Result<(), String> {
    two.walk(ADA, VERA_M, TALKS_WITHIN_M)?;
    two.uses(ADA, "Press E to talk to Vera Fennimore")?;
    two.says(ADA, "Gladly")?;
    is_told(two, asks, "Hear what Vera wants.")?;
    if asks != ADA {
        // The talk goes on at once for whoever is in it.
        two.walk(asks, VERA_M, TALKS_WITHIN_M)?;
        two.uses(asks, "Press E to talk to Vera Fennimore")?;
    }
    two.says(asks, "Come along")?;
    is_told(two, ADA, "Walk Vera to the tree.")
}

fn tells_a_story(physics: Box<dyn PhysicsPort>) -> Result<(Vec<KeptDone>, u32), String> {
    let places = [VERA_M, TREE_M];
    let missions = [on_the_coast(WALK, &places)?, on_the_coast(CALL, &places)?];
    let mut two = Two::strangers(&Coast::new()?, physics, |config| {
        config.missions = missions.to_vec();
        config.lasting = Lasting::ForAll;
        set_rules(config, &[("missions.rings_after_s", 6.0)]);
    })?;
    vera_comes_along(&mut two, ADA)?;
    expect(two.status(BO).scenario_text.is_empty(), || {
        "a stranger is on the mission".to_owned()
    })?;
    two.walk(ADA, TREE_M, 1.0)?;
    is_told(&mut two, ADA, "Vera sits down")?;
    two.make_friends()?;
    // Only whoever has been through the first is rung up.
    two.until("the phone ringing", ADA, RINGS_WITHIN_S, |told| {
        told.prompt
            .contains("Vera Fennimore is calling. Press N to answer.")
    })?;
    two.set(ADA, |input| input.phone_presses += 1);
    two.run(0.5);
    two.says(ADA, "I am coming")?;
    is_told(&mut two, BO, "Go to Vera.")?;
    two.walk(BO, VERA_M, TALKS_WITHIN_M)?;
    is_told(&mut two, BO, "Vera is glad")?;
    let is_through = |two: &Two| {
        let game = game(&two.table).ok()?;
        let bo = game.players.into_iter().nth(BO)?;
        (bo.missions.done.len() == 2).then_some(bo.missions.done)
    };
    let waited = (two.table).until("Bo's story being kept", 90.0, |table| {
        game(table).is_ok_and(|game| {
            let mut all = game.players.iter();
            all.all(|it| it.missions.done.len() == 2)
        })
    });
    waited.map_err(|error| {
        let kept = game(&two.table).map(|game| game.players);
        let kept = kept.map(|all| all.into_iter().map(|it| it.missions).collect::<Vec<_>>());
        format!("{error}: {kept:?}")
    })?;
    let done = is_through(&two).ok_or("Bo is kept nowhere")?;
    let walk = done.iter().find(|it| it.id == "walk");
    expect(
        walk.is_some_and(|it| it.ending == "there" && it.notes == ["kind"]),
        || format!("whoever came to it half way knows this of it: {done:?}"),
    )?;
    Ok((done, two.table.frames))
}

/// Bo asks Vera along, and leaves Ada to it.
fn is_left_with_her(physics: Box<dyn PhysicsPort>) -> Result<u32, String> {
    let walk = on_the_coast(WALK, &[VERA_M, TREE_M])?;
    let mut two = Two::friends(&Coast::new()?, physics, |config| {
        config.missions = vec![walk];
    })?;
    vera_comes_along(&mut two, BO)?;
    two.set(BO, |input| input.phone_presses += 1);
    two.says(BO, "Jobs")?;
    two.says(BO, "Give it up")?;
    two.walk(BO, (8.0, -4.0), 1.0)?;
    let state = mission(&two, "walk");
    expect(state.is_on && state.along == [true], || {
        format!("Vera goes along with nobody once Bo has left: {state:?}")
    })?;
    two.walk(ADA, TREE_M, 1.0)?;
    is_told(&mut two, ADA, "Vera sits down")?;
    Ok(two.table.frames)
}

/// The door of the shop, in metres east and north of the start.
const DOOR_M: (f64, f64) = (SHOP_EAST_M, SHOP_NORTH_M - HOUSE_HALF_DEPTH_M);
const INSIDE_M: (f64, f64) = (DOOR_M.0, DOOR_M.1 + 1.5);

fn in_a_shop(
    physics: Box<dyn PhysicsPort>,
    load: Option<SaveGame>,
) -> Result<(Two, GoodsWatch), String> {
    let coast = Coast::with_town()?;
    let start = coast.place(INSIDE_M.0, INSIDE_M.1);
    let mut two = Two::friends(&coast, physics, |config| {
        config.start = start;
        config.lasting = Lasting::ForAll;
        config.load = load;
        set_rules(
            config,
            &[
                ("traffic.density", 0.0),
                ("traffic.parked_share", 0.0),
                ("handling.enabled", 0.0),
                ("economy.starter_gear", 0.0),
                ("tenancy.enabled", 0.0),
                ("delivery.enabled", 0.0),
                ("quarrel.enabled", 0.0),
                ("dog.present", 0.0),
                // Time to hand something on before the door.
                ("goods.grace_s", 60.0),
                ("time.fixed_hour", 12.0),
            ],
        );
    })?;
    two.run(3.0);
    let goods = watch::<GoodsWatch>(&two);
    Ok((two, goods))
}

pub(super) fn spot(two: &Two, at: Geodetic) -> (f64, f64) {
    let at = two.table.frame.to_local(at.to_ecef());
    (at.x, -at.z)
}

/// Turns a player to a place, up or down as well.
fn looks_at(two: &mut Two, seat: usize, at: Geodetic) -> Result<(), String> {
    let (here, to) = (two.at(seat), spot(two, at));
    let (east_m, north_m) = (to.0 - here.0, to.1 - here.1);
    let stands = lock(&two.table.seats[seat].shared).followed;
    let up_m = at.height_m - (stands.ok_or("nobody is there")?.height_m + LOOKS_FROM_M);
    two.set(seat, |input| {
        input.heading_rad = east_m.atan2(north_m) as f32;
        input.pitch_rad = up_m.atan2(east_m.hypot(north_m)) as f32;
    });
    two.run(0.3);
    Ok(())
}

/// Has a player walk up to a shelf, and stop where something is in their way.
fn walks_up(two: &mut Two, seat: usize, to: (f64, f64)) -> Result<(), String> {
    let frame = two.table.frame;
    let there = two.table.until("a walk to a shelf", TRIES_S, |table| {
        let Some(own) = table.seats[seat].own(&frame) else {
            return false;
        };
        let (east_m, north_m) = (to.0 - own.0, to.1 - own.1);
        let is_there = east_m.hypot(north_m) <= SHELF_WITHIN_M;
        let mut shared = lock(&table.seats[seat].shared);
        shared.input.heading_rad = east_m.atan2(north_m) as f32;
        shared.input.forward = if is_there { 0.0 } else { 0.6 };
        is_there
    });
    two.set(seat, |input| input.forward = 0.0);
    there.map(|_| ())
}

/// Has these players go up to one thing that stands on a shelf, and look at it.
fn reach_for_one(two: &mut Two, who: &[usize], all: &[Geodetic]) -> Result<(), String> {
    const OFFER: &str = "Press E to take: ";
    let mut last = Vec::new();
    for at in all.iter().step_by(3).take(TRIES) {
        for seat in who {
            // A shelf may stand in the way.
            let _ = walks_up(two, *seat, spot(two, *at));
        }
        for seat in who {
            looks_at(two, *seat, *at)?;
        }
        last = who.iter().map(|seat| two.status(*seat).prompt).collect();
        if last
            .iter()
            .all(|it| it.starts_with(OFFER) && *it == last[0])
        {
            return Ok(());
        }
    }
    Err(format!("{who:?} never reach for one thing: {last:?}"))
}

fn is_paid(two: &mut Two, seat: usize, counter: Geodetic) -> Result<i64, String> {
    let had_cents = two.status(seat).money_cents;
    two.walk(seat, spot(two, counter), COUNTER_WITHIN_M)?;
    looks_at(two, seat, counter)?;
    two.until("something to pay", seat, 8.0, |told| {
        told.prompt.starts_with("Press E to pay $") && told.prompt.ends_with("for 2 things")
    })?;
    two.press(seat);
    Ok(had_cents - two.status(seat).money_cents)
}

fn goes_shopping(physics: &impl Fn() -> Box<dyn PhysicsPort>) -> Result<(i64, u32), String> {
    let (mut two, full) = in_a_shop(physics(), None)?;
    let &(_, counter) = full.shops.first().ok_or("no shop has goods")?;
    reach_for_one(&mut two, &[BO, ADA], &full.near)?;
    for seat in [ADA, BO] {
        two.set(seat, |input| input.use_presses += 1);
    }
    two.run(1.0);
    let taken = watch::<GoodsWatch>(&two).taken;
    let thanks = [ADA, BO].map(|seat| two.status(seat).prompt.ends_with("Pay at the counter."));
    let count = thanks.iter().filter(|it| **it).count();
    expect(taken >= 1 && taken as usize == count, || {
        format!("two reached for the same thing, {taken} were taken and {count} have one")
    })?;
    if taken == 1 {
        // The slower one finds another.
        let slower = if thanks[ADA] { BO } else { ADA };
        let left = watch::<GoodsWatch>(&two).near;
        reach_for_one(&mut two, &[slower], &left)?;
        two.press(slower);
    }

    // What is not hers stays the shop's in his hands.
    for (seat, east_m) in [(BO, 0.0), (ADA, 1.0)] {
        two.walk(seat, INSIDE_M, 0.5)?;
        two.walk(seat, (DOOR_M.0 + east_m, DOOR_M.1 - 3.0), 0.3)?;
    }
    two.uses(ADA, "Press E to hand Bo something")?;
    two.choose(ADA, FIRST_THING);
    two.says(ADA, "Leave")?;
    two.until("Bo being told", BO, 5.0, |told| {
        told.prompt
            .starts_with("Ada hands you this, still to be paid for at the counter: ")
    })?;
    two.walk(ADA, (DOOR_M.0, DOOR_M.1 - AWAY_M), 0.6)?;
    two.walk(BO, INSIDE_M, 0.5)?;
    let paid_cents = is_paid(&mut two, BO, counter)?;
    let now = watch::<GoodsWatch>(&two);
    expect(paid_cents > 0 && now.paid == 2 && now.stolen == 0, || {
        format!("Bo paid {paid_cents} cents for what both took: {now:?}")
    })?;

    // Nobody keeps what they have not paid for over the end of the world.
    two.walk(ADA, INSIDE_M, 0.5)?;
    reach_for_one(&mut two, &[ADA], &now.near)?;
    two.press(ADA);
    expect(watch::<GoodsWatch>(&two).taken == 3, || {
        "nothing more was taken".to_owned()
    })?;
    let before = game(&two.table)?.encode();
    two.table.until("the world being kept", 90.0, |table| {
        game(table).is_ok_and(|game| game.encode() != before)
    })?;
    let kept = SaveGame::decode(&game(&two.table)?.encode()).map_err(|it| it.to_string())?;
    let has: Vec<usize> = (kept.players.iter())
        .map(|player| player.belongings.len())
        .collect();
    let (gone, holders) = (gone_from(&kept), has.iter().filter(|it| **it > 0).count());
    expect(gone == 2 && holders == 1, || {
        format!("{gone} things are kept as gone, and the two have {has:?} things")
    })?;
    let first = two.table.frames;
    drop(two);
    let (two, again) = in_a_shop(physics(), Some(kept))?;
    expect(again.near.len() == now.near.len(), || {
        format!("of {} things {} are back", now.near.len(), again.near.len())
    })?;
    Ok((paid_cents, first + two.table.frames))
}

/// How many things are gone from the shelves of a world that is kept.
fn gone_from(kept: &SaveGame) -> usize {
    let all = kept.damage.tiles().flat_map(|(_, damage)| damage.iter());
    let goods = all.filter(|(key, _)| key.kind == ObjectKind::Prop);
    goods
        .map(|(_, it)| (0..32).filter(|good| it.wall_is_lost(*good)).count())
        .sum()
}

/// A whole craft with a full tank, as a saved game has it.
fn kept(kind: RideKind, at: Geodetic) -> KeptCraft {
    KeptCraft {
        kind,
        latitude_rad: at.latitude_rad,
        longitude_rad: at.longitude_rad,
        height_m: None,
        heading_rad: 0.0,
        fuel: 1.0,
        health: 1.0,
        parts: Parts::WHOLE,
    }
}

/// Ada steers a boat with Bo aboard, and it burns under them until it has gone down.
fn in_a_burning_boat(physics: Box<dyn PhysicsPort>) -> Result<u32, String> {
    let coast = Coast::new()?;
    let (craft, start) = (
        coast.place(0.0, BOAT_NORTH_M),
        coast.place(0.0, BOAT_NORTH_M - 3.0),
    );
    let save = SaveGame {
        latitude_rad: start.latitude_rad,
        longitude_rad: start.longitude_rad,
        health: 1.0,
        crafts: vec![kept(RideKind::Boat, craft)],
        ..SaveGame::default()
    };
    let mut table = table_on(&coast, physics, |config| {
        config.start = start;
        config.load = Some(save);
        set_rules(
            config,
            &[
                ("ecology.plants", 0.0),
                ("car_fire.a_day", 0.0),
                ("car_fire.smokes_s", 2.0),
                ("car_fire.grows_s", 4.0),
                ("car_fire.burns_s", 12.0),
                ("car_fire.sinks_s", 4.0),
                ("traffic.density", 0.0),
            ],
        );
    })?;
    table.sit_as("Ada", 31);
    table.sit_as("Bo", 32);
    table.until("the two swimming", 30.0, |table| {
        let mut seats = table.seats.iter();
        seats.all(|seat| seat.activity() == Some(Swimming))
    })?;
    befriend(&mut table)?;
    let mut two = Two { table };
    two.press(ADA);
    two.doing("Ada taking the helm", ADA, 3.0, Boating)?;
    two.uses(BO, "Press E to ride with Ada")?;
    two.doing("Bo coming aboard", BO, 3.0, Passenger)?;
    // Another is put out where this one was moored, so they go well away from there first.
    let moored = two.at(ADA);
    two.set(ADA, |input| input.forward = 1.0);
    (two.table).until("the boat leaving its mooring", 30.0, |table| {
        let own = table.seats[ADA].own(&table.frame);
        own.is_some_and(|own| (own.0 - moored.0).hypot(own.1 - moored.1) > SAILS_M)
    })?;
    two.set(ADA, |input| input.forward = 0.0);
    two.table.server.world_mut().insert_resource(BurnCar::Craft);
    for seat in [ADA, BO] {
        two.until("the boat burning", seat, 10.0, |told| {
            told.prompt.contains("on fire")
        })?;
    }
    let world = |two: &Two| watch::<CarFireWatch>(two).sunk;
    let mut left_s = SINKS_WITHIN_S;
    while world(&two) == 0 && left_s > 0.0 {
        two.run(0.5);
        left_s -= 0.5;
    }
    expect(world(&two) == 1, || "the boat never went down".to_owned())?;
    // Whoever falls into the sea goes under first.
    for seat in [ADA, BO] {
        two.doing("swimming where the boat was", seat, 20.0, Swimming)?;
    }
    Ok(two.table.frames)
}

/// Ada sits in a helicopter that stands on the ground when Bo comes in by her invitation: he
/// starts beside it, and it stays whole with her in it.
fn in_a_parked_helicopter(physics: Box<dyn PhysicsPort>) -> Result<u32, String> {
    let coast = Coast::new()?;
    let (craft, start) = (coast.place(0.0, 0.0), coast.place(0.0, -HELICOPTER_OFF_M));
    let save = SaveGame {
        latitude_rad: start.latitude_rad,
        longitude_rad: start.longitude_rad,
        health: 1.0,
        crafts: vec![kept(RideKind::Helicopter, craft)],
        ..SaveGame::default()
    };
    let mut table = table_on(&coast, physics, |config| {
        config.start = start;
        config.load = Some(save);
        set_rules(config, &[("ecology.plants", 0.0), ("traffic.density", 0.0)]);
    })?;
    let secrets = (1..=SECRETS_KEPT as u128).map(|number| number << 64 | number);
    let world = table.server.world_mut();
    world.insert_resource(Secrets(secrets.collect()));
    table.sit_as("Ada", 31);
    table.until("Ada standing in the world", 30.0, |table| {
        table.seats[ADA].activity() == Some(OnFoot)
    })?;
    table.run(1.0);
    let mut two = Two { table };
    two.press(ADA);
    two.doing("Ada taking the controls", ADA, 3.0, Helicopter)?;
    let invitation = |table: &Table| table.seats[ADA].client.session().group.invitation.clone();
    (two.table).until("Ada having an invitation", 10.0, |table| {
        !invitation(table).is_empty()
    })?;
    let hers = invitation(&two.table);
    two.table.sit_as("Bo", 32);
    two.table.seats[BO].client.set_invitation(&hers);
    two.doing("Bo standing in the world", BO, 30.0, OnFoot)?;
    two.run(3.0);
    let (ada, bo) = (two.at(ADA), two.at(BO));
    let apart_m = (ada.0 - bo.0).hypot(ada.1 - bo.1);
    let now = two.status(ADA);
    expect(
        now.activity == Helicopter
            && now.health >= 1.0
            && (BESIDE_M.0..BESIDE_M.1).contains(&apart_m),
        || {
            format!(
                "Bo came in {apart_m:.1} m from Ada, who is {:?} with a health of {}",
                now.activity, now.health
            )
        },
    )?;
    Ok(two.table.frames)
}

/// Has two friends share a story, a shop and a burning boat on the adapter `physics` makes, and
/// reports how it went or says what went wrong.
pub fn check_story_shops_together(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<StoryShopsTogetherReport, String> {
    let (been_through, told) = tells_a_story(physics())?;
    let left = is_left_with_her(physics())?;
    let (paid_cents, shopped) = goes_shopping(&physics)?;
    let sank = in_a_burning_boat(physics())?;
    let sat = in_a_parked_helicopter(physics())?;
    Ok(StoryShopsTogetherReport {
        been_through,
        paid_cents,
        frames: told + left + shopped + sank + sat,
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
    fn whoever_joins_half_way_knows_what_came_before() {
        let (done, _) = tells_a_story(null()).unwrap();
        assert_eq!(done.len(), 2, "{done:?}");
    }

    #[test]
    fn whoever_goes_along_stays_with_those_who_go_on() {
        is_left_with_her(null()).unwrap();
    }

    #[test]
    fn two_take_hand_on_and_pay_for_goods() {
        let (paid_cents, _) = goes_shopping(&null).unwrap();
        assert!(paid_cents > 0);
    }

    #[test]
    fn nobody_stays_aboard_a_boat_that_goes_down() {
        in_a_burning_boat(null()).unwrap();
    }

    #[test]
    fn whoever_comes_in_starts_beside_a_helicopter() {
        in_a_parked_helicopter(null()).unwrap();
    }
}
