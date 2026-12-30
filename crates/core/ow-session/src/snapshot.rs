//! The state of every replicated entity at one tick, and its wire format.

use crate::{Appearance, Guise, NetId};
use ow_math::{DVec3, Quat, Transform, Vec3};
use ow_wire::{ByteReader, ByteWriter, WireError};

/// The version written at the start of every encoded snapshot.
pub const SNAPSHOT_FORMAT_VERSION: u32 = 2;

const MAGIC: [u8; 4] = *b"OWSN";
/// The fewest bytes one entity can take: id, transform, an appearance tag and no guise.
const MIN_ENTITY_BYTES: usize = 1 + 24 + 16 + 12 + 1 + 1;

/// One entity as a client needs to know it.
#[derive(Debug, Clone, PartialEq)]
pub struct ReplicatedEntity {
    /// The identifier that stays the same on server and clients.
    pub id: NetId,
    /// Where the entity is, in world metres.
    pub transform: Transform,
    /// What to draw for it.
    pub appearance: Appearance,
    /// How they look, of a person whose looks do not just follow from who they are.
    pub guise: Option<Guise>,
}

/// Every replicated entity at one simulation tick.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Snapshot {
    /// The server tick the snapshot was taken at.
    pub tick: u64,
    /// The entities, ordered by identifier.
    pub entities: Vec<ReplicatedEntity>,
}

impl Snapshot {
    /// Encodes the snapshot to bytes.
    pub fn encode(&self) -> Vec<u8> {
        let mut w = ByteWriter::new();
        for byte in MAGIC {
            w.u8(byte);
        }
        w.varint(u64::from(SNAPSHOT_FORMAT_VERSION));
        w.varint(self.tick);
        w.varint(self.entities.len() as u64);
        for entity in &self.entities {
            w.varint(entity.id.0);
            let t = &entity.transform;
            for v in t.translation.to_array() {
                w.f64(v);
            }
            for v in t.rotation.to_array().into_iter().chain(t.scale.to_array()) {
                w.f32(v);
            }
            entity.appearance.write(&mut w);
            Guise::write(entity.guise, &mut w);
        }
        w.into_bytes()
    }

    /// Decodes a snapshot, rejecting anything malformed.
    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut r = ByteReader::new(bytes);
        for expected in MAGIC {
            if r.u8()? != expected {
                return Err(WireError::WrongMagic);
            }
        }
        let version = r.varint()?;
        if version != u64::from(SNAPSHOT_FORMAT_VERSION) {
            return Err(WireError::UnsupportedVersion(
                version.min(u64::from(u32::MAX)) as u32,
            ));
        }
        let tick = r.varint()?;
        let count = r.count(MIN_ENTITY_BYTES)?;
        let mut entities = Vec::with_capacity(count);
        for _ in 0..count {
            let id = NetId(r.varint()?);
            let translation = DVec3::new(r.f64()?, r.f64()?, r.f64()?);
            let rotation = Quat::from_xyzw(r.f32()?, r.f32()?, r.f32()?, r.f32()?);
            let scale = Vec3::new(r.f32()?, r.f32()?, r.f32()?);
            let appearance = Appearance::read(&mut r)?;
            let guise = Guise::read(&mut r)?;
            entities.push(ReplicatedEntity {
                id,
                transform: Transform {
                    translation,
                    rotation,
                    scale,
                },
                appearance,
                guise,
            });
        }
        Ok(Self { tick, entities })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PrimitiveShape;
    use ow_math::SeededRng;

    fn sample(rng: &mut SeededRng, count: usize) -> Snapshot {
        let entities = (0..count)
            .map(|i| ReplicatedEntity {
                id: NetId(i as u64 * 3 + 1),
                transform: Transform {
                    translation: DVec3::new(
                        rng.range(-6.4e6, 6.4e6),
                        rng.range(-6.4e6, 6.4e6),
                        rng.range(-6.4e6, 6.4e6),
                    ),
                    rotation: Quat::from_yaw_pitch_roll(rng.range(-3.0, 3.0) as f32, 0.2, 0.1),
                    scale: Vec3::splat(rng.range(0.1, 4.0) as f32),
                },
                appearance: match i % 3 {
                    0 => Appearance::Hidden,
                    1 => Appearance::Primitive {
                        shape: PrimitiveShape::Sphere,
                        size: Vec3::ONE,
                        color: [1.0, 0.5, 0.25, 1.0],
                    },
                    _ => Appearance::Model {
                        asset: format!("props/item-{i}.glb"),
                    },
                },
                guise: None,
            })
            .collect();
        Snapshot {
            tick: rng.next_u64(),
            entities,
        }
    }

    #[test]
    fn snapshots_round_trip_exactly() {
        let mut rng = SeededRng::new(21);
        for count in [0, 1, 2, 17, 200] {
            let snapshot = sample(&mut rng, count);
            assert_eq!(Snapshot::decode(&snapshot.encode()).unwrap(), snapshot);
        }
    }

    #[test]
    fn truncated_snapshots_are_rejected_at_every_length() {
        let bytes = sample(&mut SeededRng::new(22), 5).encode();
        for len in 0..bytes.len() {
            assert!(
                Snapshot::decode(&bytes[..len]).is_err(),
                "length {len} was accepted"
            );
        }
    }

    #[test]
    fn wrong_magic_version_and_huge_counts_are_rejected() {
        assert_eq!(
            Snapshot::decode(b"NOPE\x01\x00\x00"),
            Err(WireError::WrongMagic)
        );
        assert_eq!(
            Snapshot::decode(b"OWSN\x09\x00\x00"),
            Err(WireError::UnsupportedVersion(9))
        );
        assert!(matches!(
            Snapshot::decode(b"OWSN\x02\x00\xFF\xFF\xFF\x7F"),
            Err(WireError::BlockTooLarge(_))
        ));
    }

    #[test]
    fn corrupted_bytes_never_panic() {
        let bytes = sample(&mut SeededRng::new(23), 8).encode();
        let mut rng = SeededRng::new(24);
        for _ in 0..2_000 {
            let mut copy = bytes.clone();
            let at = rng.index(copy.len());
            copy[at] = rng.next_u64() as u8;
            let _ = Snapshot::decode(&copy);
        }
    }
}
