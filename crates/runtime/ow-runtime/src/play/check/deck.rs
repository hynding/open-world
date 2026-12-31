//! The headless check of standing on a deck with room under it.
//!
//! The made-up coast has a wide deck over the start, as a pier has over
//! the sand. Someone who starts there without a word about the deck is put
//! under it. Someone whose start names the deck's height is put on top,
//! with their car, and is on top again when the session is saved and
//! carried on from the save. A friend who joins them there starts beside them, not under them.

use super::together::{Table, table_on};
use super::{Coast, DECK_M, LAND_M, Session, expect, lock};
use crate::{HouseInvitation, Secrets};
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, SaveGame, invitation_of};

/// How far a height may be from what it should be, in metres.
const HEIGHT_SLACK_M: f64 = 0.3;

/// The height of a deck that leaves too little room to stand under it, in metres above the
/// ellipsoid.
const LOW_DECK_M: f64 = LAND_M + 1.7;

/// What the check of decks measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DeckReport {
    /// How high someone stood whose start did not name the deck, in
    /// metres above the ellipsoid.
    pub under_m: f64,
    /// How high someone stood whose start named it, in metres above the
    /// ellipsoid. On an adapter without collisions there is no deck, and
    /// this is the ground.
    pub on_m: f64,
    /// How high someone stood where the deck was too low to stand under, in metres above the
    /// ellipsoid.
    pub low_m: f64,
    /// How high they stood in the session carried on from the save, in
    /// metres above the ellipsoid.
    pub again_m: f64,
    /// How high a friend who joined them by their invitation stood, in metres above the
    /// ellipsoid.
    pub friend_m: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

fn saved(session: &Session) -> Result<SaveGame, String> {
    session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<SaveGame>())
        .cloned()
        .ok_or_else(|| "the session keeps no save".to_owned())
}

/// How near a friend somebody who joins them on a deck is put, in metres.
const BESIDE_M: f64 = 3.0;

/// Has somebody start on a deck and a friend join them by their invitation. Gives how high the
/// friend stands, in metres above the ellipsoid, and how many frames it took.
fn friend_joins(physics: Box<dyn PhysicsPort>, coast: &Coast) -> Result<(f64, u32), String> {
    let mut table = table_on(coast, physics, |config| config.deck_m = Some(DECK_M))?;
    let world = table.server.world_mut();
    world.insert_resource(Secrets(
        (1..=8_u128).map(|number| number * 0x9e37_79b9).collect(),
    ));
    world.insert_resource(HouseInvitation(invitation_of(7)));
    let invitation = |table: &Table| table.seats[0].client.session().group.invitation.clone();
    table.sit_as("Ada", 22);
    table.until("Ada standing on the deck", 30.0, |table| {
        table.everyone_sees(0) && !invitation(table).is_empty()
    })?;
    table.run(1.0);
    let hers = invitation(&table);
    table.sit_as("Bo", 23);
    table.seats[1].client.set_invitation(&hers);
    table.until("Bo standing near by", 30.0, |table| table.everyone_sees(1))?;
    table.run(1.0);
    let place = |seat: usize| {
        lock(&table.seats[seat].shared)
            .followed
            .ok_or("somebody is nowhere")
    };
    let apart_m = place(0)?.to_ecef().distance(place(1)?.to_ecef());
    let height_m = place(1)?.height_m;
    expect(apart_m < BESIDE_M, || {
        format!("a friend who joins starts {apart_m:.1} m away, at {height_m:.1} m")
    })?;
    Ok((height_m, table.frames))
}

/// Starts under and on a deck on `physics`, saves and loads, and reports
/// how high the player stood each time, or says what went wrong.
pub fn check_deck(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<DeckReport, String> {
    let coast = || -> Result<Coast, String> {
        let mut coast = Coast::new()?;
        coast.deck_north_m = Some(0.0);
        Ok(coast)
    };
    let solid = physics().capabilities().collisions;
    let want_m = if solid { DECK_M } else { LAND_M };
    let near = |what: &str, height_m: f64, want_m: f64| {
        expect((height_m - want_m).abs() < HEIGHT_SLACK_M, || {
            format!("{what} stands at {height_m:.2} m, not {want_m:.2} m")
        })
    };
    // Under a deck this low nobody could stand, as where a road comes to the end of its bridge.
    let mut low = coast()?;
    low.deck_top_m = LOW_DECK_M;
    let mut session = Session::start(physics(), low, |_| {})?;
    session.until("standing on a low deck", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    let low_m = session.run("standing still", 2.0)?.height_m;
    near(
        "someone who starts where a deck is too low to stand under",
        low_m,
        if solid { LOW_DECK_M } else { LAND_M },
    )?;
    let mut frames = session.frames;
    let mut stand = |adjust: &dyn Fn(&mut super::PlayConfig)| -> Result<(f64, SaveGame), String> {
        let mut session = Session::start(physics(), coast()?, |config| adjust(config))?;
        session.until("standing on something", 20.0, |m| {
            m.activity == PlayerActivity::OnFoot
        })?;
        let stood = session.run("standing still", 2.0)?;
        frames += session.frames;
        Ok((stood.height_m, saved(&session)?))
    };

    let (under_m, _) = stand(&|_| {})?;
    near("someone who starts under the deck", under_m, LAND_M)?;

    let (on_m, save) = stand(&|config| config.deck_m = Some(DECK_M))?;
    near("someone who starts on the deck", on_m, want_m)?;
    let car_m = save
        .car
        .and_then(|car| car.height_m)
        .ok_or("the save does not say how high the car is")?;
    near("their car", car_m, want_m)?;

    let read = SaveGame::decode(&save.encode()).map_err(|error| error.to_string())?;
    let (again_m, again) = stand(&|config| config.load = Some(read.clone()))?;
    near("someone who carries on from there", again_m, want_m)?;
    let car_m = again
        .car
        .and_then(|car| car.height_m)
        .ok_or("the second save does not say how high the car is")?;
    near("their car, carried on,", car_m, want_m)?;

    let mut friend_m = LAND_M;
    if solid {
        let (height_m, took) = friend_joins(physics(), &coast()?)?;
        near("a friend who joins them", height_m, want_m)?;
        friend_m = height_m;
        frames += took;
    }

    Ok(DeckReport {
        under_m,
        on_m,
        low_m,
        again_m,
        friend_m,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_start_and_a_save_keep_to_the_ground_where_nothing_is_solid() {
        let report = check_deck(|| Box::new(NullPhysics::new())).unwrap();
        assert!((report.on_m - LAND_M).abs() < HEIGHT_SLACK_M, "{report:?}");
    }
}
