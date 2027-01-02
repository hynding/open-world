//! What the cars that players drive stand on, and what they ride on two wheels.

use super::craft::{Craft, CraftUnit};
use super::{CarUnit, PlayServer};
use crate::ServerContext;
use crate::paving::{Flat, is_by_a_wall, is_road_at};
use crate::play::server::weather::wind_of;
use ow_built::{BuiltTile, Nearby};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::Vec3;
use ow_terrain::Ground;

/// How often it is looked what a car stands on, in ticks.
const LOOK_EVERY_TICKS: u64 = 6;
/// What stands this far above the ground is a deck or a roof, in metres.
const DECK_FROM_M: f64 = 0.5;
/// The middle of a road whose pavement, or the wall of a building whose paved edge, is under
/// something is nearer than this, in metres.
const LOOKS_WITHIN_M: f64 = 60.0;

impl Craft {
    /// Whether it goes over the ground on tyres, small wheels or hooves.
    fn goes_on_ground(&self) -> bool {
        matches!(
            self,
            Self::Bike(_)
                | Self::Cycle(_)
                | Self::DockCycle(_)
                | Self::Scooter(_)
                | Self::Skateboard(_)
                | Self::Skates(_)
                | Self::Horse { .. }
        )
    }
}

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
            for index in 0..self.crafts.len() {
                let ridden =
                    |unit: &&CraftUnit| unit.rider.is_some() && unit.craft.goes_on_ground();
                let Some(place) = self.crafts.get(index).filter(ridden).map(|unit| unit.place)
                else {
                    continue;
                };
                let ground = self.ground_under(place);
                if let Some(unit) = self.crafts.get_mut(index) {
                    unit.ground = ground;
                }
            }
        }
        let skies = self.skies();
        for unit in &mut self.cars {
            // Whoever is in mud is on wet earth, whatever the weather is by then.
            let is_mud = unit.driver.is_some() && self.slides.is_mud(unit.place);
            let weather = unit
                .driver
                .and_then(|peer| self.players.get(&peer))
                .map_or_else(|| *skies.at(unit.place.to_ecef()), |player| player.weather);
            unit.car.footing = self.garage.ground.footing(
                if is_mud { Ground::Earth } else { unit.ground },
                if is_mud { 1.0 } else { weather.wetness },
                self.gear.grip_in(&weather),
            );
            unit.car.wind_m_s = if unit.driver.is_some() {
                let wind = wind_of(&weather, unit.car.rules.height_m * 0.5);
                let frame = LocalFrame::at(unit.place);
                frame.direction_to_world(wind).as_vec3()
            } else {
                Vec3::ZERO
            };
        }
    }

    /// What there is under something at `place`. Where the map has no roads,
    /// nobody knows where it is not paved, and it is taken to be.
    pub(super) fn ground_under(&self, place: Geodetic) -> Ground {
        if self.slides.is_mud(place) {
            return Ground::Earth;
        }
        let has_roads = |tile: &BuiltTile| !tile.roads.is_empty();
        let tiles = || self.ground.built_tiles_near(place, LOOKS_WITHIN_M);
        let Some(ground_m) =
            self.ground
                .floor_m(place.latitude_rad, place.longitude_rad, place.height_m)
        else {
            return Ground::Paved;
        };
        let deck_m = self
            .ground
            .surface_m(place.latitude_rad, place.longitude_rad, place.height_m);
        let flat = Flat::around(place);
        if deck_m.is_some_and(|deck_m| deck_m - ground_m > DECK_FROM_M)
            || !self.ground.built_tiles().any(has_roads)
            || is_road_at(tiles().flat_map(|tile| &tile.roads), &flat)
        {
            return Ground::Paved;
        }
        let at = Geodetic::new(place.latitude_rad, place.longitude_rad, ground_m);
        let nearby = Nearby::new(place, LOOKS_WITHIN_M);
        if self.is_sand(at) {
            Ground::Sand
        } else if is_by_a_wall(
            tiles()
                .flat_map(|tile| &tile.buildings)
                .filter(|building| nearby.may_meet(&building.footprint)),
            &flat,
        ) {
            Ground::Paved
        } else {
            Ground::Earth
        }
    }
}
