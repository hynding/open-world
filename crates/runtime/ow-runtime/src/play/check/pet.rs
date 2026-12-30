//! The headless check of the pet dog.
//!
//! A stray sits near the start and follows nobody. The player makes
//! friends with it; it must then come along, sit when they stand
//! about, stay when told and come when called, bring back a ball
//! they throw, wait on the beach while
//! they swim and never go into deep water, ride in the car and get out
//! with them, and cower when the ground shakes.

use super::town::choose;
use super::traversal::walk_to;
use super::{Coast, Session, expect};
use crate::play::{PetWatch, Shake};
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;
use ow_wildlife::{DogRules, PetMood};

/// What the check of the dog measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PetReport {
    /// How far the dog came along on the first walk, in metres.
    pub followed_m: f64,
    /// How far it was from its owner at the end of that walk, in metres.
    pub at_heel_m: f64,
    /// How far it ran for a ball, in metres.
    pub fetched_from_m: f64,
    /// How far it moved while told to stay, in metres.
    pub moved_while_staying_m: f64,
    /// The deepest water it stood in, in metres.
    pub deepest_water_m: f64,
    /// How far the car took it, in metres.
    pub rode_m: f64,
    /// How many frames the session took.
    pub frames: u32,
}

fn pet(session: &Session) -> PetWatch {
    session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<PetWatch>())
        .copied()
        .unwrap_or_default()
}

/// Where the dog is, in metres east and north of the start.
fn dog_at(session: &Session) -> Result<(f64, f64), String> {
    let place = pet(session).place.ok_or("there is no dog")?;
    let local = session.frame.to_local(place.to_ecef());
    Ok((local.x, -local.z))
}

fn apart(a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

fn mood(session: &Session) -> Option<PetMood> {
    pet(session).mood
}

/// Lives with the dog for a few minutes on `physics` and reports what
/// it did, or says what went wrong.
pub fn check_pet(physics: Box<dyn PhysicsPort>) -> Result<PetReport, String> {
    use PlayerActivity::{Driving, OnFoot, Swimming};
    let rules = DogRules::default();
    let mut session = Session::start(physics, Coast::new()?, |config| {
        config.carries = vec![("tennis-ball".to_owned(), 1)];
        let _ = config.rules.set("economy.starter_gear", 0.0);
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    session.run("the dog being put out", 1.0)?;
    let stray = pet(&session);
    expect(
        stray.dogs == 1 && !stray.owned && stray.mood == Some(PetMood::Stray),
        || format!("a stray should be sitting near the start: {stray:?}"),
    )?;
    let sat_at = dog_at(&session)?;
    let shown = session.dogs();
    expect(shown.len() == 1 && apart(shown[0], sat_at) < 0.5, || {
        format!("the player is shown dogs at {shown:?}; the dog is at {sat_at:?}")
    })?;

    // A stray follows nobody.
    walk_to(&mut session, "walking off", (6.0, -8.0), 1.0, 20.0)?;
    expect(apart(dog_at(&session)?, sat_at) < 0.01, || {
        "the stray followed someone it does not know".to_owned()
    })?;

    // Making friends.
    walk_to(&mut session, "walking up to the dog", sat_at, 1.5, 30.0)?;
    session.run("standing by the dog", 0.3)?;
    let offered = session.status().prompt;
    expect(offered.contains("dog"), || {
        format!("nothing offers to make friends with the dog: {offered:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.run("making friends", 0.3)?;
    expect(pet(&session).owned, || {
        format!("the dog has no owner: {:?}", pet(&session))
    })?;
    let told = session.status().prompt;
    expect(told.contains("yours"), || {
        format!("the player was not told the dog is theirs: {told:?}")
    })?;

    // It comes along, and sits when its owner stands about.
    let walked = walk_to(
        &mut session,
        "walking with the dog",
        (-25.0, 40.0),
        1.0,
        60.0,
    )?;
    session.run("the dog catching up", 1.0)?;
    let came_to = dog_at(&session)?;
    let followed_m = apart(came_to, sat_at);
    let at_heel_m = pet(&session).from_owner_m;
    expect(followed_m > 30.0 && at_heel_m < rules.run_beyond_m, || {
        format!("the dog came {followed_m:.0} m and is {at_heel_m:.1} m from its owner")
    })?;
    let shown = session.dogs();
    expect(shown.len() == 1 && apart(shown[0], came_to) < 1.0, || {
        format!("the player is shown dogs at {shown:?}; the dog is at {came_to:?}")
    })?;
    session.run("standing about", rules.sits_after_s + 2.0)?;
    expect(mood(&session) == Some(PetMood::Sitting), || {
        format!(
            "the dog should sit by an owner standing about: {:?}",
            pet(&session)
        )
    })?;

    // Told to stay, it stays; called, it comes.
    session.set(|input| input.use_presses += 1);
    session.run("seeing to it", 0.3)?;
    choose(&mut session, 1)?;
    session.run("telling it to stay", 0.3)?;
    expect(mood(&session) == Some(PetMood::Staying), || {
        format!("the dog was told to stay: {:?}", pet(&session))
    })?;
    let stayed_at = dog_at(&session)?;
    walk_to(
        &mut session,
        "walking away from the dog",
        (walked.east_m + 15.0, walked.north_m),
        1.0,
        30.0,
    )?;
    let moved_while_staying_m = apart(dog_at(&session)?, stayed_at);
    expect(moved_while_staying_m < 0.01, || {
        format!("the dog moved {moved_while_staying_m:.1} m after being told to stay")
    })?;
    walk_to(&mut session, "going back to the dog", stayed_at, 1.5, 30.0)?;
    session.run("standing by the dog", 0.3)?;
    session.set(|input| input.use_presses += 1);
    session.run("seeing to it", 0.3)?;
    choose(&mut session, 1)?;
    session.run("calling it", 0.3)?;
    expect(
        matches!(mood(&session), Some(PetMood::Following | PetMood::Sitting)),
        || format!("the dog was called: {:?}", pet(&session)),
    )?;

    // What they carry first is in their hand. A ball thrown for it comes back into the bag of whoever threw it.
    session.set(|input| {
        input.heading_rad = 0.0;
        input.pitch_rad = 0.3;
        input.strike_presses += 1;
    });
    let from = dog_at(&session)?;
    let (mut ran_m, mut seconds) = (0.0_f64, 0.0);
    while pet(&session).fetched == 0 {
        session.run("the dog fetching the ball", 0.25)?;
        seconds += 0.25;
        ran_m = ran_m.max(apart(dog_at(&session)?, from));
        expect(seconds < 40.0, || {
            format!(
                "the ball was not brought back; the dog ran {ran_m:.1} m: {:?}",
                pet(&session)
            )
        })?;
    }
    session.set(|input| input.pitch_rad = 0.0);
    session.run("being told", 0.2)?;
    let told = session.status().prompt;
    expect(ran_m > 6.0 && told.contains("your ball back"), || {
        format!("the dog ran {ran_m:.1} m for the ball, and then: {told:?}")
    })?;
    expect(
        !pet(&session)
            .mood
            .is_some_and(|mood| mood == PetMood::Bringing),
        || "the dog still has something in its mouth".to_owned(),
    )?;

    // Into the sea: the dog waits on the beach.
    walk_to(
        &mut session,
        "going down to the sea",
        (0.0, -75.0),
        2.0,
        120.0,
    )?;
    session
        .until("swimming", 30.0, |m| m.activity == Swimming)
        .or_else(|_| walk_to(&mut session, "going further out", (24.0, -90.0), 2.0, 60.0))?;
    session.run("swimming about", 3.0)?;
    let ashore = pet(&session);
    expect(ashore.mood == Some(PetMood::Waiting), || {
        format!("the dog should wait while its owner swims: {ashore:?}")
    })?;
    expect(ashore.deepest_water_m <= rules.wades_m + 1e-6, || {
        format!("the dog went into deep water: {ashore:?}")
    })?;
    let waited_at = dog_at(&session)?;
    // The sea meets the made-up beach 70 m south of the start.
    expect(waited_at.1 > -73.0 && waited_at.1 < -20.0, || {
        format!("the dog should be waiting at the water's edge, not at {waited_at:?}")
    })?;

    // Back to the car, with the dog; it rides, and gets out.
    walk_to(
        &mut session,
        "walking back to the car",
        (1.5, 6.0),
        0.8,
        120.0,
    )?;
    session.run("the dog catching up", 3.0)?;
    expect(pet(&session).from_owner_m < rules.run_beyond_m, || {
        format!(
            "the dog did not come back from the beach: {:?}",
            pet(&session)
        )
    })?;
    session.set(|input| {
        input.use_presses += 1;
        input.heading_rad = 0.0;
    });
    session.until("getting into the car", 2.0, |m| m.activity == Driving)?;
    session.run("the dog jumping in", 0.5)?;
    expect(mood(&session) == Some(PetMood::Riding), || {
        format!("the dog should ride in the car: {:?}", pet(&session))
    })?;
    expect(session.dogs().is_empty(), || {
        "the dog is drawn outside the car it is riding in".to_owned()
    })?;
    let left_from = dog_at(&session)?;
    session.set(|input| input.forward = 1.0);
    session.run("driving", 6.0)?;
    session.set(|input| {
        input.forward = 0.0;
        input.jump = true;
    });
    session.until("stopping", 20.0, |m| m.speed_m_s < 0.3)?;
    session.set(|input| {
        input.jump = false;
        input.use_presses += 1;
    });
    session.until("getting out", 3.0, |m| m.activity == OnFoot)?;
    session.run("the dog getting out", 1.0)?;
    let out = pet(&session);
    let rode_m = apart(dog_at(&session)?, left_from);
    expect(
        rode_m > 20.0 && out.from_owner_m < rules.run_beyond_m && out.mood != Some(PetMood::Riding),
        || format!("the dog rode {rode_m:.0} m and then: {out:?}"),
    )?;
    expect(session.dogs().len() == 1, || {
        "the dog is not drawn after getting out of the car".to_owned()
    })?;

    // The ground shakes: it cowers, and gets over it.
    session
        .simulation
        .server_mut()
        .ok_or("no server half")?
        .world_mut()
        .insert_resource(Shake { magnitude: 6.7 });
    session.run("the earthquake", 5.0)?;
    expect(mood(&session) == Some(PetMood::Cowering), || {
        format!("the dog should cower in an earthquake: {:?}", pet(&session))
    })?;
    session.run("the earthquake passing", 25.0)?;
    let calm = pet(&session);
    expect(calm.owned && calm.mood != Some(PetMood::Cowering), || {
        format!("the dog should get over it: {calm:?}")
    })?;

    Ok(PetReport {
        followed_m,
        at_heel_m,
        fetched_from_m: ran_m,
        moved_while_staying_m,
        deepest_water_m: calm.deepest_water_m,
        rode_m,
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn the_dog_follows_sits_stays_waits_rides_and_cowers() {
        let report = check_pet(Box::new(NullPhysics::new())).unwrap();
        assert!(report.followed_m > 30.0, "{report:?}");
    }
}
