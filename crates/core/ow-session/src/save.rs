//! A saved game: what must be kept to carry on a session another day.

use crate::bridges::{read_spans, write_spans};
use crate::company::{KeptCompanion, read_company, write_company};
use crate::craft::{KeptCraft, MAX_KEPT_CRAFTS, read_crafts, write_crafts};
use crate::errand::{KeptErrand, read_errand, write_errand};
use crate::fit::{CarFit, read_dirt, read_parts, write_dirt, write_parts};
use crate::growing::{read_garden, write_garden};
use crate::home::{KeptHome, read_homes, write_homes};
use crate::lasting::{
    KeptBearing, KeptMark, KeptPet, KeptPlayer, MAX_KEPT_PLAYERS, read_bearing, read_dog,
    read_fate, read_marks, read_pets, read_players, read_stunts, write_bearing, write_fate,
    write_marks, write_pets, write_players, write_stunts,
};
use crate::look::CarLook;
use crate::mission::{KeptMissions, read_missions, write_missions};
use crate::opinion::{KeptMeeting, read_met, read_regard, write_met, write_regard};
use crate::stow::{KeptThing, read_stolen, read_stowed, write_stolen, write_stowed};
use crate::structure::{KeptStructure, read_structures, write_structures};
use crate::supply::{KeptFault, read_faults, write_faults};
use crate::taken::{KeptTaken, read_taken, write_taken};
use crate::trade::{KeptWork, read_work, write_work};
use ow_destruction::{DamageBook, DamageError};
use ow_wire::{ByteReader, ByteWriter, WireError};

const SAVE_MAGIC: [u8; 4] = *b"OWSV";
/// The version written after the magic of a save.
pub const SAVE_FORMAT_VERSION: u32 = 26;
/// The first version that says which bridges are down.
const BRIDGES_SINCE: u32 = 24;
/// The first version that says what is stolen and what lies in the boots of cars.
const STOWED_SINCE: u32 = 24;
/// The first version that says what was noted in the missions somebody has been through.
const NOTES_SINCE: u32 = 25;
/// The first version that says who has met somebody.
const MET_SINCE: u32 = 26;
/// The oldest version of a save that is still read.
const OLDEST_SAVE_VERSION: u32 = 1;
/// The most kinds of thing a save's belongings may list.
const MAX_STACKS: usize = 4_096;
/// The most cars besides the first a save may hold.
pub const MAX_OTHER_CARS: usize = 128;
/// The least bytes one of them takes: its place, its heading, its health, two
/// bytes for what may not be known, and its tank and parts.
const LEAST_CAR_BYTES: usize = 37;
/// The least bytes one kind of belonging takes.
const LEAST_STACK_BYTES: usize = 2;
/// The most lives a save says have ended, the last ones.
pub const MAX_ENDED_LIVES: usize = 1_024;
/// The bytes the number of a life takes.
const LIFE_BYTES: usize = 4;
/// The least bytes the name of one thing in use takes.
const LEAST_NAME_BYTES: usize = 1;

/// The player's car as it was when the game was saved.
#[derive(Debug, Clone, PartialEq)]
pub struct SavedCar {
    /// The car's latitude, in radians.
    pub latitude_rad: f64,
    /// The car's longitude, in radians.
    pub longitude_rad: f64,
    /// How high the ground or the deck under its wheels is, in metres
    /// above the ellipsoid. `None` in a save from before heights were kept.
    pub height_m: Option<f64>,
    /// The compass direction the car faces, in radians.
    pub heading_rad: f64,
    /// The share of its strength the car has left, 0 to 1.
    pub health: f32,
    /// What colour it is. `None` in a save from before that was kept.
    pub look: Option<CarLook>,
    /// What is in its tank and what has been fitted. As made in a save from
    /// before that was kept.
    pub fit: CarFit,
    /// What lies in its boot. Nothing in a save from before that was kept.
    pub boot: Vec<KeptThing>,
}

impl SavedCar {
    fn is_sound(&self) -> bool {
        self.latitude_rad.abs() <= std::f64::consts::FRAC_PI_2
            && self.longitude_rad.abs() <= std::f64::consts::PI
            && self.heading_rad.is_finite()
            && (0.0..=1.0).contains(&self.health)
    }
}

/// A session as it was when it was saved.
///
/// It holds the player and what has changed in the world. Everything
/// else (the ground, the buildings as built, the weather of a moment) is
/// made again from the tiles, the seed and the clock.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SaveGame {
    /// The moment in the world, in seconds since 1970 UTC.
    pub world_seconds: f64,
    /// The seed of the weather.
    pub weather_seed: u64,
    /// The world state the session stands on.
    pub state: String,
    /// The player's latitude, in radians.
    pub latitude_rad: f64,
    /// The player's longitude, in radians.
    pub longitude_rad: f64,
    /// How high the player's feet are, in metres above the ellipsoid.
    /// `None` in a save from before heights were kept.
    pub height_m: Option<f64>,
    /// The compass direction the player faces, in radians.
    pub facing_rad: f64,
    /// The player's health, 0 to 1.
    pub health: f32,
    /// The player's money, in cents.
    pub money_cents: i64,
    /// What the player carries: each kind of thing and how many.
    pub belongings: Vec<(String, u32)>,
    /// How many of those things belong to somebody else. Empty in a save from before that
    /// was kept.
    pub stolen: Vec<(String, u32)>,
    /// Which of those things they wear and hold. Empty in a save from
    /// before that was kept.
    pub in_use: Vec<String>,
    /// The errand they are on, if any. `None` in a save from before errands
    /// were kept.
    pub errand: Option<KeptErrand>,
    /// What people think of them: the number each is known by, and from -1
    /// for the worst to 1. Empty in a save from before that was kept.
    pub regard: Vec<(u64, f32)>,
    /// Who has met them, and when that was last. Empty in a save from before that was kept.
    pub met: Vec<KeptMeeting>,
    /// The houses they own. Empty in a save from before that was kept.
    pub homes: Vec<KeptHome>,
    /// The people they have hired who are with them. Empty in a save from
    /// before that was kept.
    pub company: Vec<KeptCompanion>,
    /// Everything in the world that is not as built.
    pub damage: DamageBook,
    /// The player's car, or `None` in a save from before cars were kept:
    /// the car is then parked afresh beside the player.
    pub car: Option<SavedCar>,
    /// The other cars that are theirs: by the houses they own, near them, and
    /// where they left them. Empty in a save from before those were kept.
    pub other_cars: Vec<SavedCar>,
    /// The motorcycles, boats and aircraft by the houses they own and near
    /// them. Empty in a save from before those were kept.
    pub crafts: Vec<KeptCraft>,
    /// The missions they have been through and the one they are on. Empty in
    /// a save from before those were kept.
    pub missions: KeptMissions,
    /// What the players have built by hand. Empty in a save from before that was kept.
    pub built: Vec<KeptStructure>,
    /// Whether it is a server's, where everyone is among the `players` and what is said
    /// above of the one player means nothing. No save from before that was kept is.
    pub is_a_servers: bool,
    /// How they are besides their health. Sound and unnoticed in a save from before that
    /// was kept.
    pub bearing: KeptBearing,
    /// The best they did of each kind of stunt.
    pub stunts: crate::KeptStunts,
    /// Everyone else who plays or has played in this world. Empty in a save from before
    /// they were kept.
    pub players: Vec<KeptPlayer>,
    /// The animals that are somebody's. Only the one dog in a save from before there were
    /// others.
    pub pets: Vec<KeptPet>,
    /// What is known of the things that are not as built. Empty in a save from before that
    /// was kept.
    pub marks: Vec<KeptMark>,
    /// The orders they take round and the shops they own. None in a save from before those were
    /// kept.
    pub work: KeptWork,
    /// The number of the life it is of among those kept in one place, from 1. 0 in a save from
    /// before lives were told apart.
    pub life: u32,
    /// The lives that have ended for good, of which no save is gone back to.
    pub ended_lives: Vec<u32>,
    /// What was taken lately from places that have more another day. Empty in a save from
    /// before that was kept.
    pub taken: Vec<KeptTaken>,
    /// What quarters were without, and what was wrong there. Empty in a save from before that
    /// was kept.
    pub faults: Vec<KeptFault>,
    /// What grows that the map does not have, and the gardens of players. Nothing in a save
    /// from before those were kept.
    pub garden: crate::KeptGarden,
    /// The parts of bridges that are down. None in a save from before they could fall.
    pub bridges: Vec<crate::KeptPart>,
}

/// Why a save could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveError {
    /// The bytes were cut short or malformed.
    Wire(WireError),
    /// The damage record inside the save could not be read.
    Damage(DamageError),
    /// The bytes read, but a value in them cannot be true.
    BadValue(&'static str),
}

impl std::fmt::Display for SaveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Wire(error) => write!(f, "the save could not be read: {error}"),
            Self::Damage(error) => write!(f, "the save could not be read: {error}"),
            Self::BadValue(what) => write!(f, "the save holds {what}"),
        }
    }
}

impl std::error::Error for SaveError {}

impl From<WireError> for SaveError {
    fn from(error: WireError) -> Self {
        Self::Wire(error)
    }
}

impl From<DamageError> for SaveError {
    fn from(error: DamageError) -> Self {
        Self::Damage(error)
    }
}

impl SaveGame {
    /// The save as bytes.
    pub fn encode(&self) -> Vec<u8> {
        let mut to = ByteWriter::new();
        for byte in SAVE_MAGIC {
            to.u8(byte);
        }
        to.u32(SAVE_FORMAT_VERSION);
        to.f64(self.world_seconds);
        to.u64(self.weather_seed);
        to.string(&self.state);
        to.f64(self.latitude_rad);
        to.f64(self.longitude_rad);
        to.f64(self.facing_rad);
        to.f32(self.health);
        to.signed_varint(self.money_cents);
        to.varint(self.belongings.len() as u64);
        for (item, count) in &self.belongings {
            to.string(item);
            to.varint(u64::from(*count));
        }
        self.damage.write(&mut to);
        to.u8(u8::from(self.car.is_some()));
        if let Some(car) = &self.car {
            to.f64(car.latitude_rad);
            to.f64(car.longitude_rad);
            to.f64(car.heading_rad);
            to.f32(car.health);
        }
        write_height(&mut to, self.height_m);
        if let Some(car) = &self.car {
            write_height(&mut to, car.height_m);
        }
        to.varint(self.in_use.len() as u64);
        for item in &self.in_use {
            to.string(item);
        }
        write_errand(&mut to, self.errand.as_ref());
        if let Some(car) = &self.car {
            to.u8(u8::from(car.look.is_some()));
            if let Some(look) = &car.look {
                look.write(&mut to);
            }
        }
        write_regard(&mut to, &self.regard);
        if let Some(car) = &self.car {
            car.fit.write(&mut to);
        }
        write_homes(&mut to, &self.homes);
        write_company(&mut to, &self.company);
        write_cars(&mut to, &self.other_cars);
        write_crafts(&mut to, &self.crafts);
        for car in self.car.iter().chain(kept_cars(&self.other_cars)) {
            write_parts(&mut to, car.fit.parts);
        }
        for craft in self.crafts.iter().take(MAX_KEPT_CRAFTS) {
            to.f32(craft.health);
            write_parts(&mut to, craft.parts);
        }
        write_missions(&mut to, &self.missions);
        write_structures(&mut to, &self.built);
        to.bool(self.is_a_servers);
        write_bearing(&mut to, &self.bearing);
        write_players(&mut to, &self.players);
        write_pets(&mut to, &self.pets);
        write_marks(&mut to, &self.marks);
        write_work(&mut to, &self.work);
        for player in self.players.iter().take(MAX_KEPT_PLAYERS) {
            write_work(&mut to, &player.work);
        }
        write_stunts(&mut to, &self.stunts);
        for player in self.players.iter().take(MAX_KEPT_PLAYERS) {
            write_stunts(&mut to, &player.stunts);
        }
        write_fate(&mut to, &self.bearing);
        for player in self.players.iter().take(MAX_KEPT_PLAYERS) {
            write_fate(&mut to, &player.bearing);
        }
        to.u32(self.life);
        let over = self.ended_lives.len().saturating_sub(MAX_ENDED_LIVES);
        let ended = self.ended_lives.get(over..).unwrap_or_default();
        to.varint(ended.len() as u64);
        for life in ended {
            to.u32(*life);
        }
        write_taken(&mut to, &self.taken);
        write_faults(&mut to, &self.faults);
        write_garden(&mut to, &self.garden);
        for car in self.car.iter().chain(kept_cars(&self.other_cars)) {
            write_dirt(&mut to, car.fit.dirt);
        }
        write_spans(&mut to, &self.bridges);
        write_stolen(&mut to, &self.stolen);
        let cars = self.car.iter().chain(kept_cars(&self.other_cars));
        write_stowed(&mut to, &self.players, cars);
        write_met(&mut to, &self.met);
        for player in self.players.iter().take(MAX_KEPT_PLAYERS) {
            write_met(&mut to, &player.met);
        }
        to.into_bytes()
    }

    /// Reads a save back from the bytes [`SaveGame::encode`] made.
    pub fn decode(bytes: &[u8]) -> Result<Self, SaveError> {
        let mut from = ByteReader::new(bytes);
        for byte in SAVE_MAGIC {
            if from.u8()? != byte {
                return Err(WireError::WrongMagic.into());
            }
        }
        let version = from.u32()?;
        if !(OLDEST_SAVE_VERSION..=SAVE_FORMAT_VERSION).contains(&version) {
            return Err(WireError::UnsupportedVersion(version).into());
        }
        let world_seconds = from.f64()?;
        let weather_seed = from.u64()?;
        let state = from.string()?.to_owned();
        let latitude_rad = from.f64()?;
        let longitude_rad = from.f64()?;
        let facing_rad = from.f64()?;
        let health = from.f32()?;
        let money_cents = from.signed_varint()?;
        let count = from.count(LEAST_STACK_BYTES)?;
        if count > MAX_STACKS {
            return Err(SaveError::BadValue("more belongings than anyone can carry"));
        }
        let mut belongings = Vec::with_capacity(count);
        for _ in 0..count {
            let item = from.string()?.to_owned();
            let count = u32::try_from(from.varint()?)
                .map_err(|_| SaveError::BadValue("more of one thing than can be counted"))?;
            belongings.push((item, count));
        }
        let damage = DamageBook::read(&mut from)?;
        let mut car = if version >= 2 {
            match from.u8()? {
                0 => None,
                1 => {
                    let car = SavedCar {
                        latitude_rad: from.f64()?,
                        longitude_rad: from.f64()?,
                        height_m: None,
                        heading_rad: from.f64()?,
                        health: from.f32()?,
                        look: None,
                        fit: CarFit::default(),
                        boot: Vec::new(),
                    };
                    if !car.is_sound() {
                        return Err(SaveError::BadValue("a car that cannot be"));
                    }
                    Some(car)
                }
                _ => return Err(SaveError::BadValue("a car that is neither there nor not")),
            }
        } else {
            None
        };
        let mut height_m = None;
        if version >= 3 {
            height_m = read_height(&mut from)?;
            if let Some(car) = &mut car {
                car.height_m = read_height(&mut from)?;
            }
        }
        let mut in_use = Vec::new();
        if version >= 4 {
            let count = from.count(LEAST_NAME_BYTES)?;
            if count > MAX_STACKS {
                return Err(SaveError::BadValue("more in use than anyone can wear"));
            }
            for _ in 0..count {
                in_use.push(from.string()?.to_owned());
            }
        }
        let errand = if version >= 5 {
            read_errand(&mut from)?.ok_or(SaveError::BadValue("an errand that cannot be"))?
        } else {
            None
        };
        if let Some(car) = car.as_mut().filter(|_| version >= 5) {
            car.look = match from.u8()? {
                0 => None,
                1 => Some(
                    CarLook::read(&mut from)?
                        .ok_or(SaveError::BadValue("a car of no colour there is"))?,
                ),
                _ => return Err(SaveError::BadValue("a colour neither there nor not")),
            };
        }
        let regard = if version >= 5 {
            read_regard(&mut from)?.ok_or(SaveError::BadValue("what nobody can think"))?
        } else {
            Vec::new()
        };
        if let Some(car) = car.as_mut().filter(|_| version >= 6) {
            car.fit = CarFit::read(&mut from)?
                .ok_or(SaveError::BadValue("a tank that is more than full"))?;
        }
        let homes = if version >= 6 {
            read_homes(&mut from)?.ok_or(SaveError::BadValue("a house that cannot be"))?
        } else {
            Vec::new()
        };
        let company = if version >= 7 {
            read_company(&mut from)?.ok_or(SaveError::BadValue("company that cannot be"))?
        } else {
            Vec::new()
        };
        let mut other_cars = if version >= 7 {
            read_cars(&mut from)?
        } else {
            Vec::new()
        };
        let mut crafts = if version >= 8 {
            read_crafts(&mut from)?
                .ok_or(SaveError::BadValue("something to ride that cannot be"))?
        } else {
            Vec::new()
        };
        if version >= 10 {
            const CANNOT_BE: SaveError = SaveError::BadValue("a part of a vehicle that cannot be");
            for car in car.iter_mut().chain(&mut other_cars) {
                car.fit.parts = read_parts(&mut from)?.ok_or(CANNOT_BE)?;
            }
            for craft in &mut crafts {
                craft.health = from.f32()?;
                craft.parts = read_parts(&mut from)?.ok_or(CANNOT_BE)?;
                if !(0.0..=1.0).contains(&craft.health) {
                    return Err(CANNOT_BE);
                }
            }
        }
        let missions = if version >= 11 {
            read_missions(&mut from, version >= NOTES_SINCE)?
                .ok_or(SaveError::BadValue("a mission that cannot be"))?
        } else {
            KeptMissions::default()
        };
        let built = if version >= 12 {
            read_structures(&mut from)?.ok_or(SaveError::BadValue("a structure that cannot be"))?
        } else {
            Vec::new()
        };
        let mut is_a_servers = false;
        let mut bearing = KeptBearing::default();
        let mut players = Vec::new();
        let mut pets = Vec::new();
        let mut marks = Vec::new();
        if version >= 13 {
            is_a_servers = from.bool()?;
            bearing = read_bearing(&mut from)?.ok_or(SaveError::BadValue("hurt that cannot be"))?;
            players = read_players(&mut from, version >= NOTES_SINCE)?
                .ok_or(SaveError::BadValue("a player who cannot be"))?;
            let kept = if version >= 16 {
                read_pets(&mut from)?
            } else {
                read_dog(&mut from)?
            };
            pets = kept.ok_or(SaveError::BadValue("a pet that cannot be"))?;
            marks = read_marks(&mut from)?
                .ok_or(SaveError::BadValue("something broken that cannot be"))?;
        }
        let mut work = KeptWork::default();
        if version >= 14 {
            const CANNOT_BE: SaveError = SaveError::BadValue("work that cannot be");
            work = read_work(&mut from)?.ok_or(CANNOT_BE)?;
            for player in &mut players {
                player.work = read_work(&mut from)?.ok_or(CANNOT_BE)?;
            }
        }
        let mut stunts = crate::KeptStunts::default();
        if version >= 17 {
            const CANNOT_BE: SaveError = SaveError::BadValue("a stunt that cannot be");
            stunts = read_stunts(&mut from)?.ok_or(CANNOT_BE)?;
            for player in &mut players {
                player.stunts = read_stunts(&mut from)?.ok_or(CANNOT_BE)?;
            }
        }
        let (mut life, mut ended_lives) = (0, Vec::new());
        if version >= 18 {
            read_fate(&mut from, &mut bearing)?;
            for player in &mut players {
                read_fate(&mut from, &mut player.bearing)?;
            }
            life = from.u32()?;
            let count = from.count(LIFE_BYTES)?;
            if count > MAX_ENDED_LIVES {
                return Err(SaveError::BadValue("more lives than are told apart"));
            }
            for _ in 0..count {
                ended_lives.push(from.u32()?);
            }
        }
        let taken = if version >= 19 {
            read_taken(&mut from)?.ok_or(SaveError::BadValue("something taken from nowhere"))?
        } else {
            Vec::new()
        };
        let faults = if version >= 20 {
            const CANNOT_BE: SaveError = SaveError::BadValue("a fault that cannot be");
            read_faults(&mut from)?.ok_or(CANNOT_BE)?
        } else {
            Vec::new()
        };
        let garden = if version >= 21 {
            read_garden(&mut from)?.ok_or(SaveError::BadValue("a garden that cannot be"))?
        } else {
            crate::KeptGarden::default()
        };
        if version >= 23 {
            const CANNOT_BE: SaveError = SaveError::BadValue("a car dirtier than can be");
            for car in car.iter_mut().chain(&mut other_cars) {
                car.fit.dirt = read_dirt(&mut from)?.ok_or(CANNOT_BE)?;
            }
        }
        let bridges = if version >= BRIDGES_SINCE {
            const CANNOT_BE: SaveError = SaveError::BadValue("a bridge that cannot be");
            read_spans(&mut from)?.ok_or(CANNOT_BE)?
        } else {
            Vec::new()
        };
        let mut stolen = Vec::new();
        if version >= STOWED_SINCE {
            const CANNOT_BE: SaveError = SaveError::BadValue("something put away that cannot be");
            stolen = read_stolen(&mut from)?.ok_or(CANNOT_BE)?;
            let cars = car.iter_mut().chain(&mut other_cars);
            read_stowed(&mut from, &mut players, cars)?.ok_or(CANNOT_BE)?;
        }
        let mut met = Vec::new();
        if version >= MET_SINCE {
            const CANNOT_BE: SaveError = SaveError::BadValue("more people met than can be");
            met = read_met(&mut from)?.ok_or(CANNOT_BE)?;
            for player in &mut players {
                player.met = read_met(&mut from)?.ok_or(CANNOT_BE)?;
            }
        }
        if !from.is_finished() {
            return Err(SaveError::BadValue("bytes after its end"));
        }
        let on_the_globe = latitude_rad.abs() <= std::f64::consts::FRAC_PI_2
            && longitude_rad.abs() <= std::f64::consts::PI;
        if !on_the_globe || !world_seconds.is_finite() || !facing_rad.is_finite() {
            return Err(SaveError::BadValue("a place or a moment that cannot be"));
        }
        if !(0.0..=1.0).contains(&health) {
            return Err(SaveError::BadValue("health outside 0 to 1"));
        }
        Ok(Self {
            world_seconds,
            weather_seed,
            state,
            latitude_rad,
            longitude_rad,
            height_m,
            facing_rad,
            health,
            money_cents,
            belongings,
            stolen,
            in_use,
            errand,
            regard,
            met,
            homes,
            company,
            damage,
            car,
            other_cars,
            crafts,
            missions,
            built,
            is_a_servers,
            bearing,
            players,
            pets,
            marks,
            work,
            life,
            ended_lives,
            faults,
            garden,
            bridges,
            stunts,
            taken,
        })
    }
}

/// As many of these cars as a save holds.
fn kept_cars(cars: &[SavedCar]) -> &[SavedCar] {
    &cars[..cars.len().min(MAX_OTHER_CARS)]
}

/// Writes the cars that are someone's besides the first.
fn write_cars(to: &mut ByteWriter, cars: &[SavedCar]) {
    let cars = kept_cars(cars);
    to.varint(cars.len() as u64);
    for car in cars {
        to.f64(car.latitude_rad);
        to.f64(car.longitude_rad);
        write_height(to, car.height_m);
        to.f64(car.heading_rad);
        to.f32(car.health);
        to.u8(u8::from(car.look.is_some()));
        if let Some(look) = &car.look {
            look.write(to);
        }
        car.fit.write(to);
    }
}

/// Reads the cars that are someone's besides the first.
fn read_cars(from: &mut ByteReader<'_>) -> Result<Vec<SavedCar>, SaveError> {
    const CANNOT_BE: SaveError = SaveError::BadValue("a car that cannot be");
    let count = from.count(LEAST_CAR_BYTES)?;
    if count > MAX_OTHER_CARS {
        return Err(SaveError::BadValue("more cars than anyone keeps"));
    }
    let mut cars = Vec::with_capacity(count);
    for _ in 0..count {
        let car = SavedCar {
            latitude_rad: from.f64()?,
            longitude_rad: from.f64()?,
            height_m: read_height(from)?,
            heading_rad: from.f64()?,
            health: from.f32()?,
            look: match from.u8()? {
                0 => None,
                1 => Some(CarLook::read(from)?.ok_or(CANNOT_BE)?),
                _ => return Err(CANNOT_BE),
            },
            fit: CarFit::read(from)?.ok_or(CANNOT_BE)?,
            boot: Vec::new(),
        };
        if !car.is_sound() {
            return Err(CANNOT_BE);
        }
        cars.push(car);
    }
    Ok(cars)
}

/// Writes a height that may not be known.
fn write_height(to: &mut ByteWriter, height_m: Option<f64>) {
    to.u8(u8::from(height_m.is_some()));
    if let Some(height_m) = height_m {
        to.f64(height_m);
    }
}

/// Reads a height that may not be known.
fn read_height(from: &mut ByteReader<'_>) -> Result<Option<f64>, SaveError> {
    match from.u8()? {
        0 => Ok(None),
        1 => {
            let height_m = from.f64()?;
            if height_m.is_finite() {
                Ok(Some(height_m))
            } else {
                Err(SaveError::BadValue("a height that cannot be"))
            }
        }
        _ => Err(SaveError::BadValue("a height neither known nor unknown")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::handover::RideKind;
    use ow_destruction::{Condition, ObjectKey, ObjectKind};
    use ow_geo::TileId;
    use ow_vehicles::{Held, Parts};

    /// A save made before windows of houses broke: half the health, a house whose front door
    /// stands open five steps up with a wall section and a shop window gone, and a lamp out.
    const BEFORE_WINDOWS: [&str; 4] = [
        "4f57535609000000000000000000000000000000000000000000000000000000",
        "00000000000000000000000000000000000000003fa41300010fbb57afb00102",
        "00070000803f000000000088808080b00502020000803f000000000001000000",
        "000000000000",
    ];

    #[test]
    fn a_save_from_before_windows_broke_still_loads() {
        let text = BEFORE_WINDOWS.concat();
        let bytes: Vec<u8> = (0..text.len() / 2)
            .map(|at| u8::from_str_radix(&text[at * 2..at * 2 + 2], 16).unwrap())
            .collect();
        let save = SaveGame::decode(&bytes).unwrap();
        assert_eq!((save.health, save.money_cents), (0.5, 1_234));
        let tile = TileId::new(15, 11_195, 22_575).unwrap();
        let house = save
            .damage
            .condition(tile, ObjectKey::new(ObjectKind::Building, 7));
        assert_eq!(house.door_steps(), Some(5));
        assert_eq!(house.less_deep_m(), Some(0));
        assert!(house.wall_is_lost(3) && house.wall_is_lost(ow_destruction::SHOP_GLASS + 1));
        assert_eq!(save.damage.len(), 2);
        // Written again it differs in its version and in saying that there are no missions, as it keeps no
        // vehicle.
        let again = without_dirt(&save);
        let after_version = SAVE_MAGIC.len() + size_of::<u32>();
        let after_all = again.len() - MISSION_BYTES;
        assert_eq!(again[after_version..after_all], bytes[after_version..]);
        assert_eq!(SaveGame::decode(&save.encode()).unwrap(), save);
    }

    fn sample() -> SaveGame {
        let mut damage = DamageBook::new();
        let mut felled = Condition::AS_BUILT;
        felled.hit(1.0);
        damage.set(
            TileId {
                level: 15,
                x: 11_000,
                y: 22_000,
            },
            ObjectKey::new(ObjectKind::Tree, 7),
            felled,
        );
        SaveGame {
            world_seconds: 1_707_120_000.5,
            weather_seed: 2024,
            state: "base".to_owned(),
            latitude_rad: 0.5936,
            longitude_rad: -2.0682,
            height_m: Some(7.2),
            facing_rad: 1.25,
            health: 0.75,
            money_cents: -1_250,
            belongings: vec![("beach-towel".to_owned(), 2), ("wingsuit".to_owned(), 1)],
            stolen: Vec::new(),
            in_use: vec!["sun-hat".to_owned()],
            errand: Some(KeptErrand {
                asked_by: 77,
                shop: "Palm Kite Cafe".to_owned(),
                latitude_rad: 0.5938,
                longitude_rad: -2.0681,
                height_m: 8.0,
                pays_cents: 850,
                left_s: 240.0,
            }),
            regard: vec![(5, -0.6), (77, 0.4)],
            met: Vec::new(),
            company: vec![KeptCompanion {
                id: 5,
                left_s: 240.0,
            }],
            homes: vec![KeptHome {
                latitude_rad: 0.5936,
                longitude_rad: -2.0684,
                height_m: 9.5,
                paid_cents: 84_000,
                stored: vec![("bat".to_owned(), 1)],
            }],
            damage,
            missions: KeptMissions::default(),
            built: Vec::new(),
            is_a_servers: false,
            bearing: KeptBearing::default(),
            stunts: crate::KeptStunts::default(),
            faults: Vec::new(),
            life: 0,
            ended_lives: Vec::new(),
            garden: crate::KeptGarden::default(),
            bridges: Vec::new(),
            players: Vec::new(),
            pets: Vec::new(),
            marks: Vec::new(),
            work: KeptWork::default(),
            taken: Vec::new(),
            crafts: vec![KeptCraft {
                kind: RideKind::Motorcycle,
                latitude_rad: 0.5937,
                longitude_rad: -2.0681,
                height_m: Some(12.0),
                heading_rad: 0.5,
                fuel: 0.6,
                health: 0.5,
                parts: Parts::WHOLE.with(0, Held::Off),
            }],
            other_cars: vec![SavedCar {
                latitude_rad: 0.5937,
                longitude_rad: -2.068,
                height_m: Some(12.5),
                heading_rad: 1.0,
                health: 0.9,
                look: None,
                fit: CarFit::default(),
                boot: Vec::new(),
            }],
            car: Some(SavedCar {
                latitude_rad: 0.5937,
                longitude_rad: -2.0683,
                height_m: Some(1.5),
                heading_rad: 2.5,
                health: 0.4,
                look: Some(CarLook {
                    made_rgb: [0.6, 0.1, 0.1],
                    now_rgb: [0.1, 0.2, 0.5],
                }),
                fit: CarFit {
                    fuel: 0.35,
                    stages: [1, 0, 2],
                    parts: Parts::WHOLE.with(9, Held::Off),
                    dirt: 0.0,
                },
                boot: Vec::new(),
            }),
        }
    }

    #[test]
    fn a_save_reads_back_the_same() {
        let save = sample();
        assert_eq!(SaveGame::decode(&save.encode()), Ok(save));
    }

    /// A save without the dirt of its cars, which came with version 23, and the bridges after it.
    fn without_dirt(save: &SaveGame) -> Vec<u8> {
        let mut bytes = save.encode();
        let cars = usize::from(save.car.is_some()) + save.other_cars.len();
        let mut spans = ByteWriter::new();
        write_spans(&mut spans, &save.bridges);
        write_stolen(&mut spans, &save.stolen);
        write_stowed(
            &mut spans,
            &save.players,
            save.car.iter().chain(kept_cars(&save.other_cars)),
        );
        write_met(&mut spans, &save.met);
        for player in &save.players {
            write_met(&mut spans, &player.met);
        }
        bytes.truncate(bytes.len() - cars * 4 - spans.into_bytes().len());
        bytes
    }

    #[test]
    fn how_dirty_each_car_is_is_kept_and_a_save_from_before_has_clean_ones() {
        let clean = sample();
        let mut save = sample();
        save.other_cars[0].fit.dirt = 0.4;
        if let Some(car) = &mut save.car {
            car.fit.dirt = 0.9;
        }
        assert_eq!(SaveGame::decode(&save.encode()), Ok(save.clone()));
        let mut bytes = without_dirt(&save);
        bytes[4..8].copy_from_slice(&22_u32.to_le_bytes());
        assert_eq!(SaveGame::decode(&bytes), Ok(clean));
        save.other_cars[0].fit.dirt = 1.5;
        assert!(SaveGame::decode(&save.encode()).is_err());
    }

    #[test]
    fn what_was_built_is_kept_and_a_save_from_before_still_reads() {
        let mut save = sample();
        let mut bytes = without_dirt(&save);
        bytes.truncate(bytes.len() - BUILT_BYTES - LASTING_BYTES);
        bytes[4..8].copy_from_slice(&11_u32.to_le_bytes());
        assert_eq!(SaveGame::decode(&bytes), Ok(save.clone()));
        save.built.push(KeptStructure {
            latitude_rad: 0.59,
            longitude_rad: -2.07,
            height_m: 3.5,
            heading_rad: 0.4,
            panels: vec![[4, 0, 1, 0]],
        });
        assert_eq!(SaveGame::decode(&save.encode()), Ok(save));
    }

    #[test]
    fn missions_are_kept_and_a_save_from_before_they_were_still_reads() {
        let mut save = sample();
        let mut bytes = without_dirt(&save);
        bytes.truncate(bytes.len() - MISSION_BYTES);
        bytes[4..8].copy_from_slice(&10_u32.to_le_bytes());
        assert_eq!(SaveGame::decode(&bytes), Ok(save.clone()));
        save.missions = crate::mission::example();
        assert_eq!(SaveGame::decode(&save.encode()), Ok(save));
    }

    /// A save of a server where somebody has been, with their dog, a cat and a tree they felled.
    fn of_a_server() -> SaveGame {
        let mut save = sample();
        let (tile, damage) = save.damage.tiles().next().unwrap();
        let (key, _) = damage.iter().next().unwrap();
        save.marks = vec![
            KeptMark {
                tile,
                key,
                since_s: 1_707_100_000.0,
                stands: Some((0.5937, -2.0682)),
            },
            KeptMark {
                tile,
                key: ObjectKey::new(ObjectKind::Building, 3),
                since_s: 1_707_100_000.0,
                stands: None,
            },
        ];
        save.is_a_servers = true;
        save.work = crate::trade::example();
        save.bearing.heat = 1.5;
        save.taken = vec![KeptTaken {
            place: crate::TakenPlace::in_tile(crate::TakenFrom::Plant, tile, 3),
            day: 19_758,
            count: 2,
        }];
        let dog = KeptPet {
            owner: 99,
            kind: 0,
            coat: 0,
            name: 0,
            trust: 1.0,
            latitude_rad: 0.5937,
            longitude_rad: -2.0682,
            heading_rad: 1.0,
            stays: true,
        };
        let cat = KeptPet {
            owner: 0,
            kind: 1,
            coat: 4,
            name: 2,
            trust: 0.35,
            stays: false,
            ..dog
        };
        save.pets = vec![dog, cat];
        save.players = vec![KeptPlayer {
            token: 99,
            latitude_rad: 0.5937,
            longitude_rad: -2.0682,
            height_m: Some(4.0),
            facing_rad: 1.0,
            health: 0.5,
            stunts: [30.5, 0.0, 12.0, 1.0, 0.0, 120.0, 0.0],
            bearing: KeptBearing {
                hurt: [0.0, 0.25, 0.0, 1.0],
                heat: 0.0,
                somebody: 912,
                is_over: true,
            },
            money_cents: -20,
            belongings: save.belongings.clone(),
            stolen: save.stolen.clone(),
            in_use: save.in_use.clone(),
            errand: save.errand.clone(),
            regard: save.regard.clone(),
            met: vec![KeptMeeting {
                id: 77,
                last_day: 20_455,
                times: 3,
                deed: 4,
            }],
            homes: save.homes.clone(),
            company: save.company.clone(),
            missions: crate::mission::example(),
            work: crate::trade::example(),
            last_here_s: 1_707_110_000.0,
        }];
        (save.life, save.ended_lives) = (3, vec![1, 2]);
        save.faults = crate::supply::example();
        save.bridges = crate::bridges::example();
        save
    }

    #[test]
    fn a_world_that_lasts_reads_back_the_same_and_a_save_from_before_still_reads() {
        let save = of_a_server();
        let bytes = save.encode();
        assert_eq!(SaveGame::decode(&bytes), Ok(save.clone()));
        for cut in 0..bytes.len() {
            assert!(SaveGame::decode(&bytes[..cut]).is_err(), "cut at {cut}");
        }
        for spoil in [
            |save: &mut SaveGame| save.players[0].token = 0,
            |save: &mut SaveGame| save.players[0].stunts[0] = -1.0,
            |save: &mut SaveGame| save.stunts[1] = f32::NAN,
            |save: &mut SaveGame| save.players[0].latitude_rad = 2.0,
            |save: &mut SaveGame| save.players[0].bearing.hurt[0] = 2.0,
            |save: &mut SaveGame| save.bearing.heat = f32::NAN,
            |save: &mut SaveGame| save.pets[1].longitude_rad = 4.0,
            |save: &mut SaveGame| save.pets[1].trust = 1.5,
            |save: &mut SaveGame| save.marks[0].since_s = f64::INFINITY,
            |save: &mut SaveGame| save.players[0].work.shops[0].paid_cents = -1,
            |save: &mut SaveGame| save.faults[0].fault.left_s = f64::NAN,
            |save: &mut SaveGame| save.faults[0].dark_s = -1.0,
            |save: &mut SaveGame| save.marks[0].stands = Some((9.0, 0.0)),
        ] {
            let mut odd = save.clone();
            spoil(&mut odd);
            assert!(SaveGame::decode(&odd.encode()).is_err(), "{odd:?}");
        }
        // One of version 19 knows of nothing that had failed, nor of what grows.
        let mut before = save.clone();
        before.faults.clear();
        before.bridges.clear();
        // Nor of what was noted in missions that are over: see the tests of those.
        before.players[0].missions.done.clear();
        before.players[0].met.clear();
        let mut bytes = without_dirt(&before);
        bytes.truncate(bytes.len() - FAULTS_BYTES - GARDEN_BYTES);
        bytes[4..8].copy_from_slice(&19_u32.to_le_bytes());
        assert_eq!(SaveGame::decode(&bytes), Ok(before.clone()));
        // One of version 17 knows of nobody who died, neither the player nor anybody else.
        before.players[0].bearing.somebody = 0;
        before.players[0].bearing.is_over = false;
        (before.life, before.ended_lives) = (0, Vec::new());
        // Nor of what was taken, which came later still.
        before.taken.clear();
        let mut bytes = without_dirt(&before);
        bytes.truncate(bytes.len() - FATE_BYTES * 2 - LIVES_BYTES - TAKEN_BYTES);
        bytes[4..8].copy_from_slice(&17_u32.to_le_bytes());
        assert_eq!(SaveGame::decode(&bytes), Ok(before.clone()));
        // One of version 16 says nothing of stunts either.
        before.players[0].stunts = crate::KeptStunts::default();
        let mut bytes = without_dirt(&before);
        bytes.truncate(bytes.len() - (STUNT_BYTES + FATE_BYTES) * 2 - LIVES_BYTES - TAKEN_BYTES);
        bytes[4..8].copy_from_slice(&16_u32.to_le_bytes());
        assert_eq!(SaveGame::decode(&bytes), Ok(before.clone()));
        // One of version 15 knows of one dog, and has no look, name or trust of it.
        before.pets.truncate(1);
        let mut bytes = without_dirt(&before);
        let mut without = before.clone();
        without.pets.clear();
        let without = without_dirt(&without);
        let count_at = (8..).find(|at| bytes[*at] != without[*at]).unwrap();
        bytes.drain(count_at + 1..count_at + 8);
        bytes.truncate(bytes.len() - (STUNT_BYTES + FATE_BYTES) * 2 - LIVES_BYTES - TAKEN_BYTES);
        bytes[4..8].copy_from_slice(&15_u32.to_le_bytes());
        assert_eq!(SaveGame::decode(&bytes), Ok(before));
        // One of version 13 says nothing of anybody's work.
        let before = sample();
        let mut bytes = without_dirt(&before);
        bytes.truncate(
            bytes.len() - WORK_BYTES - STUNT_BYTES - FATE_BYTES - LIVES_BYTES - TAKEN_BYTES,
        );
        bytes[4..8].copy_from_slice(&13_u32.to_le_bytes());
        assert_eq!(SaveGame::decode(&bytes), Ok(before));
        // Without all that, it is one of version 12.
        let before = sample();
        let mut bytes = without_dirt(&before);
        bytes.truncate(bytes.len() - LASTING_BYTES);
        bytes[4..8].copy_from_slice(&12_u32.to_le_bytes());
        assert_eq!(SaveGame::decode(&bytes), Ok(before));
    }

    #[test]
    fn a_cut_or_wrong_save_is_refused_and_never_panics() {
        let bytes = sample().encode();
        for cut in 0..bytes.len() {
            assert!(SaveGame::decode(&bytes[..cut]).is_err(), "cut at {cut}");
        }
        let mut longer = bytes.clone();
        longer.push(1);
        assert!(SaveGame::decode(&longer).is_err());
        assert_eq!(
            SaveGame::decode(b"OWPS\x01\x00\x00\x00"),
            Err(SaveError::Wire(WireError::WrongMagic))
        );
        let mut off = sample();
        off.latitude_rad = 4.0;
        assert!(matches!(
            SaveGame::decode(&off.encode()),
            Err(SaveError::BadValue(_))
        ));
        let mut ill = sample();
        ill.health = 1.5;
        assert!(SaveGame::decode(&ill.encode()).is_err());
    }

    /// The bytes no work takes, which came with version 14.
    const WORK_BYTES: usize = 2;
    /// The bytes that nobody else, no pets and nothing known of what is broken take, which came
    /// with version 13, and all that has come since.
    const LASTING_BYTES: usize =
        1 + 5 * 4 + 1 + 1 + 1 + WORK_BYTES + STUNT_BYTES + FATE_BYTES + LIVES_BYTES + TAKEN_BYTES;
    /// The bytes it takes to say that nothing was taken, which came with version 19.
    const TAKEN_BYTES: usize = 1;
    /// The bytes the best stunts of one player take, which came with version 17.
    const STUNT_BYTES: usize = crate::KEPT_STUNTS * 4;
    /// The bytes what has become of one player takes, and the number of a life with none that
    /// ended, which both came with version 18.
    const FATE_BYTES: usize = 9;
    const LIVES_BYTES: usize = 4 + 1 + FAULTS_BYTES + GARDEN_BYTES;
    /// The byte no faults take, which came with version 20.
    const FAULTS_BYTES: usize = 1;
    /// What nothing that grows takes, which came with version 21.
    const GARDEN_BYTES: usize = 12;
    /// The byte no bridges that are down take.
    const BRIDGES_BYTES: usize = 1;

    #[test]
    fn a_save_from_before_bridges_fell_still_reads() {
        let mut save = sample();
        save.garden = crate::growing::tests::sample();
        let mut bytes = save.encode();
        bytes.truncate(bytes.len() - BRIDGES_BYTES - STOW_BYTES - MET_BYTES);
        bytes[4..8].copy_from_slice(&(BRIDGES_SINCE - 1).to_le_bytes());
        assert_eq!(SaveGame::decode(&bytes), Ok(save.clone()));
        save.bridges = crate::bridges::example();
        assert_eq!(SaveGame::decode(&save.encode()), Ok(save.clone()));
        save.bridges[0].since_s = f64::NAN;
        assert!(SaveGame::decode(&save.encode()).is_err());
    }

    /// What nothing stolen and nothing in any boot takes, which came with version 24.
    const STOW_BYTES: usize = 3;
    /// What nobody met takes, which came with version 26.
    const MET_BYTES: usize = 1;

    #[test]
    fn who_has_met_somebody_is_kept_and_a_save_from_before_still_reads() {
        let mut save = sample();
        let mut bytes = save.encode();
        bytes.truncate(bytes.len() - MET_BYTES);
        bytes[4..8].copy_from_slice(&(MET_SINCE - 1).to_le_bytes());
        assert_eq!(SaveGame::decode(&bytes), Ok(save.clone()));
        save.met = vec![
            KeptMeeting {
                id: 5,
                last_day: -3,
                times: 1,
                deed: 0,
            },
            KeptMeeting {
                id: u64::MAX,
                last_day: 20_455,
                times: 900,
                deed: 1,
            },
        ];
        assert_eq!(SaveGame::decode(&save.encode()), Ok(save));
    }

    #[test]
    fn what_is_stolen_and_what_lies_in_boots_is_kept() {
        let mut save = sample();
        save.stolen = vec![("wingsuit".to_owned(), 1)];
        let boot = vec![KeptThing {
            item: "rod".to_owned(),
            count: 3,
            stolen: 2,
        }];
        save.other_cars[0].boot = boot.clone();
        save.players.push(KeptPlayer {
            token: 9,
            ..KeptPlayer::default()
        });
        save.players.push(KeptPlayer {
            token: 10,
            stolen: vec![("bat".to_owned(), 1)],
            ..KeptPlayer::default()
        });
        assert_eq!(SaveGame::decode(&save.encode()), Ok(save.clone()));
        // No more can be stolen than there is.
        save.other_cars[0].boot[0].stolen = 4;
        assert!(SaveGame::decode(&save.encode()).is_err());
    }

    #[test]
    fn a_save_from_before_gardens_were_kept_still_reads() {
        let mut save = sample();
        let mut bytes = without_dirt(&save);
        bytes.truncate(bytes.len() - GARDEN_BYTES);
        bytes[4..8].copy_from_slice(&20_u32.to_le_bytes());
        assert_eq!(SaveGame::decode(&bytes), Ok(save.clone()));
        save.garden = crate::growing::tests::sample();
        assert_eq!(SaveGame::decode(&save.encode()), Ok(save));
    }
    /// What nothing built leaves, which came with version 12: how many structures there are.
    const BUILT_BYTES: usize = 1;
    /// The bytes no missions take, which came with version 11, and all that has come since.
    const MISSION_BYTES: usize = 2 + BUILT_BYTES + LASTING_BYTES;
    /// The byte the parts of one car with nothing off it take, which came with version 10.
    const PARTS_BYTES: usize = 1;
    /// The byte the count of nothing to ride takes, which came with version 8, and all that
    /// has come since.
    const CRAFT_BYTES: usize = 1 + PARTS_BYTES + MISSION_BYTES;

    /// Puts every part back on.
    fn forget_the_parts(save: &mut SaveGame) {
        for car in save.car.iter_mut().chain(&mut save.other_cars) {
            car.fit.parts = Parts::WHOLE;
        }
        for craft in &mut save.crafts {
            craft.health = 1.0;
            craft.parts = Parts::WHOLE;
        }
    }

    #[test]
    fn a_save_from_before_parts_came_off_still_reads() {
        let mut save = sample();
        forget_the_parts(&mut save);
        let mut bytes = without_dirt(&save);
        // Two cars, and a motorcycle with its strength.
        bytes.truncate(bytes.len() - 2 * PARTS_BYTES - (4 + PARTS_BYTES) - MISSION_BYTES);
        bytes[4..8].copy_from_slice(&9_u32.to_le_bytes());
        assert_eq!(SaveGame::decode(&bytes), Ok(save));
    }

    #[test]
    fn a_part_that_cannot_be_is_refused() {
        let mut save = sample();
        forget_the_parts(&mut save);
        let mut bytes = save.encode();
        // Three is no way for a part to be.
        let after = save.encode().len() - without_dirt(&save).len() + MISSION_BYTES;
        let last = bytes.len() - 1 - after;
        bytes[last] = 3;
        assert!(SaveGame::decode(&bytes).is_err());
    }
    /// The bytes the counts of nobody along and of no other cars take, which
    /// came with version 7, and all that has come since.
    const COMPANY_BYTES: usize = 2 + CRAFT_BYTES;
    /// The bytes a car's tank and its parts take, and the count of no houses,
    /// which came with version 6, and all that has come since.
    const FIT_BYTES: usize = 8 + COMPANY_BYTES;

    #[test]
    fn a_save_from_before_motorcycles_were_kept_still_reads() {
        let mut save = sample();
        save.crafts.clear();
        forget_the_parts(&mut save);
        let mut bytes = without_dirt(&save);
        // One car more than the first, with its own parts.
        bytes.truncate(bytes.len() - CRAFT_BYTES - PARTS_BYTES);
        bytes[4..8].copy_from_slice(&7_u32.to_le_bytes());
        assert_eq!(SaveGame::decode(&bytes), Ok(save));
    }

    #[test]
    fn a_save_from_before_company_was_kept_still_reads() {
        let mut save = sample();
        save.company.clear();
        save.other_cars.clear();
        save.crafts.clear();
        forget_the_parts(&mut save);
        let mut bytes = without_dirt(&save);
        bytes.truncate(bytes.len() - COMPANY_BYTES);
        bytes[4..8].copy_from_slice(&6_u32.to_le_bytes());
        assert_eq!(SaveGame::decode(&bytes), Ok(save));
    }

    #[test]
    fn a_save_from_before_tanks_were_kept_still_reads() {
        let mut save = sample();
        save.homes.clear();
        save.company.clear();
        save.other_cars.clear();
        save.crafts.clear();
        if let Some(car) = &mut save.car {
            car.fit = CarFit::default();
        }
        let mut bytes = without_dirt(&save);
        bytes.truncate(bytes.len() - FIT_BYTES);
        bytes[4..8].copy_from_slice(&5_u32.to_le_bytes());
        assert_eq!(SaveGame::decode(&bytes), Ok(save));
        let mut odd = sample();
        for car in &mut odd.other_cars {
            car.health = -0.5;
        }
        assert!(SaveGame::decode(&odd.encode()).is_err());
        let mut odd = sample();
        if let Some(car) = &mut odd.car {
            car.fit.fuel = 1.5;
        }
        assert!(SaveGame::decode(&odd.encode()).is_err());
    }

    /// Takes out what else came with errands and since: the car's colour
    /// and what people think, which leave a byte each, and what is in the
    /// car.
    fn forget_the_rest(save: &mut SaveGame) {
        save.regard.clear();
        save.homes.clear();
        save.company.clear();
        save.other_cars.clear();
        save.crafts.clear();
        if let Some(car) = &mut save.car {
            car.look = None;
            car.fit = CarFit::default();
        }
    }

    #[test]
    fn a_save_from_before_errands_were_kept_still_reads() {
        let mut save = sample();
        save.errand = None;
        forget_the_rest(&mut save);
        let mut bytes = without_dirt(&save);
        bytes.truncate(bytes.len() - 3 - FIT_BYTES);
        bytes[4..8].copy_from_slice(&4_u32.to_le_bytes());
        assert_eq!(SaveGame::decode(&bytes), Ok(save));
    }

    #[test]
    fn a_save_from_before_things_were_in_use_still_reads() {
        let mut save = sample();
        save.in_use.clear();
        save.errand = None;
        forget_the_rest(&mut save);
        let mut bytes = without_dirt(&save);
        bytes.truncate(bytes.len() - 4 - FIT_BYTES);
        bytes[4..8].copy_from_slice(&3_u32.to_le_bytes());
        assert_eq!(SaveGame::decode(&bytes), Ok(save));
    }

    #[test]
    fn a_save_from_before_heights_were_kept_still_reads() {
        let mut save = sample();
        save.in_use.clear();
        save.errand = None;
        forget_the_rest(&mut save);
        save.height_m = None;
        if let Some(car) = &mut save.car {
            car.height_m = None;
        }
        // A version 2 save is a newer one without what is in the car and
        // without the last six bytes before it, which say whether the heights are known, what is in use, whether
        // there is an errand, what colour the car is and what people think.
        let mut bytes = without_dirt(&save);
        bytes.truncate(bytes.len() - 6 - FIT_BYTES);
        bytes[4..8].copy_from_slice(&2_u32.to_le_bytes());
        assert_eq!(SaveGame::decode(&bytes), Ok(save));
        let mut odd = sample();
        odd.height_m = Some(f64::NAN);
        assert!(SaveGame::decode(&odd.encode()).is_err());
    }

    #[test]
    fn a_save_from_before_cars_were_kept_still_reads() {
        let mut save = sample();
        save.in_use.clear();
        save.errand = None;
        forget_the_rest(&mut save);
        save.car = None;
        save.height_m = None;
        // A version 1 save is a newer one without the last twelve bytes,
        // which say whether there is a car, whether the height is known, what
        // is in use, whether there is an errand, what people think, what
        // houses there are, who is along, what other cars there are, what there is to
        // ride, what missions there were and what was built, and without all that came later.
        let mut bytes = without_dirt(&save);
        bytes.truncate(bytes.len() - 12 - LASTING_BYTES);
        bytes[4..8].copy_from_slice(&1_u32.to_le_bytes());
        assert_eq!(SaveGame::decode(&bytes), Ok(save.clone()));
        // A car with more than its whole strength is refused.
        save.car = Some(SavedCar {
            latitude_rad: 0.5,
            longitude_rad: 0.5,
            height_m: None,
            heading_rad: 0.0,
            health: 1.5,
            look: None,
            fit: CarFit::default(),
            boot: Vec::new(),
        });
        assert!(SaveGame::decode(&save.encode()).is_err());
        let bytes = SaveGame {
            car: None,
            other_cars: Vec::new(),
            crafts: Vec::new(),
            height_m: None,
            in_use: Vec::new(),
            errand: None,
            regard: Vec::new(),
            homes: Vec::new(),
            company: Vec::new(),
            ..sample()
        }
        .encode();
        assert!(
            bytes[bytes.len() - 5 - LASTING_BYTES..]
                .iter()
                .all(|byte| *byte == 0)
        );
        assert_eq!(SaveGame::decode(&bytes).map(|save| save.car), Ok(None));
    }
}
