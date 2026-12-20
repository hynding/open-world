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

use crate::lobby::{begin, open};
use crate::{NetId, Snapshot};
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
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HandedCar {
    /// The compass direction the car faces, in radians.
    pub heading_rad: f64,
    /// How fast it goes forwards, in metres per second. Negative in
    /// reverse.
    pub speed_m_s: f32,
    /// The share of its strength it has left, from 0 to 1.
    pub health: f32,
}

/// What a player may ride over an edge between servers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RideKind {
    /// A motorcycle.
    Motorcycle,
    /// A bicycle.
    Bicycle,
}

/// What a player was riding as they were passed on. It goes with them:
/// the server they leave takes it out of its world.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HandedRide {
    /// What it is.
    pub kind: RideKind,
    /// The compass direction it points, in radians.
    pub heading_rad: f64,
    /// How fast it goes, in metres per second. Never negative.
    pub speed_m_s: f32,
}

/// The fastest a handed car may be said to go, in metres per second.
const MAX_HANDED_SPEED_M_S: f32 = 150.0;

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
    /// The car they are driving, which stands where they are.
    pub car: Option<HandedCar>,
    /// What they are riding, which is where they are. Nobody both
    /// drives and rides.
    pub ride: Option<HandedRide>,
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
        match &self.car {
            None => w.u8(0),
            Some(car) => {
                w.u8(1);
                w.f64(car.heading_rad);
                w.f32(car.speed_m_s);
                w.f32(car.health);
            }
        }
        match &self.ride {
            None => w.u8(0),
            Some(ride) => {
                w.u8(match ride.kind {
                    RideKind::Motorcycle => 1,
                    RideKind::Bicycle => 2,
                });
                w.f64(ride.heading_rad);
                w.f32(ride.speed_m_s);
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
        let car = match r.u8()? {
            0 => None,
            1 => {
                let car = HandedCar {
                    heading_rad: r.f64()?,
                    speed_m_s: r.f32()?,
                    health: r.f32()?,
                };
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
            tag @ (1 | 2) => {
                let ride = HandedRide {
                    kind: if tag == 1 {
                        RideKind::Motorcycle
                    } else {
                        RideKind::Bicycle
                    },
                    heading_rad: r.f64()?,
                    speed_m_s: r.f32()?,
                };
                if !ride.heading_rad.is_finite()
                    || !(0.0..=MAX_HANDED_SPEED_M_S).contains(&ride.speed_m_s)
                    || car.is_some()
                {
                    return Err(HandoverError::OutOfRange);
                }
                Some(ride)
            }
            _ => return Err(HandoverError::OutOfRange),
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
                car,
                ride,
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
}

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
        Ok((
            key,
            Self {
                from,
                world_seconds,
                shown,
                names,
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
            car: None,
            ride: None,
        }
    }

    #[test]
    fn what_is_ridden_goes_with_its_rider() {
        for kind in [RideKind::Motorcycle, RideKind::Bicycle] {
            let mut rider = someone();
            rider.ride = Some(HandedRide {
                kind,
                heading_rad: 1.5,
                speed_m_s: 9.0,
            });
            assert_eq!(
                Handover::decode(&rider.encode(42)).unwrap(),
                (42, rider.clone())
            );
            for spoil in [
                |ride: &mut HandedRide| ride.speed_m_s = 400.0,
                |ride: &mut HandedRide| ride.speed_m_s = -1.0,
                |ride: &mut HandedRide| ride.heading_rad = f64::INFINITY,
            ] {
                let mut bad = rider.clone();
                if let Some(ride) = &mut bad.ride {
                    spoil(ride);
                }
                assert!(Handover::decode(&bad.encode(42)).is_err());
            }
            // Nobody both drives and rides.
            let mut both = rider.clone();
            both.car = Some(HandedCar {
                heading_rad: 0.0,
                speed_m_s: 0.0,
                health: 1.0,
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
        });
        assert_eq!(
            Handover::decode(&driver.encode(42)).unwrap(),
            (42, driver.clone())
        );
        for spoil in [
            |car: &mut HandedCar| car.speed_m_s = 400.0,
            |car: &mut HandedCar| car.health = 1.5,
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
                }],
            },
            names: vec![(crate::NetId(4), "Ada".to_owned())],
        };
        let bytes = across.encode(5);
        assert_eq!(Across::decode(&bytes).unwrap(), (5, across));
        assert_eq!(
            crate::message_kind(&bytes),
            Some(crate::MessageKind::Across)
        );
        assert!(Across::decode(&bytes[..bytes.len() - 2]).is_err());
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
