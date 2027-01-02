//! Several servers sharing one map, and a player passed between them.
//!
//! Each server looks after one [`ServerArea`] and knows its
//! [`Neighbour`]s. When a player walks out of a server's area into a
//! neighbour's, the server sends the neighbour a [`Handover`] (who they
//! are, where they stand and what they carry) and sends the player's
//! client a [`MoveTo`] with the neighbour's address. The client connects
//! there and is put where it was.
//!
//! How a handover travels between servers is the host's business. It
//! carries a key both servers were started with; a server takes no
//! handover without it.

use crate::company::{KeptCompanion, read_company, write_company};
use crate::errand::{KeptErrand, read_errand, write_errand};
use crate::fit::{CarFit, read_dirt, read_parts, write_dirt, write_parts};
use crate::home::{KeptHome, read_homes, write_homes};
use crate::lasting::{read_stunts, write_stunts};
use crate::lobby::{begin, open};
use crate::look::CarLook;
use crate::mission::{KeptMissions, read_missions, write_missions};
use crate::opinion::{KeptMeeting, read_met, read_regard, write_met, write_regard};
use crate::stow::{read_boot, read_stolen, write_boot, write_stolen};
use crate::trade::{KeptWork, read_work, write_work};
use crate::{NetId, Snapshot};
use ow_math::DVec3;
use ow_vehicles::Parts;
use ow_wire::WireError;

/// The four bytes a [`Handover`] begins with.
pub const HANDOVER_MAGIC: [u8; 4] = *b"OWHO";
/// The four bytes an [`Across`] begins with.
pub const ACROSS_MAGIC: [u8; 4] = *b"OWAX";
/// The four bytes a [`MoveTo`] begins with.
pub const MOVE_TO_MAGIC: [u8; 4] = *b"OWMV";
/// The radius of the sphere distances outside an area are measured on,
/// in metres.
const SPHERE_RADIUS_M: f64 = 6_371_000.0;
/// The most kinds of thing a handover may list.
const MAX_BELONGINGS: usize = 256;
/// The most players in one list of those somebody does not hear.
const MAX_UNHEARD: usize = 256;

/// Why a handover could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HandoverError {
    /// The bytes were not a handover.
    Wire(WireError),
    /// A place off the globe, a number that is not one, or too long a
    /// list.
    OutOfRange,
}

impl std::fmt::Display for HandoverError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Wire(error) => write!(f, "{error}"),
            Self::OutOfRange => write!(f, "a value in the handover is out of range"),
        }
    }
}

impl std::error::Error for HandoverError {}

impl From<WireError> for HandoverError {
    fn from(error: WireError) -> Self {
        Self::Wire(error)
    }
}

/// The part of the map one server looks after: a box of latitude and
/// longitude. It must not cross the 180th meridian.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ServerArea {
    /// The southern edge, in radians.
    pub south_rad: f64,
    /// The western edge, in radians.
    pub west_rad: f64,
    /// The northern edge, in radians.
    pub north_rad: f64,
    /// The eastern edge, in radians.
    pub east_rad: f64,
}

impl ServerArea {
    /// Whether a place, in radians, is inside the area. The southern
    /// and western edges are inside; the northern and eastern are not,
    /// so areas that share an edge share no place.
    pub fn contains(&self, latitude_rad: f64, longitude_rad: f64) -> bool {
        (self.south_rad..self.north_rad).contains(&latitude_rad)
            && (self.west_rad..self.east_rad).contains(&longitude_rad)
    }

    /// How far outside the area a place is, in metres; zero inside.
    pub fn outside_m(&self, latitude_rad: f64, longitude_rad: f64) -> f64 {
        let north_south_rad = (self.south_rad - latitude_rad)
            .max(latitude_rad - self.north_rad)
            .max(0.0);
        let east_west_rad = (self.west_rad - longitude_rad)
            .max(longitude_rad - self.east_rad)
            .max(0.0);
        (north_south_rad * SPHERE_RADIUS_M)
            .hypot(east_west_rad * latitude_rad.cos() * SPHERE_RADIUS_M)
    }
}

/// Another server of the same map.
#[derive(Debug, Clone, PartialEq)]
pub struct Neighbour {
    /// What the server calls itself.
    pub name: String,
    /// Where a client connects to it, as the client's network adapter
    /// takes it.
    pub address: String,
    /// The part of the map it looks after.
    pub area: ServerArea,
}

/// The car a player was driving as they were passed on. It goes with
/// them: the server they leave takes it out of its world.
#[derive(Debug, Clone, PartialEq)]
pub struct HandedCar {
    /// The compass direction the car faces, in radians.
    pub heading_rad: f64,
    /// How fast it goes forwards, in metres per second. Negative in
    /// reverse.
    pub speed_m_s: f32,
    /// The share of its strength it has left, from 0 to 1.
    pub health: f32,
    /// What colour it is.
    pub look: CarLook,
    /// What is in its tank and what has been fitted to it.
    pub fit: CarFit,
    /// What lies in its boot.
    pub boot: Vec<crate::KeptThing>,
}

/// What a player may ride over an edge between servers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RideKind {
    /// A motorcycle.
    Motorcycle,
    /// A bicycle.
    Bicycle,
    /// A boat.
    Boat,
    /// A submersible.
    Submersible,
    /// An aeroplane.
    Aeroplane,
    /// A helicopter.
    Helicopter,
    /// A sailing dinghy.
    Dinghy,
    /// A jet ski.
    JetSki,
    /// An electric scooter on hire.
    Scooter,
    /// An aeroplane on floats.
    Seaplane,
    /// A horse.
    Horse,
    /// A bicycle on hire from a dock.
    DockBicycle,
    /// A paddleboard.
    Paddleboard,
    /// A windsurfing board.
    Windsurfer,
    /// A dirt bike.
    DirtBike,
    /// A kayak.
    Kayak,
    /// A jet.
    Jet,
    /// A heavy helicopter.
    HeavyHelicopter,
    /// A forklift.
    Forklift,
    /// A pallet truck.
    PalletTruck,
    /// A small digger.
    Digger,
}

impl RideKind {
    /// Every kind, in the order of their numbers on the wire.
    pub const ALL: &'static [Self] = &[
        Self::Motorcycle,
        Self::Bicycle,
        Self::Boat,
        Self::Submersible,
        Self::Aeroplane,
        Self::Helicopter,
        Self::Dinghy,
        Self::JetSki,
        Self::Scooter,
        Self::Seaplane,
        Self::Horse,
        Self::DockBicycle,
        Self::Paddleboard,
        Self::Windsurfer,
        Self::DirtBike,
        Self::Kayak,
        Self::Jet,
        Self::HeavyHelicopter,
        Self::Forklift,
        Self::PalletTruck,
        Self::Digger,
    ];

    /// The number that stands for this kind in a handover. Never zero.
    pub(crate) fn tag(self) -> u8 {
        match self {
            Self::Motorcycle => 1,
            Self::Bicycle => 2,
            Self::Boat => 3,
            Self::Submersible => 4,
            Self::Aeroplane => 5,
            Self::Helicopter => 6,
            Self::Dinghy => 7,
            Self::JetSki => 8,
            Self::Scooter => 9,
            Self::Seaplane => 10,
            Self::Horse => 11,
            Self::DockBicycle => 12,
            Self::Paddleboard => 13,
            Self::Windsurfer => 14,
            Self::DirtBike => 15,
            Self::Kayak => 16,
            Self::Jet => 17,
            Self::HeavyHelicopter => 18,
            Self::Forklift => 19,
            Self::PalletTruck => 20,
            Self::Digger => 21,
        }
    }

    /// The kind a number in a handover stands for.
    pub(crate) fn of_tag(tag: u8) -> Option<Self> {
        Self::ALL.iter().copied().find(|kind| kind.tag() == tag)
    }

    /// True for what keeps to the ground, and so arrives at the height
    /// of the ground whatever height it left at.
    pub fn keeps_to_the_ground(self) -> bool {
        matches!(
            self,
            Self::Motorcycle
                | Self::Bicycle
                | Self::Scooter
                | Self::Horse
                | Self::DockBicycle
                | Self::DirtBike
                | Self::Forklift
                | Self::PalletTruck
                | Self::Digger
        )
    }

    /// True for what lies on or in the water and can go astern there.
    pub fn floats(self) -> bool {
        matches!(
            self,
            Self::Boat
                | Self::Submersible
                | Self::Dinghy
                | Self::JetSki
                | Self::Paddleboard
                | Self::Windsurfer
                | Self::Kayak
        )
    }

    /// True for what flies, and so can be told from what stands on the
    /// ground.
    pub fn flies(self) -> bool {
        matches!(
            self,
            Self::Aeroplane | Self::Helicopter | Self::Seaplane | Self::Jet | Self::HeavyHelicopter
        )
    }
}

/// What a player was riding as they were passed on. It goes with them:
/// the server they leave takes it out of its world.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HandedRide {
    /// What it is.
    pub kind: RideKind,
    /// The compass direction it points, in radians.
    pub heading_rad: f64,
    /// How fast it goes over the ground or through the water, in metres
    /// per second. Negative for a boat or a submersible going astern.
    pub speed_m_s: f32,
    /// How high it is above the ellipsoid, in metres. Negative for a
    /// submersible under the sea.
    pub height_m: f64,
    /// How fast it rises, in metres per second. Negative going down.
    pub climb_m_s: f32,
    /// How far its throttle is open, from 0 to 1. Only an aeroplane's
    /// stays where it is put. A helicopter's is how fast its rotor turns.
    pub throttle: f32,
    /// True for an aeroplane or a helicopter that stands on the ground.
    pub on_ground: bool,
    /// How full its tank is, from 0 to 1. Full for what has none.
    pub fuel: f32,
    /// Which coat a horse has, by its number, or how the flaps and the wheels of an aeroplane
    /// are set: [`Rigged::to_byte`](crate::Rigged::to_byte). 0 for anything else.
    pub look: u8,
    /// The share of its strength it has left, 0 to 1.
    pub health: f32,
    /// Which of its parts hang loose or are gone.
    pub parts: Parts,
}

/// The lowest a handed vehicle may be said to be, in metres.
const MIN_HANDED_HEIGHT_M: f64 = -12_000.0;

/// The highest a handed vehicle may be said to be, in metres.
const MAX_HANDED_HEIGHT_M: f64 = 30_000.0;

/// The fastest a handed car may be said to go, in metres per second.
const MAX_HANDED_SPEED_M_S: f32 = 340.0;

/// A player, as one server passes them to another.
#[derive(Debug, Clone, PartialEq)]
pub struct Handover {
    /// The private number the player's device says hello with.
    pub token: u64,
    /// The name they went by.
    pub name: String,
    /// Where they stand: latitude, in radians.
    pub latitude_rad: f64,
    /// Where they stand: longitude, in radians.
    pub longitude_rad: f64,
    /// The compass direction they face, in radians.
    pub facing_rad: f64,
    /// Their health, from 0 to 1 of full.
    pub health: f32,
    /// Their money, in cents.
    pub money_cents: i64,
    /// What they carry: each thing's identifier and how many.
    pub belongings: Vec<(String, u32)>,
    /// How many of those things belong to somebody else.
    pub stolen: Vec<(String, u32)>,
    /// Which of those things they wear and hold.
    pub in_use: Vec<String>,
    /// The errand they are on, if any.
    pub errand: Option<KeptErrand>,
    /// What people think of them: the number each is known by, and from -1
    /// for the worst to 1.
    pub regard: Vec<(u64, f32)>,
    /// Who has met them, and when that was last.
    pub met: Vec<KeptMeeting>,
    /// The best they did of each kind of stunt.
    pub stunts: crate::KeptStunts,
    /// The houses they own.
    pub homes: Vec<KeptHome>,
    /// The people they have hired who are with them.
    pub company: Vec<KeptCompanion>,
    /// The missions they have been through and the one they are on.
    pub missions: KeptMissions,
    /// The orders they take round and the shops they own.
    pub work: KeptWork,
    /// The car they are driving, which stands where they are.
    pub car: Option<HandedCar>,
    /// What they are riding, which is where they are. Nobody both
    /// drives and rides.
    pub ride: Option<HandedRide>,
    /// The group they are in, so that friends who cross one after the other are
    /// together again.
    pub group: Option<HandedGroup>,
    /// The private number of whoever drives, steers or flies what they ride along in and
    /// crosses with them; 0 for nobody.
    pub rides_with: u64,
    /// Whom they have chosen not to hear.
    pub unheard: Unheard,
}

/// Whom a player does not hear, by the private numbers of the others' devices.
/// Only the servers of a map ever see it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Unheard {
    /// Those they have muted.
    pub muted: Vec<u64>,
    /// Those they have blocked: neither hears the other.
    pub blocked: Vec<u64>,
}

/// A player's place in a group, as one server hands it to another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandedGroup {
    /// The number the servers of the map know the group by.
    pub number: u128,
    /// The player's own invitation.
    pub invitation: String,
    /// Whether they hide where they are.
    pub hides: bool,
}

impl Handover {
    /// Encodes the handover with the key the servers share.
    pub fn encode(&self, key: u64) -> Vec<u8> {
        let mut w = begin(HANDOVER_MAGIC);
        w.u64(key);
        w.u64(self.token);
        w.string(&self.name);
        w.f64(self.latitude_rad);
        w.f64(self.longitude_rad);
        w.f64(self.facing_rad);
        w.f32(self.health);
        w.signed_varint(self.money_cents);
        w.varint(self.belongings.len() as u64);
        for (item, count) in &self.belongings {
            w.string(item);
            w.varint(u64::from(*count));
        }
        write_stolen(&mut w, &self.stolen);
        w.varint(self.in_use.len() as u64);
        for item in &self.in_use {
            w.string(item);
        }
        write_errand(&mut w, self.errand.as_ref());
        write_regard(&mut w, &self.regard);
        write_met(&mut w, &self.met);
        write_stunts(&mut w, &self.stunts);
        write_homes(&mut w, &self.homes);
        write_company(&mut w, &self.company);
        write_missions(&mut w, &self.missions);
        write_work(&mut w, &self.work);
        w.u64(self.rides_with);
        w.bool(self.group.is_some());
        if let Some(group) = &self.group {
            w.u64((group.number >> 64) as u64);
            w.u64(group.number as u64);
            w.string(&group.invitation);
            w.bool(group.hides);
        }
        for list in [&self.unheard.muted, &self.unheard.blocked] {
            let kept = list.len().min(MAX_UNHEARD);
            w.varint(kept as u64);
            list.iter().take(kept).for_each(|token| w.u64(*token));
        }
        match &self.car {
            None => w.u8(0),
            Some(car) => {
                w.u8(1);
                w.f64(car.heading_rad);
                w.f32(car.speed_m_s);
                w.f32(car.health);
                car.look.write(&mut w);
                car.fit.write(&mut w);
                write_parts(&mut w, car.fit.parts);
                write_dirt(&mut w, car.fit.dirt);
                write_boot(&mut w, &car.boot);
            }
        }
        match &self.ride {
            None => w.u8(0),
            Some(ride) => {
                w.u8(ride.kind.tag());
                w.f64(ride.heading_rad);
                w.f32(ride.speed_m_s);
                w.f64(ride.height_m);
                w.f32(ride.climb_m_s);
                w.f32(ride.throttle);
                w.u8(u8::from(ride.on_ground));
                w.f32(ride.fuel);
                w.u8(ride.look);
                w.f32(ride.health);
                write_parts(&mut w, ride.parts);
            }
        }
        w.into_bytes()
    }

    /// Decodes a handover and the key it came with, rejecting anything
    /// malformed, not finite, or off the globe.
    pub fn decode(bytes: &[u8]) -> Result<(u64, Self), HandoverError> {
        let mut r = open(bytes, HANDOVER_MAGIC)?;
        let key = r.u64()?;
        let token = r.u64()?;
        let name = r.string()?.to_owned();
        let latitude_rad = r.f64()?;
        let longitude_rad = r.f64()?;
        let facing_rad = r.f64()?;
        let health = r.f32()?;
        let money_cents = r.signed_varint()?;
        let count = r.count(2)?;
        if count > MAX_BELONGINGS
            || !(-std::f64::consts::FRAC_PI_2..=std::f64::consts::FRAC_PI_2).contains(&latitude_rad)
            || !(-std::f64::consts::PI..=std::f64::consts::PI).contains(&longitude_rad)
            || !facing_rad.is_finite()
            || !(0.0..=1.0).contains(&health)
        {
            return Err(HandoverError::OutOfRange);
        }
        let mut belongings = Vec::with_capacity(count);
        for _ in 0..count {
            let item = r.string()?.to_owned();
            let held = r.varint()?.min(u64::from(u32::MAX)) as u32;
            belongings.push((item, held));
        }
        let stolen = read_stolen(&mut r)?.ok_or(HandoverError::OutOfRange)?;
        let count = r.count(1)?;
        if count > MAX_BELONGINGS {
            return Err(HandoverError::OutOfRange);
        }
        let mut in_use = Vec::with_capacity(count);
        for _ in 0..count {
            in_use.push(r.string()?.to_owned());
        }
        let errand = read_errand(&mut r)?.ok_or(HandoverError::OutOfRange)?;
        let regard = read_regard(&mut r)?.ok_or(HandoverError::OutOfRange)?;
        let met = read_met(&mut r)?.ok_or(HandoverError::OutOfRange)?;
        let stunts = read_stunts(&mut r)?.ok_or(HandoverError::OutOfRange)?;
        let homes = read_homes(&mut r)?.ok_or(HandoverError::OutOfRange)?;
        let company = read_company(&mut r)?.ok_or(HandoverError::OutOfRange)?;
        let missions = read_missions(&mut r, true)?.ok_or(HandoverError::OutOfRange)?;
        let work = read_work(&mut r)?.ok_or(HandoverError::OutOfRange)?;
        let rides_with = r.u64()?;
        let group = if r.bool()? {
            let number = u128::from(r.u64()?) << 64 | u128::from(r.u64()?);
            Some(HandedGroup {
                number,
                invitation: r.string()?.to_owned(),
                hides: r.bool()?,
            })
        } else {
            None
        };
        let mut unheard = Unheard::default();
        for list in [&mut unheard.muted, &mut unheard.blocked] {
            let count = r.count(8)?;
            if count > MAX_UNHEARD {
                return Err(HandoverError::OutOfRange);
            }
            for _ in 0..count {
                list.push(r.u64()?);
            }
        }
        let car = match r.u8()? {
            0 => None,
            1 => {
                let mut car = HandedCar {
                    heading_rad: r.f64()?,
                    speed_m_s: r.f32()?,
                    health: r.f32()?,
                    look: CarLook::read(&mut r)?.ok_or(HandoverError::OutOfRange)?,
                    fit: CarFit::read(&mut r)?.ok_or(HandoverError::OutOfRange)?,
                    boot: Vec::new(),
                };
                car.fit.parts = read_parts(&mut r)?.ok_or(HandoverError::OutOfRange)?;
                car.fit.dirt = read_dirt(&mut r)?.ok_or(HandoverError::OutOfRange)?;
                car.boot = read_boot(&mut r)?.ok_or(HandoverError::OutOfRange)?;
                if !car.heading_rad.is_finite()
                    || !(-MAX_HANDED_SPEED_M_S..=MAX_HANDED_SPEED_M_S).contains(&car.speed_m_s)
                    || !(0.0..=1.0).contains(&car.health)
                {
                    return Err(HandoverError::OutOfRange);
                }
                Some(car)
            }
            _ => return Err(HandoverError::OutOfRange),
        };
        let ride = match r.u8()? {
            0 => None,
            tag => {
                let Some(kind) = RideKind::of_tag(tag) else {
                    return Err(HandoverError::OutOfRange);
                };
                let ride = HandedRide {
                    kind,
                    heading_rad: r.f64()?,
                    speed_m_s: r.f32()?,
                    height_m: r.f64()?,
                    climb_m_s: r.f32()?,
                    throttle: r.f32()?,
                    on_ground: match r.u8()? {
                        0 => false,
                        1 => true,
                        _ => return Err(HandoverError::OutOfRange),
                    },
                    fuel: r.f32()?,
                    look: r.u8()?,
                    health: r.f32()?,
                    parts: read_parts(&mut r)?.ok_or(HandoverError::OutOfRange)?,
                };
                let slowest = if kind.floats() {
                    -MAX_HANDED_SPEED_M_S
                } else {
                    0.0
                };
                if !ride.heading_rad.is_finite()
                    || !(slowest..=MAX_HANDED_SPEED_M_S).contains(&ride.speed_m_s)
                    || !(MIN_HANDED_HEIGHT_M..=MAX_HANDED_HEIGHT_M).contains(&ride.height_m)
                    || !(-MAX_HANDED_SPEED_M_S..=MAX_HANDED_SPEED_M_S).contains(&ride.climb_m_s)
                    || !(0.0..=1.0).contains(&ride.throttle)
                    || !(0.0..=1.0).contains(&ride.fuel)
                    || !(0.0..=1.0).contains(&ride.health)
                    || (ride.on_ground && !kind.flies())
                    || car.is_some()
                {
                    return Err(HandoverError::OutOfRange);
                }
                Some(ride)
            }
        };
        Ok((
            key,
            Self {
                token,
                name,
                latitude_rad,
                longitude_rad,
                facing_rad,
                health,
                money_cents,
                belongings,
                stolen,
                in_use,
                errand,
                regard,
                met,
                stunts,
                homes,
                company,
                missions,
                work,
                car,
                ride,
                group,
                rides_with,
                unheard,
            },
        ))
    }
}

/// What one server shows a neighbour of what is near the edge between
/// them, so that the neighbour's players can see over it.
#[derive(Debug, Clone, PartialEq)]
pub struct Across {
    /// What the server showing it calls itself.
    pub from: String,
    /// The moment in that server's world, in seconds since the start of
    /// 1970, so that servers of one map can keep one clock. Whoever
    /// reads it must not trust it to be a number.
    pub world_seconds: f64,
    /// The entities near the edge, as that server has them. Their
    /// identifiers are that server's own.
    pub shown: Snapshot,
    /// The names of the players among them, by their identifiers there.
    pub names: Vec<(NetId, String)>,
    /// Which of them are nobody's, by their identifiers there:
    /// townspeople, cars in traffic and vehicles left standing.
    pub roaming: Vec<NetId>,
    /// Where that server's players who can see over the edge are, in
    /// Earth-centred metres. The server told puts its own townspeople
    /// and traffic out for them as it does for its own players.
    pub viewers: Vec<DVec3>,
}

/// The furthest from the middle of the Earth a viewer may be said to be,
/// in metres.
const MAX_VIEWER_FROM_MIDDLE_M: f64 = 1.0e7;

impl Across {
    /// Encodes the message with the key the servers share.
    pub fn encode(&self, key: u64) -> Vec<u8> {
        let mut w = begin(ACROSS_MAGIC);
        w.u64(key);
        w.string(&self.from);
        w.f64(self.world_seconds);
        w.bytes(&self.shown.encode());
        w.varint(self.names.len() as u64);
        for (id, name) in &self.names {
            w.varint(id.0);
            w.string(name);
        }
        w.varint(self.roaming.len() as u64);
        for id in &self.roaming {
            w.varint(id.0);
        }
        w.varint(self.viewers.len() as u64);
        for at in &self.viewers {
            w.f64(at.x);
            w.f64(at.y);
            w.f64(at.z);
        }
        w.into_bytes()
    }

    /// Decodes the message and the key it came with, rejecting anything
    /// malformed.
    pub fn decode(bytes: &[u8]) -> Result<(u64, Self), WireError> {
        let mut r = open(bytes, ACROSS_MAGIC)?;
        let key = r.u64()?;
        let from = r.string()?.to_owned();
        let world_seconds = r.f64()?;
        let shown = Snapshot::decode(r.bytes()?)?;
        let count = r.count(2)?;
        let mut names = Vec::with_capacity(count);
        for _ in 0..count {
            let id = NetId(r.varint()?);
            names.push((id, r.string()?.to_owned()));
        }
        let count = r.count(1)?;
        let mut roaming = Vec::with_capacity(count);
        for _ in 0..count {
            roaming.push(NetId(r.varint()?));
        }
        let count = r.count(24)?;
        let mut viewers = Vec::with_capacity(count);
        for _ in 0..count {
            let at = DVec3::new(r.f64()?, r.f64()?, r.f64()?);
            // One that is nowhere on the Earth is left out, not a reason
            // to leave out the rest.
            if at.length() < MAX_VIEWER_FROM_MIDDLE_M {
                viewers.push(at);
            }
        }
        Ok((
            key,
            Self {
                from,
                world_seconds,
                shown,
                names,
                roaming,
                viewers,
            },
        ))
    }
}

/// A server telling a client that another server has it now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoveTo {
    /// What the other server calls itself.
    pub server_name: String,
    /// Where to connect to it.
    pub address: String,
}

impl MoveTo {
    /// Encodes the message to bytes.
    pub fn encode(&self) -> Vec<u8> {
        let mut w = begin(MOVE_TO_MAGIC);
        w.string(&self.server_name);
        w.string(&self.address);
        w.into_bytes()
    }

    /// Decodes the message, rejecting anything malformed.
    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut r = open(bytes, MOVE_TO_MAGIC)?;
        Ok(Self {
            server_name: r.string()?.to_owned(),
            address: r.string()?.to_owned(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_vehicles::Held;

    fn someone() -> Handover {
        Handover {
            token: 77,
            name: "Ada".to_owned(),
            latitude_rad: 0.59,
            longitude_rad: -2.07,
            facing_rad: 1.5,
            health: 0.75,
            money_cents: -250,
            belongings: vec![("water".to_owned(), 2), ("rod".to_owned(), 1)],
            stolen: vec![("rod".to_owned(), 1)],
            in_use: vec!["rod".to_owned()],
            errand: Some(KeptErrand {
                asked_by: 77,
                shop: "Palm Kite Cafe".to_owned(),
                latitude_rad: 0.5901,
                longitude_rad: -2.0701,
                height_m: 8.0,
                pays_cents: 850,
                left_s: 240.0,
            }),
            regard: vec![(5, -0.6), (77, 0.4)],
            met: vec![KeptMeeting {
                id: 77,
                last_day: 20_455,
                times: 3,
                deed: 4,
            }],
            stunts: [1.0, 0.0, 2.5, 0.0, 0.0, 40.0, 0.0],
            company: vec![KeptCompanion {
                id: 5,
                left_s: 240.0,
            }],
            missions: crate::mission::example(),
            work: crate::trade::example(),
            homes: vec![KeptHome {
                latitude_rad: 0.59,
                longitude_rad: -2.07,
                height_m: 9.5,
                paid_cents: 84_000,
                stored: vec![("bat".to_owned(), 1)],
            }],
            car: None,
            ride: None,
            group: Some(HandedGroup {
                number: 5 << 64 | 9,
                invitation: "abcdefghjkmnpqrs".to_owned(),
                hides: true,
            }),
            rides_with: 77,
            unheard: Unheard {
                muted: vec![3, u64::MAX],
                blocked: vec![4],
            },
        }
    }

    #[test]
    fn what_is_ridden_goes_with_its_rider() {
        for kind in RideKind::ALL.iter().copied() {
            let mut rider = someone();
            rider.ride = Some(HandedRide {
                kind,
                heading_rad: 1.5,
                speed_m_s: 9.0,
                height_m: 31.5,
                climb_m_s: -2.0,
                throttle: 0.75,
                on_ground: kind.flies(),
                fuel: 0.4,
                look: 0,
                health: 0.7,
                parts: Parts::WHOLE.with(1, Held::Off),
            });
            assert_eq!(
                Handover::decode(&rider.encode(42)).unwrap(),
                (42, rider.clone())
            );
            for spoil in [
                |ride: &mut HandedRide| ride.speed_m_s = 400.0,
                |ride: &mut HandedRide| ride.fuel = 1.5,
                |ride: &mut HandedRide| ride.health = -0.5,
                |ride: &mut HandedRide| ride.speed_m_s = -400.0,
                |ride: &mut HandedRide| ride.heading_rad = f64::INFINITY,
                |ride: &mut HandedRide| ride.height_m = f64::NAN,
                |ride: &mut HandedRide| ride.height_m = 1.0e6,
                |ride: &mut HandedRide| ride.climb_m_s = 900.0,
                |ride: &mut HandedRide| ride.throttle = 1.5,
            ] {
                let mut bad = rider.clone();
                if let Some(ride) = &mut bad.ride {
                    spoil(ride);
                }
                assert!(Handover::decode(&bad.encode(42)).is_err());
            }
            // Only what floats goes astern, and only what
            // flies is told from what stands.
            let mut astern = rider.clone();
            let mut wheels = rider.clone();
            if let (Some(back), Some(down)) = (&mut astern.ride, &mut wheels.ride) {
                back.speed_m_s = -1.0;
                down.on_ground = true;
            }
            assert_eq!(Handover::decode(&astern.encode(42)).is_ok(), kind.floats());
            assert_eq!(Handover::decode(&wheels.encode(42)).is_ok(), kind.flies());
            // Nobody both drives and rides.
            let mut both = rider.clone();
            both.car = Some(HandedCar {
                heading_rad: 0.0,
                speed_m_s: 0.0,
                health: 1.0,
                look: CarLook::as_made([0.3, 0.3, 0.3]),
                fit: CarFit::default(),
                boot: Vec::new(),
            });
            assert!(Handover::decode(&both.encode(42)).is_err());
        }
    }

    #[test]
    fn a_driven_car_goes_with_its_driver() {
        let mut driver = someone();
        driver.car = Some(HandedCar {
            heading_rad: 1.5,
            speed_m_s: 12.5,
            health: 0.5,
            look: CarLook {
                made_rgb: [0.6, 0.1, 0.1],
                now_rgb: [0.1, 0.2, 0.5],
            },
            fit: CarFit {
                fuel: 0.2,
                stages: [0, 1, 2],
                parts: Parts::WHOLE.with(8, Held::Off).with(0, Held::Loose),
                dirt: 0.6,
            },
            boot: vec![crate::KeptThing {
                item: "bat".to_owned(),
                count: 2,
                stolen: 1,
            }],
        });
        assert_eq!(
            Handover::decode(&driver.encode(42)).unwrap(),
            (42, driver.clone())
        );
        for spoil in [
            |car: &mut HandedCar| car.speed_m_s = 400.0,
            |car: &mut HandedCar| car.health = 1.5,
            |car: &mut HandedCar| car.fit.fuel = -0.5,
            |car: &mut HandedCar| car.fit.dirt = 1.5,
            |car: &mut HandedCar| car.look.now_rgb[1] = 1.5,
            |car: &mut HandedCar| car.heading_rad = f64::NAN,
        ] {
            let mut bad = driver.clone();
            if let Some(car) = &mut bad.car {
                spoil(car);
            }
            assert!(Handover::decode(&bad.encode(42)).is_err());
        }
        // A marker that is neither "no car" nor "a car" is refused.
        let mut bytes = someone().encode(42);
        if let Some(last) = bytes.last_mut() {
            *last = 7;
        }
        assert!(Handover::decode(&bytes).is_err());
    }

    #[test]
    fn a_handover_survives_the_wire_with_its_key() {
        let bytes = someone().encode(42);
        assert_eq!(Handover::decode(&bytes).unwrap(), (42, someone()));
        assert_eq!(
            crate::message_kind(&bytes),
            Some(crate::MessageKind::Handover)
        );
    }

    #[test]
    fn a_handover_off_the_globe_or_cut_short_is_refused() {
        let mut far = someone();
        far.latitude_rad = 2.0;
        assert!(Handover::decode(&far.encode(1)).is_err());
        let mut odd = someone();
        odd.health = f32::NAN;
        assert!(Handover::decode(&odd.encode(1)).is_err());
        let bytes = someone().encode(1);
        assert!(Handover::decode(&bytes[..bytes.len() - 3]).is_err());
    }

    #[test]
    fn what_is_shown_across_survives_the_wire_with_its_key() {
        let across = Across {
            from: "West".to_owned(),
            world_seconds: 1_726_948_440.5,
            shown: Snapshot {
                tick: 9,
                entities: vec![crate::ReplicatedEntity {
                    id: crate::NetId(4),
                    transform: ow_math::Transform::from_translation(ow_math::DVec3::new(
                        1.0, 2.0, 3.0,
                    )),
                    appearance: crate::Appearance::Hidden,
                    guise: None,
                }],
            },
            names: vec![(crate::NetId(4), "Ada".to_owned())],
            roaming: vec![crate::NetId(6), crate::NetId(900)],
            viewers: vec![DVec3::new(-2.5e6, -4.6e6, 3.5e6)],
        };
        let bytes = across.encode(5);
        assert_eq!(Across::decode(&bytes).unwrap(), (5, across.clone()));
        assert_eq!(
            crate::message_kind(&bytes),
            Some(crate::MessageKind::Across)
        );
        assert!(Across::decode(&bytes[..bytes.len() - 2]).is_err());
        // A viewer who is nowhere on the Earth is left out.
        let mut lost = across.clone();
        lost.viewers.push(DVec3::new(f64::NAN, 0.0, 0.0));
        lost.viewers.push(DVec3::new(1.0e12, 0.0, 0.0));
        assert_eq!(Across::decode(&lost.encode(5)).unwrap(), (5, across));
    }

    #[test]
    fn a_move_survives_the_wire() {
        let to = MoveTo {
            server_name: "East".to_owned(),
            address: "ws://east.example:7000".to_owned(),
        };
        assert_eq!(MoveTo::decode(&to.encode()).unwrap(), to);
    }

    #[test]
    fn areas_that_share_an_edge_share_no_place() {
        let west = ServerArea {
            south_rad: 0.5,
            west_rad: -2.1,
            north_rad: 0.6,
            east_rad: -2.0,
        };
        let east = ServerArea {
            west_rad: -2.0,
            east_rad: -1.9,
            ..west
        };
        assert!(west.contains(0.55, -2.05) && !east.contains(0.55, -2.05));
        assert!(east.contains(0.55, -2.0) && !west.contains(0.55, -2.0));
        assert_eq!(west.outside_m(0.55, -2.05), 0.0);
        // A millionth of a radian of longitude at this latitude is 5.4 m.
        let out_m = west.outside_m(0.55, -2.0 + 1.0e-6);
        assert!((out_m - 5.43).abs() < 0.05, "{out_m}");
    }
}
