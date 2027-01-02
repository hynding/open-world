//! A test that players see each other look as each of them chose to.

use super::together::{Table, table};
use ow_mods::{Files, Mod};
use ow_null::NullPhysics;
use ow_session::{Appearance, Feature, Guise};

/// How long a choice may take to be seen by somebody else, in seconds.
const SEEN_IN_S: f64 = 3.0;

/// How one player looks on the screen of another, with the colour of what they wear.
fn seen(table: &Table, player: usize, by: usize) -> Option<(Guise, [f32; 4])> {
    let id = table.seats.get(player)?.client.status()?.follow?;
    let snapshot = table.seats.get(by)?.client.snapshot();
    let entity = snapshot.entities.iter().find(|entity| entity.id == id)?;
    match entity.appearance {
        Appearance::Figure { color, .. } => Some((entity.guise?, color)),
        _ => None,
    }
}

#[test]
fn players_see_each_other_as_each_chose_to_look() {
    let mut table = table(Box::new(NullPhysics::new()), |_| {}).unwrap();
    table.sit_as("Ada", 11);
    table.sit_as("Bo", 12);
    table
        .until("both standing in the world", 30.0, |table| {
            table.everyone_sees(1)
        })
        .unwrap();
    // Without a choice they look like nobody but themselves, the same to both.
    let own = [0, 1].map(|seat: usize| table.seats[seat].client.own_look());
    assert_ne!(own[0], own[1]);
    table
        .until("their own looks being seen", SEEN_IN_S, |table| {
            (0..2).all(|player| {
                (0..2).all(|by| seen(table, player, by).is_some_and(|it| it.0 == own[player]))
            })
        })
        .unwrap();

    let color = (own[0].kind(Feature::TopColor) + 1) % Feature::TopColor.kinds();
    let chosen = own[0]
        .with(Feature::TopColor, color)
        .with(Feature::Hat, 1)
        .with(Feature::Girth, 0);
    let client = &mut table.seats[0].client;
    let settings = crate::Settings {
        look: Some(chosen),
        ..client.settings().clone()
    };
    client.set_settings(settings);
    let [red, green, blue] = chosen.top_color().unwrap();
    table
        .until("the choice being seen", SEEN_IN_S, |table| {
            seen(table, 0, 1) == Some((chosen, [red, green, blue, 1.0]))
        })
        .unwrap();
    assert_eq!(seen(&table, 1, 0).unwrap().0, own[1], "the other as before");
}

#[test]
fn players_look_like_characters_that_the_world_has() {
    let text = "mod zoo\ntitle Zoo\nversion 1\nfor 1\nfile cat.vrm\n\
                character lion cat.vrm\ncharacter cat cat.vrm\n";
    let mut zoo = Mod::parse(text).unwrap();
    // A server looks no further into it than this.
    zoo.bring(Files::from([("cat.vrm".to_owned(), b"glTF"[..].into())]))
        .unwrap();
    let mut table = table(Box::new(NullPhysics::new()), |config| {
        config.mods = vec![zoo];
    })
    .unwrap();
    table.sit_as("Ada", 11);
    table.sit_as("Bo", 12);
    table
        .until("both standing in the world", 30.0, |table| {
            table.everyone_sees(1)
        })
        .unwrap();
    for (key, number) in [
        ("zoo/cat", Some(1)),
        ("zoo/dog", None),
        ("zoo/lion", Some(0)),
    ] {
        let client = &mut table.seats[0].client;
        let settings = crate::Settings {
            character: Some(key.to_owned()),
            ..client.settings().clone()
        };
        client.set_settings(settings);
        assert_eq!(client.own_look().figure(), number, "{key}");
        table
            .until("the character being seen", SEEN_IN_S, |table| {
                seen(table, 0, 1).is_some_and(|(guise, _)| guise.figure() == number)
            })
            .unwrap();
    }
    assert_eq!(seen(&table, 1, 0).unwrap().0.figure(), None);
}
