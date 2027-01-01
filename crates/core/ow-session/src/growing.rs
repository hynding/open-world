//! What grows in a world: what a server tells its players of its trees, and what a save keeps
//! of those and of the gardens of players.

use crate::lasting::is_on_the_globe;
use ow_built::{GeoPoint, Grove, GroveChange};
use ow_ecology::Bed;
use ow_inventory::Crop;
use ow_wire::{ByteReader, ByteWriter, WireError};

/// The first bytes of a [`Growing`].
pub const GROWING_MAGIC: [u8; 4] = *b"OWGR";
/// The version of the message this build writes and reads.
pub const GROWING_FORMAT_VERSION: u32 = 1;
/// The most beds and trees of players that a save holds, and the least bytes each takes.
pub const MAX_KEPT_BEDS: usize = 16_384;
const BED_BYTES: usize = 8 * 5 + 1;
const TREE_BYTES: usize = 8 * 3;

/// Which trees are young, and which there are that the map does not have: all of the tiles in
/// which something is new since a player was last told.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Growing(pub GroveChange);

impl Growing {
    /// Encodes the message to bytes.
    pub fn encode(&self) -> Vec<u8> {
        let mut w = ByteWriter::new();
        for byte in GROWING_MAGIC {
            w.u8(byte);
        }
        w.varint(u64::from(GROWING_FORMAT_VERSION));
        self.0.write(&mut w);
        w.into_bytes()
    }

    /// Decodes the message, rejecting anything malformed.
    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut r = ByteReader::new(bytes);
        for expected in GROWING_MAGIC {
            if r.u8()? != expected {
                return Err(WireError::WrongMagic);
            }
        }
        let version = r.varint()?;
        if version != u64::from(GROWING_FORMAT_VERSION) {
            return Err(WireError::UnsupportedVersion(
                version.min(u64::from(u32::MAX)) as u32,
            ));
        }
        let change = GroveChange::read(&mut r)?;
        if !r.is_finished() {
            return Err(WireError::BlockTooLarge(r.remaining() as u64));
        }
        Ok(Self(change))
    }
}

/// A bed that a player dug.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KeptBed {
    /// The private number of its owner's device, or 0 for the player the save is of.
    pub owner: u64,
    /// The latitude of its middle, in radians.
    pub latitude_rad: f64,
    /// Its longitude, in radians.
    pub longitude_rad: f64,
    /// How high the ground is there, in metres above the ellipsoid.
    pub height_m: f64,
    /// The compass direction across its long side, in radians.
    pub heading_rad: f64,
    /// What grows in it, if anything.
    pub bed: Option<Bed>,
}

/// What a save keeps of what grows.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct KeptGarden {
    /// The trees that are not as the map has them.
    pub grove: Grove,
    /// Whose the trees are that players planted: where each stands, and the private number of
    /// its owner's device, or 0 for the player the save is of.
    pub trees: Vec<(GeoPoint, u64)>,
    /// The beds players have dug.
    pub beds: Vec<KeptBed>,
}

pub(crate) fn write_garden(to: &mut ByteWriter, garden: &KeptGarden) {
    garden.grove.write(to);
    let trees = garden.trees.iter().take(MAX_KEPT_BEDS);
    to.varint(trees.len() as u64);
    for (at, owner) in trees {
        to.f64(at.longitude_deg);
        to.f64(at.latitude_deg);
        to.u64(*owner);
    }
    let beds = garden.beds.iter().take(MAX_KEPT_BEDS);
    to.varint(beds.len() as u64);
    for kept in beds {
        to.u64(kept.owner);
        for value in [
            kept.latitude_rad,
            kept.longitude_rad,
            kept.height_m,
            kept.heading_rad,
        ] {
            to.f64(value);
        }
        to.string(kept.bed.map_or("", |bed| bed.crop.word()));
        if let Some(bed) = kept.bed {
            for value in [bed.grown, bed.moist, bed.dry_days] {
                to.f32(value);
            }
            to.u8(bed.picked);
        }
    }
}

/// Reads what [`write_garden`] wrote: `None` inside when it cannot be.
pub(crate) fn read_garden(from: &mut ByteReader<'_>) -> Result<Option<KeptGarden>, WireError> {
    let grove = Grove::read(from)?;
    let mut trees = Vec::new();
    for _ in 0..from.count(TREE_BYTES)? {
        trees.push((GeoPoint::new(from.f64()?, from.f64()?), from.u64()?));
    }
    let mut beds = Vec::new();
    for _ in 0..from.count(BED_BYTES)? {
        let mut kept = KeptBed {
            owner: from.u64()?,
            latitude_rad: from.f64()?,
            longitude_rad: from.f64()?,
            height_m: from.f64()?,
            heading_rad: from.f64()?,
            bed: None,
        };
        let word = from.string()?;
        if !word.is_empty() {
            let bed = Bed {
                // What this build does not know leaves the bed empty.
                crop: Crop::from_word(word).unwrap_or(Crop::Lettuce),
                grown: from.f32()?,
                moist: from.f32()?,
                dry_days: from.f32()?,
                picked: from.u8()?,
            };
            let is_sound = (0.0..=1.0).contains(&bed.grown)
                && (0.0..=1.0).contains(&bed.moist)
                && (0.0..1.0e6).contains(&bed.dry_days);
            if !is_sound {
                return Ok(None);
            }
            kept.bed = Crop::from_word(word).map(|_| bed);
        }
        beds.push(kept);
    }
    let are_beds_sound = beds.iter().all(|kept| {
        is_on_the_globe(kept.latitude_rad, kept.longitude_rad)
            && kept.height_m.is_finite()
            && kept.heading_rad.is_finite()
    });
    let are_trees_sound = trees.iter().all(|(at, _)| {
        is_on_the_globe(at.latitude_deg.to_radians(), at.longitude_deg.to_radians())
    });
    let is_sound = are_beds_sound
        && are_trees_sound
        && trees.len() <= MAX_KEPT_BEDS
        && beds.len() <= MAX_KEPT_BEDS;
    Ok(is_sound.then_some(KeptGarden { grove, trees, beds }))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::{MessageKind, message_kind};
    use ow_built::{PlantedBy, TreeSpecies, Young};
    use ow_geo::TileId;

    /// A garden with a tree and two beds.
    pub(crate) fn sample() -> KeptGarden {
        let at = GeoPoint::new(-118.49, 34.01);
        let mut grove = Grove::default();
        (grove.day, grove.pace) = (20_000, 12.0);
        grove.plant(
            TileId::new(15, 3, 4).unwrap(),
            Young {
                in_place_of: None,
                point: at,
                base_m: 12.0,
                species: TreeSpecies::Lemon,
                full_height_m: 3.0,
                full_crown_m: 1.5,
                since_day: 19_990,
                aged: 1.0,
                by: PlantedBy::Player,
                is_gone: false,
            },
        );
        let bed = KeptBed {
            owner: 7,
            latitude_rad: 0.59,
            longitude_rad: -2.06,
            height_m: 12.0,
            heading_rad: 1.0,
            bed: Some(Bed::sown(Crop::Beans)),
        };
        KeptGarden {
            grove,
            trees: vec![(at, 7)],
            beds: vec![bed, KeptBed { bed: None, ..bed }],
        }
    }

    #[test]
    fn the_message_comes_back_and_half_of_it_does_not() {
        let grove = sample().grove;
        let tiles: Vec<TileId> = grove.tiles().map(|(tile, _)| tile).collect();
        let told = Growing(grove.change_of(tiles.into_iter()));
        let bytes = told.encode();
        assert_eq!(message_kind(&bytes), Some(MessageKind::Growing));
        assert_eq!(Growing::decode(&bytes), Ok(told));
        for end in 0..bytes.len() {
            assert!(Growing::decode(&bytes[..end]).is_err());
        }
    }

    #[test]
    fn a_garden_is_kept_and_one_that_cannot_be_is_refused() {
        let back = |garden: &KeptGarden| {
            let mut w = ByteWriter::new();
            write_garden(&mut w, garden);
            read_garden(&mut ByteReader::new(&w.into_bytes()))
        };
        let garden = sample();
        assert_eq!(back(&garden), Ok(Some(garden.clone())));
        let mut odd = garden.clone();
        odd.beds[1].latitude_rad = 3.0;
        assert_eq!(back(&odd), Ok(None));
        let mut odd = garden;
        odd.beds[0].bed.as_mut().unwrap().grown = 1.5;
        assert_eq!(back(&odd), Ok(None));
    }
}
