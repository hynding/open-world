//! How much there is of everything in a session, for whoever watches a server over hours.
//!
//! A server that runs for days must not hold more each day. What it holds is told once a second
//! as gauges, each named for what it counts, so that a log of them shows what it is that grows.

use super::PlayServer;
use crate::ServerContext;
use ow_session::Replicated;

/// How often that is told, in ticks.
const WEIGHED_EVERY_TICKS: u64 = 60;

impl PlayServer {
    /// Tells how much there is of everything, when it is time.
    pub(super) fn weigh(&self, context: &mut ServerContext<'_>) {
        if !(context.clock.tick().0).is_multiple_of(WEIGHED_EVERY_TICKS) {
            return;
        }
        let of_damage = self.damage.book.tiles().map(|(_, tile)| tile.len());
        let counts = [
            ("world.players", self.players.len()),
            ("world.players_away", self.parked.len()),
            ("world.people", self.townspeople().count()),
            ("world.officers", self.officer_count()),
            ("world.traffic", self.vehicles_in_traffic().count()),
            (
                "world.cars",
                self.cars.iter().filter(|unit| !unit.gone).count(),
            ),
            ("world.cars_written_down", self.cars_due.len()),
            ("world.parked_cars", self.kerb.parked().count()),
            ("world.crafts", self.crafts.len()),
            ("world.crafts_written_down", self.crafts_due.len()),
            ("world.beasts", self.wildlife.beasts().count()),
            ("world.pets", self.pets.about().count()),
            ("world.loose_things", self.props.len()),
            ("world.broken_pieces", self.damage.piece_count()),
            ("world.trunks", self.damage.trunk_count()),
            ("world.damage_records", of_damage.sum()),
            ("world.town_tiles", self.ground.built_tiles().count()),
            ("world.shown", context.world.count::<Replicated>()),
            ("world.bodies", context.ports.physics.body_count()),
        ];
        // How many ticks there have been, which says whether the server keeps up.
        let telemetry = &mut context.ports.telemetry;
        telemetry.gauge("server.ticks", context.clock.tick().0 as f64);
        for (name, count) in counts {
            telemetry.gauge(name, count as f64);
        }
    }
}
