//! The headless checks of places that players build while the world runs.
//!
//! A player puts up a place with a wall and somebody to talk to, is held up by the wall, hears
//! what the other has to say, takes the wall away and walks on. The recording of all that plays
//! back to the same world. In a second check two players share a server: one puts a place up,
//! the other sees it and may not take it down, and whoever comes later is told of it too. In a
//! third a player moves a house of the map out of their way and has it back.

use super::replay::replay;
use super::together::{Table, table};
use super::{Coast, LEVEL, SAPLINGS_EAST_M, Session, coast_height_m, expect, lock};
use crate::PutUpPlaces;
use crate::play::building::{put_of, without};
use crate::play::{PlaceWatch, Recording};
use ow_built::{Added, Building, BuiltTile, Changes, GeoPoint, MapThing, Shell, TakenKind};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_mods::{Content, Does, Layout, Put};
use ow_null::NullScript;
use ow_port_net::Delivery;
use ow_port_physics::PhysicsPort;
use ow_session::{PlaceAsk, PlayerActivity};
use std::sync::Arc;

/// Where the wall is and where somebody stands: metres east and north of where the session
/// starts.
const WALL_AT_M: (f64, f64) = (0.0, 9.0);
const PERSON_AT_M: (f64, f64) = (1.5, 7.0);
const BENCH_AT_M: (f64, f64) = (6.0, 7.0);
/// How far from the middle of the wall it may hold somebody.
const HELD_OFF_M: std::ops::Range<f64> = 0.1..1.2;
/// How far north of the start the house is that is moved, and where to, in metres.
const HOUSE_NORTH_M: (f64, f64) = (18.0, 48.0);
/// How far from its middle its walls are, with room for whoever walks into them, in metres.
const HOUSE_REACH_M: f64 = 8.0;
/// How long an answer may take, in seconds.
const ANSWER_S: f64 = 5.0;

/// What the check of a place that is built while the world runs measured.
#[derive(Debug, Clone, PartialEq)]
pub struct BuiltReport {
    /// How far from the middle of the wall the player was held, in metres. `None` where the
    /// physics has no shapes to be held by.
    pub held_off_m: Option<f64>,
    /// How many ticks the recording that was played back has.
    pub ticks: usize,
}

fn put(coast: &Coast, content: Content, (east_m, north_m): (f64, f64)) -> Put {
    let at = coast.place(east_m, north_m);
    Put {
        content,
        at_deg: (at.latitude_rad.to_degrees(), at.longitude_rad.to_degrees()),
        facing_deg: 180.0,
        raised_m: 0.0,
        sized: 1.0,
        color: None,
    }
}

/// A place as somebody would build it.
fn yard(coast: &Coast) -> Result<Layout, String> {
    let mut layout = Layout::new("My yard", "Ada");
    let rosa = Content::Person {
        name: layout.free_name("Rosa"),
        does: Does::Stands,
        looks: 5,
        says: vec!["Mind the wall.".to_owned(), "Lovely day.".to_owned()],
    };
    for it in [
        put(coast, Content::Thing("wall".to_owned()), WALL_AT_M),
        put(coast, Content::Thing("bench".to_owned()), BENCH_AT_M),
        put(coast, rosa, PERSON_AT_M),
    ] {
        layout.add(it).map_err(|error| error.words().to_owned())?;
    }
    Ok(layout)
}

fn ask(session: &mut Session, ask: &PlaceAsk) -> Result<(), String> {
    let client = session.simulation.client_mut().ok_or("no client half")?;
    let net = &mut client.ports_mut().net;
    net.broadcast(Delivery::ReliableOrdered, ask.encode())
        .map_err(|error| error.to_string())
}

fn watch(session: &Session) -> PlaceWatch {
    let world = session.simulation.server().map(|server| server.world());
    let watch = world.and_then(|world| world.resource::<PlaceWatch>());
    watch.copied().unwrap_or_default()
}

/// Has a player build on `physics` where they stand, and plays the recording back.
pub fn check_built(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<BuiltReport, String> {
    let coast = Coast::new()?;
    let mut layout = yard(&coast)?;
    let adapter = physics();
    let can = adapter.capabilities();
    let solid = can.shape_casts && can.triangle_meshes;
    let mut session = Session::start(adapter, Coast::new()?, |config| config.record = true)?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;

    // What is no place leaves everything as it was, and is said to be none.
    let bad = "mod a\ntitle A\nversion 1\nfor 1\nscript\nfn start() {}\nend script\n";
    ask(&mut session, &PlaceAsk::Put(bad.to_owned()))?;
    session.run("a mod being refused", 0.5)?;
    expect(watch(&session) == PlaceWatch::default(), || {
        format!("a mod with a script was put up: {:?}", watch(&session))
    })?;
    let said = lock(&session.shared).place_news.clone();
    expect(
        said.iter().any(|it| it.contains("more than a place")),
        || format!("the player was told {said:?}"),
    )?;

    ask(&mut session, &PlaceAsk::Put(layout.to_text()))?;
    session.run("the place being put up", 0.5)?;
    let up = watch(&session);
    expect((up.up, up.standing, up.people) == (1, 2, 1), || {
        format!("the place does not stand: {up:?}")
    })?;
    {
        let here = &lock(&session.shared).mods;
        let place = here.up.values().next();
        let is_told = place
            .is_some_and(|it| it.put.own && it.put.shown.title == "My yard" && it.feet.len() == 2);
        expect(here.up.len() == 1 && is_told, || {
            format!("the client was told {:?}", here.up)
        })?;
    }

    session.set(|input| {
        input.heading_rad = 0.0;
        input.forward = 1.0;
    });
    let stopped = session.run("walking at the wall", 8.0)?;
    let off_m = WALL_AT_M.1 - stopped.north_m;
    expect(!solid || HELD_OFF_M.contains(&off_m), || {
        format!("the wall did not hold the player: {off_m:.2} m from it")
    })?;
    if !solid {
        session.set(|input| input.forward = -1.0);
        session.until("walking back", 20.0, |m| m.north_m < PERSON_AT_M.1)?;
    }
    session.set(|input| input.forward = 0.0);
    session.run("standing beside somebody", 0.5)?;
    let prompt = session.status().prompt;
    expect(prompt == "Press E to talk to Rosa", || {
        format!("nobody is there to talk to: {prompt:?}")
    })?;
    for line in ["Rosa: Mind the wall.", "Rosa: Lovely day."] {
        session.set(|input| input.use_presses += 1);
        session.run("talking", 0.3)?;
        let prompt = session.status().prompt;
        expect(prompt == line, || format!("they were told {prompt:?}"))?;
    }

    // Without the wall the way is free, and the rest is as it was.
    layout.take_away(0);
    ask(&mut session, &PlaceAsk::Put(layout.to_text()))?;
    session.run("the wall going", 0.3)?;
    let up = watch(&session);
    expect((up.up, up.standing, up.people) == (1, 1, 1), || {
        format!("the rest of the place does not stand: {up:?}")
    })?;
    session.set(|input| input.forward = 1.0);
    session.until("walking where the wall was", 10.0, |m| {
        m.north_m > WALL_AT_M.1 + 2.0
    })?;
    session.set(|input| input.forward = 0.0);
    ask(&mut session, &PlaceAsk::TakeDown(1))?;
    session.run("the place going", 1.0)?;
    expect(
        watch(&session).up == 0
            && watch(&session).people == 0
            && lock(&session.shared).mods.up.is_empty(),
        || format!("something of the place is left: {:?}", watch(&session)),
    )?;

    let recording = session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<Recording>())
        .cloned()
        .ok_or("the session kept no recording")?;
    expect(recording.places.len() == 3, || {
        format!("{} changes were recorded", recording.places.len())
    })?;
    let outcome = replay(&recording, &coast, physics(), Box::new(NullScript::new()))?;
    expect(outcome.matched(), || {
        format!("the recording does not play back: {outcome:?}")
    })?;
    Ok(BuiltReport {
        held_off_m: solid.then_some(off_m),
        ticks: recording.ticks.len(),
    })
}

fn send(table: &mut Table, seat: usize, ask: &PlaceAsk) -> Result<(), String> {
    let seat = table.seats.get_mut(seat).ok_or("nobody sits there")?;
    let net = &mut seat.client.ports_mut().net;
    (net.broadcast(Delivery::ReliableOrdered, ask.encode())).map_err(|error| error.to_string())
}

/// Asks and waits for the words of the answer.
fn answer(table: &mut Table, seat: usize, ask: &PlaceAsk) -> Result<String, String> {
    // Nobody asks twice in a second.
    table.run(1.2);
    if let Some(seat) = table.seats.get_mut(seat) {
        lock(&seat.shared).place_news.clear();
    }
    send(table, seat, ask)?;
    let told = |table: &Table| {
        let seat = table.seats.get(seat)?;
        lock(&seat.shared).place_news.last().cloned()
    };
    table.until("an answer", ANSWER_S, |table| told(table).is_some())?;
    told(table).ok_or_else(|| "no answer".to_owned())
}

/// Has two players share a server on `physics`, where one puts a place up, and a third come
/// later. Returns what the first was told of it.
pub fn check_built_together(physics: Box<dyn PhysicsPort>) -> Result<String, String> {
    let coast = Coast::new()?;
    let layout = yard(&coast)?;
    let mut table = table(physics, |_| {})?;
    table.sit_as("Ada", 11);
    table.sit_as("Bo", 12);
    table.until("both standing in the world", 30.0, |table| {
        table.everyone_sees(1)
    })?;
    let said = answer(&mut table, 0, &PlaceAsk::Put(layout.to_text()))?;
    expect(said == "My yard is up for everybody here", || {
        format!("Ada was told {said:?}")
    })?;
    let up = |table: &Table, seat: usize| {
        let seat = table.seats.get(seat)?;
        let up = &seat.client.session().mods.up;
        let it = up.values().next()?;
        (it.feet.len() == 2).then(|| (it.put.number, it.put.by.clone(), it.put.own))
    };
    table.until("both seeing it", ANSWER_S, |table| {
        (0..2).all(|seat| up(table, seat).is_some())
    })?;
    table.sit_as("Cy", 13);
    table.until("the third seeing it", 30.0, |table| up(table, 2).is_some())?;
    let owns = [0, 1, 2].map(|seat| up(&table, seat));
    expect(
        owns.iter().flatten().all(|it| it.1 == "Ada")
            && owns
                .iter()
                .flatten()
                .map(|it| it.2)
                .eq([true, false, false]),
        || format!("the players were told {owns:?}"),
    )?;
    // Whoever builds sends faster than the server takes it: the last is what counts.
    let mut changed = yard(&coast)?;
    for east_m in [8.0, 9.0, 10.0] {
        let bench = Content::Thing("bench".to_owned());
        (changed.add(put(&coast, bench, (east_m, 7.0)))).map_err(|error| error.words())?;
        send(&mut table, 0, &PlaceAsk::Put(changed.to_text()))?;
    }
    let things = changed.puts().len();
    table.until("the last of what was sent", ANSWER_S, |table| {
        (0..3).all(|seat| {
            let up = table
                .seats
                .get(seat)
                .map(|seat| &seat.client.session().mods.up);
            up.and_then(|up| up.values().next()).is_some_and(|it| {
                let shown = &it.put.shown.things;
                shown.places.len() + shown.people.len() == things
            })
        })
    })?;
    let told = (table.seats.first()).and_then(|seat| lock(&seat.shared).place_news.last().cloned());
    expect(told.as_ref() == Some(&said), || {
        format!("Ada was told {told:?} as she built on")
    })?;
    let number = owns[1].as_ref().map_or(0, |it| it.0);
    let words = answer(&mut table, 1, &PlaceAsk::TakeDown(number))?;
    expect(words.starts_with("Only whoever"), || {
        format!("Bo was told {words:?} for taking it down")
    })?;
    answer(&mut table, 0, &PlaceAsk::TakeDown(number))?;
    table.until("the place going", ANSWER_S, |table| {
        (0..3).all(|seat| up(table, seat).is_none())
    })?;
    let list = table.server.world().resource::<PutUpPlaces>();
    expect(list.is_some_and(|list| list.0.is_empty()), || {
        "the server still holds it".to_owned()
    })?;
    Ok(said)
}

/// The place of somebody who moved the house that is in the way north.
fn house_moved(coast: &Coast) -> Result<Layout, String> {
    let from = coast.place(SAPLINGS_EAST_M, HOUSE_NORTH_M.0);
    let id = TileId::containing(LEVEL, from.latitude_rad, from.longitude_rad);
    // As it is read.
    let tile = BuiltTile::decode(&coast.built_on(id).encode()).map_err(|it| it.to_string())?;
    let number = tile.buildings.len().saturating_sub(1);
    let known_at = tile.buildings.get(number).and_then(Building::known_at);
    let shell = Shell::of(&tile.buildings, &tile.places, number as u32);
    let ((shell, _), known_at) = shell.zip(known_at).ok_or("the house cannot be moved")?;
    let ground_m = |at: GeoPoint| {
        let at = Geodetic::from_degrees(at.latitude_deg, at.longitude_deg, 0.0);
        let start = LocalFrame::at(coast.start);
        Some(coast_height_m(-start.to_local(at.to_ecef()).z))
    };
    let to = coast.place(SAPLINGS_EAST_M, HOUSE_NORTH_M.1);
    let to = GeoPoint::new(to.longitude_deg(), to.latitude_deg());
    let (shell, base_m) = (shell.on_ground(to, 0.0, &ground_m)).ok_or("there is no ground")?;
    let mut layout = Layout::new("Room for a square", "Ada");
    let added = Added {
        thing: MapThing::Building(Arc::new(shell)),
        at: to,
        base_m,
        facing_rad: 0.0,
    };
    (layout.add_all([without(TakenKind::Building, known_at), put_of(&added)]))
        .map_err(|error| error.words().to_owned())?;
    Ok(layout)
}

/// Has a player walk at a house of the map on `physics`, move it out of their way, walk to where
/// it stands now, and take the place down again. Plays the recording back.
pub fn check_map_changed(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<(), String> {
    let coast = || -> Result<Coast, String> {
        let mut coast = Coast::new()?;
        coast.cabin_north_m = Some(HOUSE_NORTH_M.0);
        Ok(coast)
    };
    let layout = house_moved(&coast()?)?;
    let adapter = physics();
    let can = adapter.capabilities();
    let solid = can.shape_casts && can.triangle_meshes;
    let mut session = Session::start(adapter, coast()?, |config| config.record = true)?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    let is_before =
        |north_m: f64, house_m: f64| north_m < house_m && north_m > house_m - HOUSE_REACH_M;
    session.set(|input| {
        input.heading_rad = 0.0;
        input.forward = 1.0;
    });
    if solid {
        let stopped = session.run("walking at the house", 14.0)?;
        expect(is_before(stopped.north_m, HOUSE_NORTH_M.0), || {
            format!(
                "the house did not hold the player: {:.1} m north",
                stopped.north_m
            )
        })?;
    }
    session.set(|input| input.forward = 0.0);
    ask(&mut session, &PlaceAsk::Put(layout.to_text()))?;
    session.run("the house being moved", 1.0)?;
    let told = lock(&session.shared).mods.map_changes();
    // Who has the shops of the map is told besides.
    let asked = Changes {
        lets: told.lets.clone(),
        ..layout.changes()
    };
    expect(told == asked, || format!("the client was told of {told:?}"))?;
    session.set(|input| input.forward = 1.0);
    session.until("walking where the house was", 30.0, |m| {
        m.north_m > HOUSE_NORTH_M.0 + HOUSE_REACH_M
    })?;
    if solid {
        let stopped = session.run("walking at where it is now", 20.0)?;
        expect(is_before(stopped.north_m, HOUSE_NORTH_M.1), || {
            format!(
                "nothing stands where it was put: {:.1} m north",
                stopped.north_m
            )
        })?;
    }
    ask(&mut session, &PlaceAsk::TakeDown(1))?;
    session.until("walking on", 30.0, |m| {
        m.north_m > HOUSE_NORTH_M.1 + HOUSE_REACH_M
    })?;
    session.set(|input| input.forward = 0.0);
    let recording = session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<Recording>())
        .cloned()
        .ok_or("the session kept no recording")?;
    let outcome = replay(
        &recording,
        &coast()?,
        physics(),
        Box::new(NullScript::new()),
    )?;
    expect(outcome.matched(), || {
        format!("the recording does not play back: {outcome:?}")
    })?;
    // On a server that lets nobody but moderators change the map nothing comes of it.
    let mut table = table(physics(), |config| {
        let _ = config.rules.set("session.places_take", 0.0);
    })?;
    table.sit_as("Ada", 11);
    table.until("standing in the world", 30.0, |table| {
        table.everyone_sees(0)
    })?;
    let said = answer(&mut table, 0, &PlaceAsk::Put(layout.to_text()))?;
    expect(said.contains("more of the map"), || {
        format!("Ada was told {said:?}")
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_place_is_put_up_changed_and_taken_down_while_somebody_plays() {
        check_built(|| Box::new(NullPhysics::new())).unwrap();
    }

    #[test]
    fn a_house_of_the_map_is_moved_while_somebody_plays() {
        check_map_changed(|| Box::new(NullPhysics::new())).unwrap();
    }

    #[test]
    fn a_place_somebody_puts_up_is_there_for_everybody() {
        check_built_together(Box::new(NullPhysics::new())).unwrap();
    }
}
