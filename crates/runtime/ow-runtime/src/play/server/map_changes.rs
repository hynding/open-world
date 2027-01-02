//! What places change of the map: the houses, the trees and the things of the street that
//! somebody took away and put down elsewhere.
//!
//! The ground reads the tiles in question again and has them otherwise from then on. Here is
//! what follows from that for whoever has looked at the tile before: what is broken goes with
//! the thing it belongs to, trunks of trees that are gone are nothing to run into, and shops,
//! halls and front doors are where their buildings are.

use super::PlayServer;
use crate::ServerContext;
use ow_built::Changes;
use ow_mods::Mod;

/// What all of these places together change of the map, in their order.
pub(super) fn changes_of<'a>(places: impl Iterator<Item = &'a Mod>) -> Changes {
    Changes::of_all(places.map(|place| &place.things.map))
}

impl PlayServer {
    /// Has the map be as the mods of the world and the places that are up have it.
    pub(super) fn change_map(&mut self) {
        let up = self.places.up();
        let mut changes = changes_of(self.config.mods.iter().chain(up));
        changes.lets = self.shop_lets();
        changes.down = self.bridges.parts();
        self.ground.change(changes);
    }

    /// Has everybody see to the tiles that have been read again.
    pub(super) fn settle_renewed(&mut self, context: &mut ServerContext<'_>) {
        let renewed = self.ground.take_renewed();
        if renewed.is_empty() {
            return;
        }
        for id in &renewed {
            self.mending.look_again(*id);
        }
        self.settle_records(context);
        // Where there are ladders is asked again for all tiles.
        self.ladders.forget();
        let physics = context.ports.physics.as_mut();
        let tiles = self.ground.built_worked();
        for (tile, worked) in tiles.filter(|(tile, _)| renewed.contains(&tile.id)) {
            self.damage.keep_standing(tile, worked, physics);
            self.town.renew(tile, worked, context.world);
            self.fixtures.forget_added(tile);
            self.blocks.forget_added(tile);
            self.scooters.forget(tile.id);
            self.window_cleaners.forget(tile.id);
            self.houses.forget(tile.id);
        }
    }
}
