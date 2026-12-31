//! What the hills, the bluffs and the buildings round each player do to the wind there, and
//! the rain far off.

use super::PlayServer;
use super::open_ground::{flat, level};
use super::town::inside;
use crate::ServerContext;
use ow_built::Nearby;
use ow_geo::Geodetic;
use ow_math::DVec3;
use ow_port_net::PeerId;
use ow_weather::{FarRain, LandWind};

/// How often the land round a player is looked at, in ticks: often enough for whoever flies
/// along a bluff.
const LOOKED_AT_EVERY_TICKS: u64 = 15;
/// How long the wind takes to be about two thirds of the way to what the land there does to
/// it, in seconds.
const TURNS_IN_S: f64 = 0.8;
/// How near a building must be to keep the wind off, in metres.
const BUILDINGS_WITHIN_M: f64 = 70.0;
/// Higher than this over the ground the land does next to nothing, in metres.
const LAND_REACHES_M: f64 = 400.0;

impl PlayServer {
    /// Works out what the land does to the wind round every player, a few of them a tick.
    pub(super) fn step_land_wind(&mut self, context: &ServerContext<'_>) {
        let share = 1.0 - (-context.clock.step_seconds() / TURNS_IN_S).exp();
        let tick = context.clock.tick().0;
        let time = self.world_time(context.clock.simulated_seconds());
        let due: Vec<(PeerId, LandWind, FarRain)> = self
            .players
            .iter()
            .enumerate()
            .filter(|(index, _)| (tick + *index as u64).is_multiple_of(LOOKED_AT_EVERY_TICKS))
            .map(|(_, (peer, player))| {
                let above_m = f64::from(player.above_m.max(0.0));
                let wind = (player.weather.wind_east_m_s, player.weather.wind_north_m_s);
                let place = player.place;
                let model = &self.weather_model;
                let site = model.site(place.latitude_rad, place.longitude_rad, place.height_m);
                (
                    *peer,
                    self.land_wind(place, above_m, wind),
                    model.far_rain(time, site),
                )
            })
            .collect();
        for (peer, land, far_rain) in due {
            if let Some(player) = self.players.get_mut(&peer) {
                player.land_wind.1 = land;
                player.far_rain = far_rain;
            }
        }
        for player in self.players.values_mut() {
            let (now, then) = player.land_wind;
            player.land_wind.0 = now.toward(&then, share);
            player.weather.land = player.land_wind.0;
            player.weather.far_rain = player.far_rain;
        }
    }

    /// What the land does to a wind, in metres per second east and north, at a place so high
    /// above what is under it, in metres.
    fn land_wind(&self, place: Geodetic, above_m: f64, wind: (f64, f64)) -> LandWind {
        let scale = self.weather_model.rules().land_wind;
        if scale <= 0.0 || above_m > LAND_REACHES_M {
            return LandWind::NONE;
        }
        let frame = level(place);
        let nearby = Nearby::new(place, BUILDINGS_WITHIN_M);
        let stands_m = place.height_m - above_m;
        let roofs: Vec<(Vec<(f64, f64)>, f64)> = self
            .ground
            .built_tiles()
            .flat_map(|tile| &tile.buildings)
            .filter(|building| nearby.may_meet(&building.footprint))
            .map(|building| {
                let corners = building.footprint.iter();
                let top_m = f64::from(building.base_m + building.height_m);
                (
                    corners.map(|corner| flat(&frame, *corner)).collect(),
                    top_m - stands_m,
                )
            })
            .collect();
        LandWind::over(
            wind,
            |east_m, north_m| {
                let at = Geodetic::from_ecef(frame.to_world(DVec3::new(east_m, 0.0, -north_m)));
                self.ground.height_m(at.latitude_rad, at.longitude_rad)
            },
            |east_m, north_m| {
                roofs
                    .iter()
                    .filter(|(corners, _)| inside(corners, (east_m, north_m)))
                    .map(|(_, tall_m)| *tall_m)
                    .reduce(f64::max)
            },
            scale,
        )
    }
}
