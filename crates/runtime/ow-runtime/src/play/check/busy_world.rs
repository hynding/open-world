//! Many things are broken in the world of a server, and a tree burns.
//!
//! Ada and Bo come into a world in which an earthquake left thousands of things broken. They
//! are told of all of it once. Then a tree is set alight, and as it burns they are told of that
//! tree and not of everything again. Cy comes in later, and holds the same as the others.

use super::together::{Table, table_on};
use super::{Coast, expect};
use crate::LightPlayer;
use crate::play::Ignite;
use ow_destruction::{Condition, DamageBook, ObjectKey, ObjectKind};
use ow_geo::TileId;
use ow_port_physics::PhysicsPort;
use ow_session::{MessageKind, SaveGame};
use ow_weather::WeatherKind;

/// How far north of the start the trees are, in metres.
const GROVE_NORTH_M: f64 = 70.0;
/// How many houses somewhere else on the map are damaged, and on how many tiles.
const DAMAGED: u32 = 3_000;
const DAMAGED_TILES: u32 = 30;
/// How many seconds are played while the tree burns.
const BURNS_S: f64 = 8.0;
/// The most that a step of the fire may take of a line, in bytes.
const MOST_A_CHANGE_BYTES: u64 = 400;
const FRAME_S: f64 = 1.0 / 60.0;

/// What the check of a world with much damage in it found.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BusyWorldReport {
    /// What the whole record took, in bytes.
    pub whole_bytes: u64,
    /// The most that a player was sent of it while a tree burned, in bytes.
    pub changes_bytes: u64,
}

fn shaken() -> DamageBook {
    let mut book = DamageBook::new();
    for index in 0..DAMAGED {
        let mut state = Condition::AS_BUILT;
        state.hit(0.3);
        let tile = TileId {
            level: 15,
            x: 9_000 + index % DAMAGED_TILES,
            y: 22_000,
        };
        book.set(tile, ObjectKey::new(ObjectKind::Building, index), state);
    }
    book
}

fn play(table: &mut Table, players: &mut [LightPlayer], seconds: f64) {
    for _ in 0..(seconds / FRAME_S) as u32 {
        table.step();
        for player in &mut *players {
            player.frame(FRAME_S);
        }
    }
}

fn comes(table: &mut Table, players: &mut Vec<LightPlayer>, name: &str) -> Result<(), String> {
    let net = Box::new(table.hub.join());
    players.push(LightPlayer::new(net, name, 40 + players.len() as u64));
    for _ in 0..60 {
        play(table, players, 0.5);
        if (players.last()).is_some_and(|player| player.in_world_s().is_some()) {
            return Ok(());
        }
    }
    Err(format!("{name} did not come into the world"))
}

/// Whether all of them were told the same of everything that is the same for all.
fn agree(players: &[LightPlayer]) -> Result<(), String> {
    let Some((first, others)) = players.split_first() else {
        return Ok(());
    };
    let told = first.told();
    expect(told.contains_key(&MessageKind::Damage), || {
        "nobody was told what is broken".to_owned()
    })?;
    for (number, other) in others.iter().enumerate() {
        let theirs = other.told();
        if theirs != told {
            return Err(format!(
                "player {} was told {theirs:?} and the first {told:?}",
                number + 2
            ));
        }
    }
    Ok(())
}

/// Plays it on `physics`, or says what went wrong.
pub fn check_busy_world(physics: Box<dyn PhysicsPort>) -> Result<BusyWorldReport, String> {
    let mut coast = Coast::new()?;
    coast.grove_north_m = Some(GROVE_NORTH_M);
    let mut table = table_on(&coast, physics, |config| {
        config.load = Some(SaveGame {
            damage: shaken(),
            is_a_servers: true,
            ..SaveGame::default()
        });
        let fair = f64::from(WeatherKind::SantaAna.number());
        let _ = config.rules.set("weather.fixed", fair);
    })?;
    let mut players = Vec::new();
    comes(&mut table, &mut players, "Ada")?;
    comes(&mut table, &mut players, "Bo")?;
    play(&mut table, &mut players, 2.0);
    agree(&players)?;
    let bytes_of = |player: &LightPlayer, kind: MessageKind| {
        let name = format!("{kind:?}");
        let bytes = player.measures().bytes_by_kind.get(&name);
        bytes.copied().unwrap_or_default()
    };
    let whole_bytes = (players.iter())
        .map(|player| bytes_of(player, MessageKind::Damage))
        .max()
        .unwrap_or_default();
    expect(whole_bytes > u64::from(DAMAGED) * 4, || {
        "what the earthquake left is not in what players were told".to_owned()
    })?;
    for player in &mut players {
        player.count_anew();
    }
    let at = coast.place(0.0, GROVE_NORTH_M);
    let world = table.server.world_mut();
    world.insert_resource(Ignite { at, within_m: 12.0 });
    play(&mut table, &mut players, BURNS_S);
    agree(&players)?;
    let changes_bytes = (players.iter())
        .map(|player| bytes_of(player, MessageKind::DamageChanges))
        .max()
        .unwrap_or_default();
    expect(changes_bytes > 0, || {
        "nobody was told that a tree burns".to_owned()
    })?;
    for player in &players {
        expect(bytes_of(player, MessageKind::Damage) == 0, || {
            "all that is broken was told again because a tree burns".to_owned()
        })?;
    }
    let most = (BURNS_S / FRAME_S) as u64 * MOST_A_CHANGE_BYTES;
    if changes_bytes > most {
        return Err(format!("{changes_bytes} bytes were told of one fire"));
    }
    comes(&mut table, &mut players, "Cy")?;
    play(&mut table, &mut players, 2.0);
    agree(&players)?;
    Ok(BusyWorldReport {
        whole_bytes,
        changes_bytes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_changes_is_told_without_what_does_not() {
        let report = check_busy_world(Box::new(ow_null::NullPhysics::new())).unwrap();
        assert!(report.changes_bytes < report.whole_bytes, "{report:?}");
    }
}
