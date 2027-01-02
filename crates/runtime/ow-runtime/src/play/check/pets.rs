//! The headless check of owning cats and other pets, and more than one dog.
//!
//! The player lets a dog, a cat, a rabbit and a parrot out of the carriers they were adopted
//! in and makes friends with the stray: all five come along on a walk, and the parrot sits
//! on a shoulder when they stand. The dog is told to stay, is walked away from, and comes at
//! a whistle. A pet is fed, stroked, given another name and, asked twice, given away. No
//! more come than the rules allow. The others are there again when the game is carried on.
//!
//! Then, in a town, a cat that lives there is won with a treat.

use super::sound::said;
use super::strike::resource;
use super::town::{choice_for, choose};
use super::traversal::walk_to;
use super::{Coast, Session, expect};
use crate::play::{PetSeen, PetsWatch, PlayConfig, WildlifeWatch};
use ow_geo::Geodetic;
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, SaveGame};
use ow_sound::NoiseKind;
use ow_wildlife::{PetKind, PetMood, PetRules, Species};

/// Where the player walks to with their pets, in metres east and north of the start.
const WALKS_TO_M: (f64, f64) = (-25.0, 40.0);
/// How far from their owner a pet may be when they have stood a while, in metres.
const NEAR_M: f64 = 8.0;
/// A pet is in reach up to this, in metres.
const REACHES_M: f64 = 2.8;
/// How far the player walks from the dog that stays, in metres.
const LEAVES_M: f64 = 30.0;
/// How many times the player goes after a cat of the town before the check gives up.
const TRIES: u32 = 12;

/// What the check of pets measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PetsReport {
    /// How many pets came along on the walk.
    pub walked: usize,
    /// How far the farthest of them was from its owner at the end, in metres.
    pub farthest_m: f64,
    /// How high the parrot sat over the ground, in metres.
    pub parrot_m: f64,
    /// How far the dog came at the whistle, in metres.
    pub whistled_m: f64,
    /// How many were there again when the game was carried on.
    pub kept: usize,
    /// How many frames the sessions took.
    pub frames: u32,
}

fn all(session: &Session) -> Vec<PetSeen> {
    resource::<PetsWatch>(session).all
}

fn the(session: &Session, kind: PetKind) -> Result<PetSeen, String> {
    let mut theirs = all(session).into_iter().filter(|pet| pet.owned);
    theirs
        .find(|pet| pet.kind == kind)
        .ok_or_else(|| format!("the player has no {}", kind.word()))
}

/// Where something is, in metres east and north of the start.
fn at(session: &Session, place: Geodetic) -> (f64, f64) {
    let local = session.frame.to_local(place.to_ecef());
    (local.x, -local.z)
}

fn apart(a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// Uses something out of the bag. Returns what the player is told.
pub(super) fn use_item(session: &mut Session, name: &str) -> Result<String, String> {
    session.set(|input| input.bag_presses += 1);
    session.run("opening the bag", 0.2)?;
    let bag = session.status();
    let after = choose(session, choice_for(&bag, name)?)?;
    let told = format!("{} {}", after.panel.join(" / "), after.prompt);
    if !session.status().panel.is_empty() {
        session.set(|input| input.bag_presses += 1);
        session.run("closing the bag", 0.2)?;
    }
    Ok(told)
}

/// Turns to one of the player's pets, goes up to it if it is out of reach, and opens what can
/// be done with it.
fn see_to(session: &mut Session, kind: PetKind) -> Result<(), String> {
    for _ in 0..TRIES {
        let pet = the(session, kind)?;
        let to = at(session, pet.place);
        if pet.from_owner_m > REACHES_M {
            walk_to(session, "walking up to a pet", to, 2.0, 20.0)?;
        }
        let here = session.run("stopping by it", 0.2)?;
        let to = at(session, the(session, kind)?.place);
        let (east, north) = (to.0 - here.east_m, to.1 - here.north_m);
        session.set(|input| input.heading_rad = east.atan2(north) as f32);
        session.run("looking at it", 0.2)?;
        session.set(|input| input.use_presses += 1);
        session.run("seeing to it", 0.2)?;
        let panel = session.status().panel;
        if panel.first().is_some_and(|line| line.contains(pet.name)) {
            return Ok(());
        }
        if !panel.is_empty() {
            // Another one was in the way: past that one.
            choose(session, 0)?;
            walk_to(session, "stepping round a pet", to, 0.8, 10.0)?;
        }
        session.run("waiting for them to settle", 1.0)?;
    }
    Err(format!(
        "the player cannot get at their {}: {:?}, {:?}",
        kind.word(),
        session.status().prompt,
        all(session)
    ))
}

fn quiet(config: &mut PlayConfig) {
    for (rule, value) in [
        ("economy.starter_gear", 0.0),
        ("traffic.density", 0.0),
        ("traffic.parked_share", 0.0),
        ("wildlife.density", 0.0),
    ] {
        let _ = config.rules.set(rule, value);
    }
}

fn on_foot(session: &mut Session) -> Result<(), String> {
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("everything being put out", 1.0)?;
    Ok(())
}

/// Lives with five pets for a few minutes.
fn five(physics: &dyn Fn() -> Box<dyn PhysicsPort>) -> Result<PetsReport, String> {
    const CARRIERS: [(&str, PetKind); 4] = [
        ("Shelter dog", PetKind::Dog),
        ("Shelter cat", PetKind::Cat),
        ("Shelter rabbit", PetKind::Rabbit),
        ("Shelter parrot", PetKind::Parrot),
    ];
    let mut session = Session::start(physics(), Coast::new()?, |config| {
        quiet(config);
        let _ = config.rules.set("pets.most", 5.0);
        config.carries = [
            ("shelter-dog", 1),
            ("shelter-cat", 2),
            ("shelter-rabbit", 1),
            ("shelter-parrot", 1),
            ("pet-treats", 10),
            ("pet-whistle", 1),
        ]
        .map(|(id, count)| (id.to_owned(), count))
        .to_vec();
    })?;
    on_foot(&mut session)?;
    let stray = all(&session);
    expect(stray.len() == 1 && !stray[0].owned, || {
        format!("only the stray should be there at first: {stray:?}")
    })?;
    for (carrier, kind) in CARRIERS {
        let told = use_item(&mut session, carrier)?;
        expect(told.contains("is yours"), || {
            format!("the {} was not let out: {told:?}", kind.word())
        })?;
        let pet = the(&session, kind)?;
        expect(pet.from_owner_m < 3.0, || {
            format!("it got out far from its owner: {pet:?}")
        })?;
    }
    let to = at(&session, stray[0].place);
    walk_to(&mut session, "walking up to the stray", to, 1.2, 30.0)?;
    session.run("standing by it", 0.2)?;
    // One of the player's own may be nearer than the stray: they go round it until it is not.
    for step in 0..TRIES {
        if session.status().prompt.contains("make friends") {
            break;
        }
        let around = f64::from(step) * 0.8;
        let beside = (to.0 + around.sin(), to.1 + around.cos());
        walk_to(&mut session, "going round the stray", beside, 0.4, 10.0)?;
        session.run("standing by it", 0.2)?;
    }
    session.set(|input| input.use_presses += 1);
    session.run("making friends", 0.3)?;
    let mine = all(&session);
    expect(mine.len() == 5 && mine.iter().all(|pet| pet.owned), || {
        format!("the player should have five pets: {mine:?}")
    })?;
    let mut names: Vec<_> = mine.iter().map(|pet| pet.name).collect();
    names.sort_unstable();
    names.dedup();
    expect(names.len() == 5, || format!("two have one name: {mine:?}"))?;
    let told = use_item(&mut session, "Shelter cat")?;
    expect(
        told.contains("as many pets") && all(&session).len() == 5,
        || format!("a sixth pet should not come where five are allowed: {told:?}"),
    )?;

    // All of them come along, and the parrot sits on a shoulder.
    walk_to(&mut session, "walking with the pets", WALKS_TO_M, 1.0, 90.0)?;
    session.run("the pets catching up", 12.0)?;
    let came = all(&session);
    let farthest_m = came.iter().map(|pet| pet.from_owner_m).fold(0.0, f64::max);
    expect(farthest_m < NEAR_M, || {
        format!("a pet did not come along: {came:?}")
    })?;
    let parrot = the(&session, PetKind::Parrot)?;
    expect(
        parrot.aloft_m > 1.0 && parrot.aloft_m < 2.0 && parrot.from_owner_m < 0.6,
        || format!("the parrot should sit on a shoulder: {parrot:?}"),
    )?;

    // The dog stays when told and comes at a whistle.
    see_to(&mut session, PetKind::Dog)?;
    choose(&mut session, 1)?;
    let staying = the(&session, PetKind::Dog)?;
    expect(staying.mood == PetMood::Staying, || {
        format!("the dog was told to stay: {staying:?}")
    })?;
    let stayed_at = at(&session, staying.place);
    let away = (stayed_at.0 - LEAVES_M, stayed_at.1);
    walk_to(&mut session, "walking off without the dog", away, 1.0, 40.0)?;
    let left = the(&session, PetKind::Dog)?;
    expect(apart(at(&session, left.place), stayed_at) < 0.1, || {
        format!("the dog did not stay: {left:?}")
    })?;
    let told = use_item(&mut session, "Pet whistle")?;
    expect(told.contains("whistle"), || {
        format!("nothing was said of the whistle: {told:?}")
    })?;
    session.run("the dog coming", 12.0)?;
    let heeds = the(&session, PetKind::Dog)?;
    let whistled_m = apart(at(&session, heeds.place), stayed_at);
    expect(heeds.from_owner_m < NEAR_M && whistled_m > 15.0, || {
        format!("the dog did not come at the whistle: {heeds:?}")
    })?;

    // The rabbit is fed, stroked and given another name.
    see_to(&mut session, PetKind::Rabbit)?;
    let shy = the(&session, PetKind::Rabbit)?;
    let fed = choose(&mut session, 3)?.panel;
    expect(fed.iter().any(|line| line.contains("(9 left)")), || {
        format!("a treat should be gone: {fed:?}")
    })?;
    choose(&mut session, 2)?;
    let tame = the(&session, PetKind::Rabbit)?;
    expect(tame.trust > shy.trust + 0.2, || {
        format!("kindness did nothing to the rabbit: {shy:?}, then {tame:?}")
    })?;
    let named = choose(&mut session, 4)?.panel;
    let renamed = the(&session, PetKind::Rabbit)?;
    expect(
        renamed.name != shy.name && named.iter().any(|line| line.contains(renamed.name)),
        || format!("it should have another name than {}: {named:?}", shy.name),
    )?;
    let (crunches, purrs) = (
        said(&session, NoiseKind::Crunch),
        said(&session, NoiseKind::Purr),
    );
    expect(crunches == 1 && purrs == 0, || {
        format!("one treat was eaten and no cat stroked: {crunches} and {purrs}")
    })?;
    // It is given away only when that is said twice.
    choose(&mut session, 6)?;
    expect(all(&session).len() == 5, || {
        "it was given away at the first word".to_owned()
    })?;
    choose(&mut session, 6)?;
    let four = all(&session);
    expect(
        four.len() == 4 && four.iter().all(|pet| pet.kind != PetKind::Rabbit),
        || format!("the rabbit should have another home: {four:?}"),
    )?;

    // The game is carried on.
    session.run("the game being kept", 6.0)?;
    let save = resource::<SaveGame>(&session);
    let mut frames = session.frames;
    drop(session);
    expect(save.pets.len() == 4, || {
        format!("the save should have four pets: {:?}", save.pets)
    })?;
    let mut again = Session::start(physics(), Coast::new()?, |config| {
        quiet(config);
        config.load = Some(save);
    })?;
    on_foot(&mut again)?;
    again.run("the pets being there again", 3.0)?;
    let back = all(&again);
    let same = four.iter().all(|pet| {
        let mut others = back.iter();
        others.any(|other| {
            (other.kind, other.name, other.owned) == (pet.kind, pet.name, true)
                && (other.trust - pet.trust).abs() < 0.02
        })
    });
    expect(back.len() == 4 && same, || {
        format!("the pets should be as they were: {four:?}, now {back:?}")
    })?;
    walk_to(&mut again, "walking on with them", (0.0, 30.0), 1.0, 60.0)?;
    again.run("the pets catching up", 12.0)?;
    let back = all(&again);
    expect(back.iter().all(|pet| pet.from_owner_m < NEAR_M), || {
        format!("they no longer come along: {back:?}")
    })?;
    frames += again.frames;
    Ok(PetsReport {
        walked: came.len(),
        farthest_m,
        parrot_m: parrot.aloft_m,
        whistled_m,
        kept: back.len(),
        frames,
    })
}

/// Goes after the cats of a town with treats in the bag until one is the player's.
fn wins_a_cat(physics: Box<dyn PhysicsPort>) -> Result<u32, String> {
    let mut session = Session::start(physics, Coast::with_many_houses()?, |config| {
        quiet(config);
        let _ = config.rules.set("wildlife.density", 50.0);
        let _ = config.rules.set("wildlife.most_animals", 150.0);
        let _ = config.rules.set("time.fixed_hour", 8.0);
        config.carries = vec![("pet-treats".to_owned(), 2)];
    })?;
    on_foot(&mut session)?;
    session.run("the animals being put out", 2.0)?;
    let out = |session: &Session| -> Vec<(f64, f64)> {
        let watch: WildlifeWatch = resource(session);
        let animals = watch.animals.iter();
        animals
            .filter(|(species, ..)| *species == Species::Cat)
            .map(|(_, place, ..)| at(session, *place))
            .collect()
    };
    for _ in 0..TRIES {
        let moment = session.run("looking for a cat", 0.1)?;
        let here = (moment.east_m, moment.north_m);
        let mut cats = out(&session);
        cats.sort_by(|a, b| apart(*a, here).total_cmp(&apart(*b, here)));
        let to = *cats.first().ok_or("there are no cats in town")?;
        // It goes about its own business meanwhile, or sits where nobody gets to.
        if walk_to(&mut session, "walking up to a cat", to, 1.2, 15.0).is_err() {
            session.set(|input| (input.forward, input.sprint) = (0.0, false));
            continue;
        }
        session.run("standing by it", 0.2)?;
        if !session.status().prompt.contains("the cat a treat") {
            continue;
        }
        let before = out(&session).len();
        session.set(|input| input.use_presses += 1);
        session.run("giving it a treat", 0.3)?;
        let cat = the(&session, PetKind::Cat)?;
        let left = out(&session).len();
        expect(left < before && cat.trust < 0.9, || {
            format!("{before} cats of the town before and {left} after: {cat:?}")
        })?;
        session.run("the cat coming along", 5.0)?;
        let cat = the(&session, PetKind::Cat)?;
        expect(cat.from_owner_m < NEAR_M, || {
            format!("the cat did not stay with the player: {cat:?}")
        })?;
        return Ok(session.frames);
    }
    Err(format!(
        "no cat was won in {TRIES} tries; they are at {:?}",
        out(&session)
    ))
}

/// Has a player own several animals, and win a cat, on `physics`; reports what they did, or
/// says what went wrong.
pub fn check_pets(physics: &dyn Fn() -> Box<dyn PhysicsPort>) -> Result<PetsReport, String> {
    expect(PetRules::default().most >= 4.0, || {
        "a player should be able to have several pets".to_owned()
    })?;
    let mut report = five(physics)?;
    report.frames += wins_a_cat(physics())?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn many_pets_come_along_are_seen_to_and_are_kept() {
        let report = check_pets(&|| Box::new(NullPhysics::new())).unwrap();
        assert_eq!((report.walked, report.kept), (5, 4), "{report:?}");
    }
}
