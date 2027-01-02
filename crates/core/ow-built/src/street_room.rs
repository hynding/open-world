//! What is in the way along the streets of a tile, worked out once for all
//! that is to stand there.

use crate::lights::{Clear, StreetLight, find_lights};
use crate::tile::BuiltTile;
use std::sync::{Arc, OnceLock};

/// What is in the way along the streets of one tile, and where its lights
/// stand. Both take a while to find, and all that stands in a street has to
/// know, so whoever looks for several of those things hands the same one to
/// each of the functions that take one. It is found the first time that it
/// is asked for.
///
/// It is good for one tile, as long as nothing about the tile changes: begin
/// with a new one for another.
#[derive(Default)]
pub struct StreetRoom {
    clear: OnceLock<Arc<Clear>>,
    lights: OnceLock<Vec<StreetLight>>,
}

impl StreetRoom {
    /// Finds where something may stand, which takes as long as what is then put there.
    /// Whoever asks for the rest in steps begins with it.
    pub fn prepare(&self, tile: &BuiltTile) {
        self.clear(tile);
    }

    /// Where something may stand.
    pub(crate) fn clear(&self, tile: &BuiltTile) -> &Arc<Clear> {
        self.clear.get_or_init(|| Arc::new(Clear::of(tile)))
    }

    /// The street lights as the map has them, those too that somebody has
    /// taken away: no bench is to come in their place.
    pub(crate) fn lights(&self, tile: &BuiltTile) -> &[StreetLight] {
        self.lights.get_or_init(|| find_lights(tile, self))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::tests::sample;
    use crate::{
        fittings, fittings_in, house_doors, kerb_bins_before, kerb_bins_in, speed_signs,
        speed_signs_in, street_lights, street_lights_in, street_signs, street_signs_in,
        street_tables, street_tables_in,
    };

    #[test]
    fn what_is_found_in_a_shared_room_is_what_is_found_alone() {
        let tile = sample();
        let room = StreetRoom::default();
        let lights = street_lights(&tile);
        let things = fittings(&tile, &[]);
        let doors = house_doors(&tile);
        assert!(!lights.is_empty());
        assert_eq!(street_lights_in(&tile, &room), lights);
        assert_eq!(fittings_in(&tile, &[], &room), things);
        assert_eq!(
            street_tables_in(&tile, &things, &|_| true, &room),
            street_tables(&tile, &things, &|_| true)
        );
        assert_eq!(street_signs_in(&tile, &room), street_signs(&tile));
        assert_eq!(
            speed_signs_in(&tile, &lights, &room),
            speed_signs(&tile, &lights)
        );
        assert_eq!(
            kerb_bins_in(&tile, &doors, &room),
            kerb_bins_before(&tile, &doors)
        );
    }
}
