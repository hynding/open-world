//! The way along the streets from one place to another, for the automatic player, who drives
//! where a player with a map would.

use super::PlayServer;
use crate::ServerContext;
use crate::earth::streets_to;
use ow_geo::Geodetic;

/// Asks for the way along the streets, as a resource of the server's world: from where to where.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct AskStreets(pub Geodetic, pub Geodetic);

/// The places along that way, from its first corner to where it leads, as far as the streets there
/// are known. It is empty where none leads any nearer.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Streets(pub Vec<Geodetic>);

impl PlayServer {
    /// Answers whoever asks for a way.
    pub(super) fn tell_streets(&self, context: &mut ServerContext<'_>) {
        let Some(AskStreets(from, to)) = context.world.remove_resource::<AskStreets>() else {
            return;
        };
        let roads = self.ground.built_tiles().flat_map(|tile| &tile.roads);
        context
            .world
            .insert_resource(Streets(streets_to(roads, from, to)));
    }
}
