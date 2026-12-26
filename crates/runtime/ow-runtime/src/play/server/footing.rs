//! What the cars that players drive stand on.

use super::{CarUnit, PlayServer};
use crate::ServerContext;
use crate::paving::{Flat, is_by_a_wall, is_road_at};
use ow_geo::Geodetic;
use ow_terrain::Ground;

/// How often it is looked what a car stands on, in ticks.
const LOOK_EVERY_TICKS: u64 = 6;
/// What stands this far above the ground is a deck or a roof, in metres.
const DECK_FROM_M: f64 = 0.5;

impl PlayServer {
    /// Looks what is under the wheels of the cars that players drive, and has it
    /// hold them as it does in this weather. The traffic keeps to the roads.
    pub(super) fn step_footing(&mut self, context: &ServerContext<'_>) {
        if context.clock.tick().0.is_multiple_of(LOOK_EVERY_TICKS) {
            for index in 0..self.cars.len() {
                let driven = |unit: &&CarUnit| unit.driver.is_some() && !unit.gone;
                let Some(place) = self.cars.get(index).filter(driven).map(|unit| unit.place) else {
                    continue;
                };
                let ground = self.ground_under(place);
                if let Some(unit) = self.cars.get_mut(index) {
                    unit.ground = ground;
                }
            }
        }
        let road_grip = self.weather.grip();
        for unit in &mut self.cars {
            unit.car.footing =
                self.garage
                    .ground
                    .footing(unit.ground, self.weather.wetness, road_grip);
        }
    }

    /// What there is under something at `place`. Where the map has no roads,
    /// nobody knows where it is not paved, and it is taken to be.
    fn ground_under(&self, place: Geodetic) -> Ground {
        let roads = || self.ground.built_tiles().flat_map(|tile| &tile.roads);
        let Some(ground_m) = self
            .ground
            .height_m(place.latitude_rad, place.longitude_rad)
        else {
            return Ground::Paved;
        };
        let deck_m = self
            .ground
            .surface_m(place.latitude_rad, place.longitude_rad, place.height_m);
        let flat = Flat::around(place);
        if deck_m.is_some_and(|deck_m| deck_m - ground_m > DECK_FROM_M)
            || roads().next().is_none()
            || is_road_at(roads(), &flat)
        {
            return Ground::Paved;
        }
        let at = Geodetic::new(place.latitude_rad, place.longitude_rad, ground_m);
        if self.is_sand(at) {
            Ground::Sand
        } else if is_by_a_wall(
            self.ground.built_tiles().flat_map(|tile| &tile.buildings),
            &flat,
        ) {
            Ground::Paved
        } else {
            Ground::Earth
        }
    }
}
