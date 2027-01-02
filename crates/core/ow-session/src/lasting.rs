//! What a save holds of a world that lasts: everyone who was in it, their pets, and
//! what is known of each thing that is not as built.

use crate::company::{KeptCompanion, read_company, write_company};
use crate::errand::{KeptErrand, read_errand, write_errand};
use crate::handover::{HandedGroup, read_group, write_group};
use crate::home::{KeptHome, read_homes, write_homes};
use crate::mission::{KeptMissions, Written, read_missions, write_missions};
use crate::opinion::{read_regard, write_regard};
use crate::trade::KeptWork;
use ow_destruction::{ObjectKey, ObjectKind};
use ow_geo::TileId;
use ow_wire::{ByteReader, ByteWriter, WireError};
use std::f64::consts::{FRAC_PI_2, PI};

/// The most players besides the one it is of that a save holds.
pub const MAX_KEPT_PLAYERS: usize = 1_024;
/// The most pets a save may hold, and the bytes each takes.
pub const MAX_KEPT_PETS: usize = 1_024;
const PET_BYTES: usize = 3 + 4 + 8 + 3 * 8 + 1;
/// The most things a save says more of than what state they are in.
pub const MAX_KEPT_MARKS: usize = 65_536;
/// The most kinds of thing one player may carry.
const MAX_STACKS: usize = 4_096;
/// How many parts of a body can hurt.
const REGIONS: usize = 4;
/// The least bytes one player takes: their number, three places and directions, when they left
/// and how they are.
const LEAST_PLAYER_BYTES: usize = 60;
/// The least bytes the record of one thing takes: its tile, its number and since when.
const LEAST_MARK_BYTES: usize = 14;

/// How many kinds of stunt the best of is kept.
pub const KEPT_STUNTS: usize = 7;
/// The best somebody did of each kind of stunt: metres, or turns for flips; 0 for none.
pub type KeptStunts = [f32; KEPT_STUNTS];

/// Writes the best stunts of a player.
pub(crate) fn write_stunts(to: &mut ByteWriter, stunts: &KeptStunts) {
    for best in stunts {
        to.f32(*best);
    }
}

/// Reads the best stunts of a player: `None` inside when they cannot be.
pub(crate) fn read_stunts(from: &mut ByteReader<'_>) -> Result<Option<KeptStunts>, WireError> {
    let mut stunts = KeptStunts::default();
    for best in &mut stunts {
        *best = from.f32()?;
    }
    let is_sound = stunts.iter().all(|best| best.is_finite() && *best >= 0.0);
    Ok(is_sound.then_some(stunts))
}

/// How a player is, besides their health.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct KeptBearing {
    /// How hurt their head, body, arms and legs are, 0 to 1 each.
    pub hurt: [f32; REGIONS],
    /// How much attention of the law they have drawn, in the units of the `law` rules.
    pub heat: f32,
    /// The number of the person they go on as since they died, or 0 for who they were at first.
    pub somebody: u64,
    /// Whether their life has ended for good.
    pub is_over: bool,
}

impl KeptBearing {
    fn is_sound(&self) -> bool {
        self.hurt.iter().all(|hurt| (0.0..=1.0).contains(hurt))
            && self.heat.is_finite()
            && self.heat >= 0.0
    }
}

/// Someone who plays in a world that is kept, and what they had when it was saved or
/// when they left.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct KeptPlayer {
    /// The private number of their device, by which they are known when they come again.
    pub token: u64,
    /// The latitude of where they were, in radians.
    pub latitude_rad: f64,
    /// Its longitude, in radians.
    pub longitude_rad: f64,
    /// How high they stood, in metres above the ellipsoid, if that is known.
    pub height_m: Option<f64>,
    /// The compass direction they faced, in radians.
    pub facing_rad: f64,
    /// Their health, 0 to 1.
    pub health: f32,
    /// How they are besides.
    pub bearing: KeptBearing,
    /// The best they did of each kind of stunt.
    pub stunts: KeptStunts,
    /// Their money, in cents.
    pub money_cents: i64,
    /// What they carry: each kind of thing and how many.
    pub belongings: Vec<(String, u32)>,
    /// How many of those things belong to somebody else.
    pub stolen: Vec<(String, u32)>,
    /// Which of those things they wear and hold.
    pub in_use: Vec<String>,
    /// The errand they are on, if any.
    pub errand: Option<KeptErrand>,
    /// What people think of them: the number each is known by, and from -1 for the worst to 1.
    pub regard: Vec<(u64, f32)>,
    /// The houses they own.
    pub homes: Vec<KeptHome>,
    /// The people they have hired who are with them.
    pub company: Vec<KeptCompanion>,
    /// The missions they have been through and the one they are on.
    pub missions: KeptMissions,
    /// The orders they take round and the shops they own.
    pub work: KeptWork,
    /// The moment in the world they were last in it, in seconds since 1970 UTC.
    pub last_here_s: f64,
    /// The group they are in, if it can be known again.
    pub group: Option<HandedGroup>,
}

impl KeptPlayer {
    fn is_sound(&self) -> bool {
        self.token != 0
            && is_on_the_globe(self.latitude_rad, self.longitude_rad)
            && self.height_m.is_none_or(f64::is_finite)
            && self.facing_rad.is_finite()
            && (0.0..=1.0).contains(&self.health)
            && self.bearing.is_sound()
            && self.last_here_s.is_finite()
    }
}

/// An animal that is somebody's.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KeptPet {
    /// The private number of its owner's device, or 0 for the player the save is of.
    pub owner: u64,
    /// The number of its kind: 0 is a dog.
    pub kind: u8,
    /// Which of the looks and of the names of its kind it has.
    pub coat: u8,
    /// See `coat`.
    pub name: u8,
    /// How well it knows its owner, 0 to 1.
    pub trust: f32,
    /// The latitude of where it is, in radians.
    pub latitude_rad: f64,
    /// Its longitude, in radians.
    pub longitude_rad: f64,
    /// The compass direction it looks, in radians.
    pub heading_rad: f64,
    /// Whether it was told to stay.
    pub stays: bool,
}

/// What is known of a thing that is not as built, besides the state it is in. The windows of
/// a building have none of their own: they go by their building's.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KeptMark {
    /// The tile it is in.
    pub tile: TileId,
    /// Which thing of the tile it is.
    pub key: ObjectKey,
    /// The moment in the world when something was last done to it, in seconds since 1970 UTC.
    pub since_s: f64,
    /// Where it stands: latitude and longitude, in radians. It is found again by this when the
    /// tiles have been made anew and it has another number. `None` where that is not known.
    pub stands: Option<(f64, f64)>,
}

/// Whether there is such a place.
pub(crate) fn is_on_the_globe(latitude_rad: f64, longitude_rad: f64) -> bool {
    latitude_rad.abs() <= FRAC_PI_2 && longitude_rad.abs() <= PI
}

/// Writes how a player is.
pub(crate) fn write_bearing(to: &mut ByteWriter, bearing: &KeptBearing) {
    for hurt in bearing.hurt {
        to.f32(hurt);
    }
    to.f32(bearing.heat);
}

/// Writes what has become of a player.
pub(crate) fn write_fate(to: &mut ByteWriter, bearing: &KeptBearing) {
    to.u64(bearing.somebody);
    to.bool(bearing.is_over);
}

/// Reads what has become of a player.
pub(crate) fn read_fate(
    from: &mut ByteReader<'_>,
    bearing: &mut KeptBearing,
) -> Result<(), WireError> {
    bearing.somebody = from.u64()?;
    bearing.is_over = from.bool()?;
    Ok(())
}

/// Reads how a player is: `None` inside when nobody can be so.
pub(crate) fn read_bearing(from: &mut ByteReader<'_>) -> Result<Option<KeptBearing>, WireError> {
    let mut bearing = KeptBearing::default();
    for hurt in &mut bearing.hurt {
        *hurt = from.f32()?;
    }
    bearing.heat = from.f32()?;
    Ok(Some(bearing).filter(KeptBearing::is_sound))
}

/// Writes everyone besides the player a save is of.
pub(crate) fn write_players(to: &mut ByteWriter, players: &[KeptPlayer]) {
    let players = &players[..players.len().min(MAX_KEPT_PLAYERS)];
    to.varint(players.len() as u64);
    for player in players {
        to.u64(player.token);
        to.f64(player.latitude_rad);
        to.f64(player.longitude_rad);
        to.bool(player.height_m.is_some());
        if let Some(height_m) = player.height_m {
            to.f64(height_m);
        }
        to.f64(player.facing_rad);
        to.f32(player.health);
        write_bearing(to, &player.bearing);
        to.signed_varint(player.money_cents);
        to.varint(player.belongings.len() as u64);
        for (item, count) in &player.belongings {
            to.string(item);
            to.varint(u64::from(*count));
        }
        to.varint(player.in_use.len() as u64);
        for item in &player.in_use {
            to.string(item);
        }
        write_errand(to, player.errand.as_ref());
        write_regard(to, &player.regard);
        write_homes(to, &player.homes);
        write_company(to, &player.company);
        write_missions(to, &player.missions);
        to.f64(player.last_here_s);
        write_group(to, player.group.as_ref());
    }
}

/// Reads one of them, as their missions are `written`. Their group is where the numbers of
/// those are.
fn read_player(
    from: &mut ByteReader<'_>,
    written: Written,
) -> Result<Option<KeptPlayer>, WireError> {
    let mut player = KeptPlayer {
        token: from.u64()?,
        latitude_rad: from.f64()?,
        longitude_rad: from.f64()?,
        ..KeptPlayer::default()
    };
    if from.bool()? {
        player.height_m = Some(from.f64()?);
    }
    player.facing_rad = from.f64()?;
    player.health = from.f32()?;
    let Some(bearing) = read_bearing(from)? else {
        return Ok(None);
    };
    player.bearing = bearing;
    player.money_cents = from.signed_varint()?;
    let count = from.count(2)?;
    if count > MAX_STACKS {
        return Ok(None);
    }
    for _ in 0..count {
        let item = from.string()?.to_owned();
        let Ok(held) = u32::try_from(from.varint()?) else {
            return Ok(None);
        };
        player.belongings.push((item, held));
    }
    let count = from.count(1)?;
    if count > MAX_STACKS {
        return Ok(None);
    }
    for _ in 0..count {
        player.in_use.push(from.string()?.to_owned());
    }
    let Some(errand) = read_errand(from)? else {
        return Ok(None);
    };
    player.errand = errand;
    let Some(regard) = read_regard(from)? else {
        return Ok(None);
    };
    player.regard = regard;
    let Some(homes) = read_homes(from)? else {
        return Ok(None);
    };
    player.homes = homes;
    let Some(company) = read_company(from)? else {
        return Ok(None);
    };
    player.company = company;
    let Some(missions) = read_missions(from, written)? else {
        return Ok(None);
    };
    player.missions = missions;
    player.last_here_s = from.f64()?;
    if written.has_runs {
        player.group = read_group(from)?;
    }
    Ok(Some(player).filter(KeptPlayer::is_sound))
}

/// Reads everyone besides the player a save is of: `None` inside when one of them cannot be.
pub(crate) fn read_players(
    from: &mut ByteReader<'_>,
    written: Written,
) -> Result<Option<Vec<KeptPlayer>>, WireError> {
    let count = from.count(LEAST_PLAYER_BYTES)?;
    if count > MAX_KEPT_PLAYERS {
        return Ok(None);
    }
    (0..count).map(|_| read_player(from, written)).collect()
}

/// Writes the animals that are somebody's.
pub(crate) fn write_pets(to: &mut ByteWriter, pets: &[KeptPet]) {
    let pets = &pets[..pets.len().min(MAX_KEPT_PETS)];
    to.varint(pets.len() as u64);
    for pet in pets {
        to.u8(pet.kind);
        to.u8(pet.coat);
        to.u8(pet.name);
        to.f32(pet.trust);
        to.u64(pet.owner);
        to.f64(pet.latitude_rad);
        to.f64(pet.longitude_rad);
        to.f64(pet.heading_rad);
        to.bool(pet.stays);
    }
}

/// Reads the animals that are somebody's: `None` inside when one of them cannot be.
pub(crate) fn read_pets(from: &mut ByteReader<'_>) -> Result<Option<Vec<KeptPet>>, WireError> {
    let count = from.count(PET_BYTES)?;
    if count > MAX_KEPT_PETS {
        return Ok(None);
    }
    (0..count)
        .map(|_| {
            let looks = (from.u8()?, from.u8()?, from.u8()?, from.f32()?);
            read_pet(from, looks)
        })
        .collect()
}

/// Reads the one dog a save from before there were other pets may have: `None` inside when it
/// cannot be.
pub(crate) fn read_dog(from: &mut ByteReader<'_>) -> Result<Option<Vec<KeptPet>>, WireError> {
    if !from.bool()? {
        return Ok(Some(Vec::new()));
    }
    let dog = read_pet(from, (0, 0, 0, 1.0))?;
    Ok(dog.map(|dog| vec![dog]))
}

/// Reads whose a pet is and where, for one of a kind, a look, a name and trust.
fn read_pet(
    from: &mut ByteReader<'_>,
    (kind, coat, name, trust): (u8, u8, u8, f32),
) -> Result<Option<KeptPet>, WireError> {
    let pet = KeptPet {
        owner: from.u64()?,
        kind,
        coat,
        name,
        trust,
        latitude_rad: from.f64()?,
        longitude_rad: from.f64()?,
        heading_rad: from.f64()?,
        stays: from.bool()?,
    };
    let is_sound = is_on_the_globe(pet.latitude_rad, pet.longitude_rad)
        && pet.heading_rad.is_finite()
        && (0.0..=1.0).contains(&pet.trust);
    Ok(is_sound.then_some(pet))
}

/// Writes what is known of the things that are not as built.
pub(crate) fn write_marks(to: &mut ByteWriter, marks: &[KeptMark]) {
    let marks = &marks[..marks.len().min(MAX_KEPT_MARKS)];
    to.varint(marks.len() as u64);
    for mark in marks {
        to.u8(mark.tile.level);
        to.varint(u64::from(mark.tile.x));
        to.varint(u64::from(mark.tile.y));
        to.u8(mark.key.kind.number());
        to.varint(u64::from(mark.key.index));
        to.f64(mark.since_s);
        to.bool(mark.stands.is_some());
        if let Some((latitude_rad, longitude_rad)) = mark.stands {
            to.f64(latitude_rad);
            to.f64(longitude_rad);
        }
    }
}

/// Reads one of them.
fn read_mark(from: &mut ByteReader<'_>) -> Result<Option<KeptMark>, WireError> {
    let level = from.u8()?;
    let (x, y) = (from.varint()?, from.varint()?);
    let kind = ObjectKind::from_number(from.u8()?);
    let index = from.varint()?;
    let since_s = from.f64()?;
    let stands = if from.bool()? {
        Some((from.f64()?, from.f64()?))
    } else {
        None
    };
    let tile = u32::try_from(x)
        .ok()
        .zip(u32::try_from(y).ok())
        .and_then(|(x, y)| TileId::new(level, x, y));
    let (Some(tile), Some(kind), Ok(index)) = (tile, kind, u32::try_from(index)) else {
        return Ok(None);
    };
    let is_sound = since_s.is_finite() && stands.is_none_or(|(lat, lon)| is_on_the_globe(lat, lon));
    Ok(is_sound.then_some(KeptMark {
        tile,
        key: ObjectKey::new(kind, index),
        since_s,
        stands,
    }))
}

/// Reads what is known of the things that are not as built: `None` inside when one of them
/// cannot be.
pub(crate) fn read_marks(from: &mut ByteReader<'_>) -> Result<Option<Vec<KeptMark>>, WireError> {
    let count = from.count(LEAST_MARK_BYTES)?;
    if count > MAX_KEPT_MARKS {
        return Ok(None);
    }
    (0..count).map(|_| read_mark(from)).collect()
}
