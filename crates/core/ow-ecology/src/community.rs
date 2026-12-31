//! What kind of growth a piece of ground has.

/// Ground lower than this above the sea is washed by it, in metres.
const WASHED_BELOW_M: f64 = 1.2;
/// Dunes reach this high above the sea and this far from it, in metres.
const DUNE_BELOW_M: f64 = 7.0;
const DUNE_WITHIN_M: f64 = 260.0;
/// Dunes lie flatter than this, in radians.
const DUNE_FLATTER_RAD: f64 = 0.25;
/// Hardly anything roots on ground steeper than this, in radians.
const CLIFF_RAD: f64 = 1.0;
/// Ground this far below what is around it is a creek bed, and a canyon
/// floor or its foot, in metres.
const CREEK_BELOW_M: f64 = 9.0;
const CANYON_BELOW_M: f64 = 4.0;
/// A creek bed lies flatter than this, in radians.
const CREEK_FLATTER_RAD: f64 = 0.3;
/// Sea air reaches this far inland and this high, in metres, and keeps the
/// scrub soft and low.
const SEA_AIR_M: f64 = 2_500.0;
const SEA_AIR_BELOW_M: f64 = 260.0;
/// Deep soil that carries grass lies flatter than this, in radians.
const GRASS_FLATTER_RAD: f64 = 0.2;
/// The least part, 0 to 1, of the slow variation over the land at which
/// flat ground is grass and not scrub.
const GRASS_ABOVE: f64 = 0.45;

/// Plants that grow together.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Community {
    /// Low plants on sand above the tide.
    Dune,
    /// Soft, grey, knee to waist high scrub near the sea and on dry
    /// slopes: coastal sage scrub.
    CoastalScrub,
    /// Stiff evergreen scrub over head height on the mountains' slopes.
    Chaparral,
    /// Grass with flowers in it.
    Grassland,
    /// Oaks and other trees on canyon floors and shaded slopes.
    Woodland,
    /// Willows and reeds along a creek.
    Creekside,
}

impl Community {
    /// Every community.
    pub const ALL: [Community; 6] = [
        Community::Dune,
        Community::CoastalScrub,
        Community::Chaparral,
        Community::Grassland,
        Community::Woodland,
        Community::Creekside,
    ];

    /// Whether shrubs cover most of the ground there.
    pub(crate) fn is_brush(self) -> bool {
        matches!(self, Self::CoastalScrub | Self::Chaparral)
    }
}

/// A piece of ground, as far as plants care.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ground {
    /// Its height above the sea, in metres.
    pub height_m: f64,
    /// How steep it is, in radians.
    pub slope_rad: f64,
    /// Which way it faces, as the northward part of the way downhill: 1
    /// faces north, -1 south, 0 east, west or nowhere.
    pub north: f64,
    /// The eastward part of the way downhill: 1 faces east and -1 west.
    pub east: f64,
    /// How far it lies below the ground some tens of metres around it, in
    /// metres; below zero on a ridge.
    pub hollow_m: f64,
    /// How far the sea is, in metres; as far as was looked if it is not
    /// that near.
    pub coast_m: f64,
}

/// What grows on a piece of ground, or `None` where nothing does. `varies`
/// is a slow variation over the land, 0 to 1, that breaks up what would
/// otherwise be lines along a contour.
pub fn community_at(ground: &Ground, varies: f64) -> Option<Community> {
    let varies = varies.clamp(0.0, 1.0);
    if ground.height_m < WASHED_BELOW_M || ground.slope_rad > CLIFF_RAD {
        return None;
    }
    if ground.height_m < DUNE_BELOW_M && ground.coast_m < DUNE_WITHIN_M {
        return (ground.slope_rad < DUNE_FLATTER_RAD).then_some(Community::Dune);
    }
    // Edges wander by up to a quarter either way.
    let wander = 0.75 + 0.5 * varies;
    if ground.hollow_m > CREEK_BELOW_M * wander && ground.slope_rad < CREEK_FLATTER_RAD {
        return Some(Community::Creekside);
    }
    if ground.hollow_m > CANYON_BELOW_M * wander {
        return Some(Community::Woodland);
    }
    if ground.slope_rad < GRASS_FLATTER_RAD * wander && varies > GRASS_ABOVE {
        return Some(Community::Grassland);
    }
    // Slopes that face the sun dry out and carry scrub higher up and
    // farther inland; shaded ones are chaparral nearly down to the sea.
    let sunny = 1.0 - 0.6 * ground.north * ground.slope_rad.sin().min(0.5) * 2.0;
    let soft = ground.coast_m < SEA_AIR_M * wander * sunny
        && ground.height_m < SEA_AIR_BELOW_M * wander * sunny;
    Some(if soft {
        Community::CoastalScrub
    } else {
        Community::Chaparral
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slope() -> Ground {
        Ground {
            height_m: 350.0,
            slope_rad: 0.4,
            north: 0.0,
            east: 0.0,
            hollow_m: 0.0,
            coast_m: 4_000.0,
        }
    }

    #[test]
    fn ground_from_the_beach_to_the_ridge_has_its_own_growth() {
        let at = |ground: Ground| community_at(&ground, 0.4);
        assert_eq!(at(slope()), Some(Community::Chaparral));
        let bluff = Ground {
            height_m: 60.0,
            coast_m: 300.0,
            ..slope()
        };
        assert_eq!(at(bluff), Some(Community::CoastalScrub));
        let beach = Ground {
            height_m: 4.0,
            slope_rad: 0.05,
            coast_m: 80.0,
            ..slope()
        };
        assert_eq!(at(beach), Some(Community::Dune));
        let wet = Ground {
            height_m: 0.4,
            ..beach
        };
        assert_eq!(at(wet), None);
        let canyon = Ground {
            hollow_m: 6.0,
            ..slope()
        };
        assert_eq!(at(canyon), Some(Community::Woodland));
        let creek = Ground {
            hollow_m: 15.0,
            slope_rad: 0.1,
            ..slope()
        };
        assert_eq!(at(creek), Some(Community::Creekside));
        let cliff = Ground {
            slope_rad: 1.2,
            ..slope()
        };
        assert_eq!(at(cliff), None);
        let mesa = Ground {
            slope_rad: 0.05,
            ..slope()
        };
        assert_eq!(community_at(&mesa, 0.8), Some(Community::Grassland));
    }

    #[test]
    fn scrub_climbs_higher_on_slopes_that_face_the_sun() {
        let facing = |north: f64| {
            let ground = Ground {
                height_m: 270.0,
                coast_m: 2_000.0,
                slope_rad: 0.5,
                north,
                ..slope()
            };
            community_at(&ground, 0.5)
        };
        assert_eq!(facing(-1.0), Some(Community::CoastalScrub));
        assert_eq!(facing(1.0), Some(Community::Chaparral));
    }
}
