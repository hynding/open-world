//! How high the places lie that whoever makes a world sets things out at.
//!
//! They are written down as a latitude and a longitude, and a hill may be hundreds of metres
//! high: to somebody who stands on it, what is taken to lie at the level of the sea is far away,
//! and is never set out.

use super::PlayServer;
use crate::ServerContext;
use ow_geo::Geodetic;

/// How often it is looked what the ground is like, in ticks.
const LOOKED_AT_EVERY_TICKS: u64 = 30;

impl PlayServer {
    /// Lays the places of stables, yards, telescopes, chess tables and rings on the ground, as
    /// far as that is there.
    pub(super) fn lay_places_on_the_ground(&mut self, context: &ServerContext<'_>) {
        if !context.clock.tick().0.is_multiple_of(LOOKED_AT_EVERY_TICKS) {
            return;
        }
        let config = &mut self.config;
        let stables = config.stables.iter_mut().map(|it| &mut it.place);
        let yards = config.yards.iter_mut().map(|it| &mut it.place);
        // What stands on a deck finds that itself.
        let telescopes = config.telescopes.iter_mut();
        let telescopes = telescopes.filter(|it| it.deck_m.is_none());
        let chess_tables = config.chess_tables.iter_mut().map(|it| &mut it.at);
        let rings = config.rings.iter_mut().map(|it| &mut it.at);
        let places = stables
            .chain(yards)
            .chain(telescopes.map(|it| &mut it.at))
            .chain(chess_tables)
            .chain(rings);
        for at in places {
            let Geodetic {
                latitude_rad,
                longitude_rad,
                ..
            } = *at;
            if !self.ground.is_ready_at(latitude_rad, longitude_rad) {
                continue;
            }
            if let Some(height_m) = self.ground.height_m(latitude_rad, longitude_rad) {
                at.height_m = height_m;
            }
        }
    }
}
