//! Where somebody is who leaves the game while something carries them.
//!
//! A tram goes on without whoever leaves from a seat in it, a big wheel turns and a lift
//! arrives. What is kept of their place is where they would have got off, so that nobody comes
//! back on the tracks, in mid-air or under the pier. A home that they visit is shut behind them,
//! and they come back before its door.

use super::craft::beside_what_works;
use super::{PlayServer, Player};
use ow_geo::Geodetic;

impl PlayServer {
    /// Where a player stands, or would if they got off now what carries them.
    pub(super) fn kept_place(&self, player: &Player) -> Geodetic {
        if let Some(practice) = &player.practice {
            return practice.place;
        }
        if player.fetched.is_some() {
            return player.stood_at();
        }
        let set_down = if let Some(seat) = player.bus {
            self.beside_carrier(seat, player.place)
        } else if let Some(seat) = player.seat {
            self.rides.foot_of(seat)
        } else if let Some(berth) = player.berth {
            self.trains.platform_of(berth)
        } else if let Some(ride) = player.hoist {
            Some(ride.ends_at())
        } else if let Some(play) = player.at_play {
            play.stands_under(&self.ground)
        } else if let Some(unit) = player.riding.and_then(|index| self.crafts.get(index)) {
            beside_what_works(unit)
        } else {
            self.outside_of(player.place)
        };
        set_down.unwrap_or_else(|| player.stood_at())
    }
}
