//! The course of a recorded session.
//!
//! The controls alone bring a session to the same world only where every
//! sum comes out the same to the last bit: on the same build, with the
//! same physics. Anywhere else small differences grow until a player
//! walks into a wall they had walked past. So a recording also holds a
//! [`Mark`] every so many ticks: where the players and the vehicles that
//! moved were, how fast they went, and how far each player was in the
//! scenario. A replay that has strayed is put back on the nearest mark
//! and carries on from there. One that has not strayed is left alone, so
//! an exact replay stays exact.

use ow_geo::Geodetic;
use ow_math::{DVec3, Quat, Vec3};
use ow_port_net::PeerId;
use ow_session::PlayerActivity;
use ow_wire::{ByteReader, ByteWriter, WireError};

/// How often a mark is made, in ticks.
pub const MARK_EVERY_TICKS: u64 = 30;
/// The most players or vehicles one mark may name.
const MOST_IN_A_MARK: usize = 4_096;

/// What a player was in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Seated {
    /// Nothing.
    #[default]
    Nowhere,
    /// The car with this number in the session's list.
    Car(u32),
    /// The aeroplane, boat or other craft with this number in the
    /// session's list.
    Craft(u32),
}

/// A player at one moment of a session.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlayerMark {
    /// Which player.
    pub peer: PeerId,
    /// What they were doing.
    pub activity: PlayerActivity,
    /// What they were in.
    pub seated: Seated,
    /// Where their feet were.
    pub place: Geodetic,
    /// How they moved east, up and south, in metres per second.
    pub velocity: DVec3,
    /// The compass direction they faced, in radians.
    pub facing_rad: f64,
    /// Their health, in the units of the character's rules.
    pub health: f64,
    /// Their stamina, in seconds of sprinting.
    pub stamina_s: f64,
    /// Their money, in cents.
    pub money_cents: i64,
    /// The step of the scenario they were on, counted from 0; `None` when
    /// all were done or there were none.
    pub step: Option<u32>,
    /// How far into that step they were, in the unit of its goal.
    pub progress: f64,
    /// How long their attempt at a timed scenario had taken, in seconds.
    pub clock_s: f64,
}

/// A car that moved or had a driver, at one moment of a session.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CarMark {
    /// Its number in the session's list.
    pub index: u32,
    /// Where its balance point was, in Earth-centred metres.
    pub position: DVec3,
    /// How it was turned.
    pub rotation: Quat,
    /// How it moved, in metres per second.
    pub velocity: Vec3,
    /// How it spun, in radians per second.
    pub spin: Vec3,
    /// The share of its strength it had left, 0 to 1.
    pub health: f64,
}

/// An aeroplane, a boat or another craft that moved or had a rider, at
/// one moment of a session.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CraftMark {
    /// Its number in the session's list.
    pub index: u32,
    /// Where it was.
    pub place: Geodetic,
    /// How it moved east, up and south, in metres per second.
    pub velocity: DVec3,
    /// The compass direction it pointed, in radians.
    pub heading_rad: f64,
    /// How far its nose was up, in radians. Only an aeroplane's is kept.
    pub pitch_rad: f64,
    /// How far it was banked or leant to the right, in radians.
    pub bank_rad: f64,
    /// How far its throttle was open, 0 to 1.
    pub throttle: f64,
    /// Whether an aeroplane had its wheels on the ground.
    pub on_ground: bool,
}

/// Where everyone and everything they moved was after one tick.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Mark {
    /// How many ticks of the session had been run.
    pub tick: u64,
    /// The players.
    pub players: Vec<PlayerMark>,
    /// The cars.
    pub cars: Vec<CarMark>,
    /// The other vehicles.
    pub crafts: Vec<CraftMark>,
}

fn write_place(w: &mut ByteWriter, place: Geodetic) {
    w.f64(place.latitude_rad);
    w.f64(place.longitude_rad);
    w.f64(place.height_m);
}

fn read_place(r: &mut ByteReader<'_>) -> Result<Geodetic, WireError> {
    Ok(Geodetic::new(r.f64()?, r.f64()?, r.f64()?))
}

fn write_dvec(w: &mut ByteWriter, v: DVec3) {
    w.f64(v.x);
    w.f64(v.y);
    w.f64(v.z);
}

fn read_dvec(r: &mut ByteReader<'_>) -> Result<DVec3, WireError> {
    Ok(DVec3::new(r.f64()?, r.f64()?, r.f64()?))
}

fn write_vec(w: &mut ByteWriter, v: Vec3) {
    for part in v.to_array() {
        w.f32(part);
    }
}

fn read_vec(r: &mut ByteReader<'_>) -> Result<Vec3, WireError> {
    Ok(Vec3::new(r.f32()?, r.f32()?, r.f32()?))
}

/// A count that a mark may hold.
fn read_count(r: &mut ByteReader<'_>) -> Result<usize, WireError> {
    let count = r.count(1)?;
    if count > MOST_IN_A_MARK {
        return Err(WireError::BlockTooLarge(count as u64));
    }
    Ok(count)
}

fn read_number(r: &mut ByteReader<'_>) -> Result<u32, WireError> {
    let number = r.varint()?;
    u32::try_from(number).map_err(|_| WireError::BlockTooLarge(number))
}

impl PlayerMark {
    fn write(&self, w: &mut ByteWriter) {
        w.varint(self.peer.0);
        let activity = PlayerActivity::ALL
            .iter()
            .position(|activity| *activity == self.activity)
            .unwrap_or(0);
        w.u8(activity as u8);
        let (kind, number) = match self.seated {
            Seated::Nowhere => (0, 0),
            Seated::Car(number) => (1, number),
            Seated::Craft(number) => (2, number),
        };
        w.u8(kind);
        w.varint(u64::from(number));
        write_place(w, self.place);
        write_dvec(w, self.velocity);
        w.f64(self.facing_rad);
        w.f64(self.health);
        w.f64(self.stamina_s);
        w.signed_varint(self.money_cents);
        w.varint(self.step.map_or(0, |step| u64::from(step) + 1));
        w.f64(self.progress);
        w.f64(self.clock_s);
    }

    fn read(r: &mut ByteReader<'_>) -> Result<Self, WireError> {
        let peer = PeerId(r.varint()?);
        let activity = r.u8()?;
        let activity = PlayerActivity::ALL
            .get(usize::from(activity))
            .copied()
            .ok_or(WireError::BlockTooLarge(u64::from(activity)))?;
        let kind = r.u8()?;
        let number = read_number(r)?;
        Ok(Self {
            peer,
            activity,
            seated: match kind {
                1 => Seated::Car(number),
                2 => Seated::Craft(number),
                _ => Seated::Nowhere,
            },
            place: read_place(r)?,
            velocity: read_dvec(r)?,
            facing_rad: r.f64()?,
            health: r.f64()?,
            stamina_s: r.f64()?,
            money_cents: r.signed_varint()?,
            step: read_number(r)?.checked_sub(1),
            progress: r.f64()?,
            clock_s: r.f64()?,
        })
    }
}

impl CarMark {
    fn write(&self, w: &mut ByteWriter) {
        w.varint(u64::from(self.index));
        write_dvec(w, self.position);
        for part in [
            self.rotation.x,
            self.rotation.y,
            self.rotation.z,
            self.rotation.w,
        ] {
            w.f32(part);
        }
        write_vec(w, self.velocity);
        write_vec(w, self.spin);
        w.f64(self.health);
    }

    fn read(r: &mut ByteReader<'_>) -> Result<Self, WireError> {
        Ok(Self {
            index: read_number(r)?,
            position: read_dvec(r)?,
            rotation: Quat::from_xyzw(r.f32()?, r.f32()?, r.f32()?, r.f32()?),
            velocity: read_vec(r)?,
            spin: read_vec(r)?,
            health: r.f64()?,
        })
    }
}

impl CraftMark {
    fn write(&self, w: &mut ByteWriter) {
        w.varint(u64::from(self.index));
        write_place(w, self.place);
        write_dvec(w, self.velocity);
        w.f64(self.heading_rad);
        w.f64(self.pitch_rad);
        w.f64(self.bank_rad);
        w.f64(self.throttle);
        w.bool(self.on_ground);
    }

    fn read(r: &mut ByteReader<'_>) -> Result<Self, WireError> {
        Ok(Self {
            index: read_number(r)?,
            place: read_place(r)?,
            velocity: read_dvec(r)?,
            heading_rad: r.f64()?,
            pitch_rad: r.f64()?,
            bank_rad: r.f64()?,
            throttle: r.f64()?,
            on_ground: r.bool()?,
        })
    }
}

impl Mark {
    /// Writes the mark.
    pub(super) fn write(&self, w: &mut ByteWriter) {
        w.varint(self.tick);
        w.varint(self.players.len() as u64);
        for player in &self.players {
            player.write(w);
        }
        w.varint(self.cars.len() as u64);
        for car in &self.cars {
            car.write(w);
        }
        w.varint(self.crafts.len() as u64);
        for craft in &self.crafts {
            craft.write(w);
        }
    }

    /// Reads a mark, rejecting anything malformed.
    pub(super) fn read(r: &mut ByteReader<'_>) -> Result<Self, WireError> {
        let mut mark = Self {
            tick: r.varint()?,
            ..Self::default()
        };
        for _ in 0..read_count(r)? {
            mark.players.push(PlayerMark::read(r)?);
        }
        for _ in 0..read_count(r)? {
            mark.cars.push(CarMark::read(r)?);
        }
        for _ in 0..read_count(r)? {
            mark.crafts.push(CraftMark::read(r)?);
        }
        Ok(mark)
    }
}

#[cfg(test)]
pub(super) fn sample_mark() -> Mark {
    Mark {
        tick: 30,
        players: vec![PlayerMark {
            peer: PeerId(3),
            activity: PlayerActivity::Boating,
            seated: Seated::Craft(4),
            place: Geodetic::from_degrees(34.0, -118.5, 1.5),
            velocity: DVec3::new(1.0, 0.0, -2.0),
            facing_rad: 0.5,
            health: 80.0,
            stamina_s: 4.0,
            money_cents: -5,
            step: Some(0),
            progress: 12.5,
            clock_s: 3.0,
        }],
        cars: vec![CarMark {
            index: 0,
            position: DVec3::new(-2.5e6, -4.6e6, 3.5e6),
            rotation: Quat::IDENTITY,
            velocity: Vec3::new(1.0, 2.0, 3.0),
            spin: Vec3::ZERO,
            health: 0.75,
        }],
        crafts: vec![CraftMark {
            index: 4,
            place: Geodetic::from_degrees(34.0, -118.5, 1.5),
            velocity: DVec3::new(1.0, 0.0, -2.0),
            heading_rad: 0.4,
            pitch_rad: 0.0,
            bank_rad: -0.1,
            throttle: 0.0,
            on_ground: false,
        }],
    }
}
