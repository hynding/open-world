//! Errands: people on the street who pay to have a parcel taken to a shop.

use super::{Town, apart};
use crate::ServerContext;
use crate::play::server::{PlayServer, Player};
use ow_agents::{Deed, Stance, compass_words};
use ow_geo::{Geodetic, LocalFrame};
use ow_inventory::money_text;
use ow_math::hypot;
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::KeptErrand;

/// What the catalogue calls a parcel.
pub(in crate::play::server) const PARCEL: &str = "parcel";
/// Two doors nearer each other than this are the same one, in metres.
const SAME_DOOR_M: f64 = 2.0;

/// An errand a player is on.
#[derive(Debug, Clone, PartialEq)]
pub(in crate::play::server) struct Errand {
    /// The number of whoever asked for it.
    asked_by: u64,
    /// The shop the parcel is for, and its door.
    shop: String,
    door: Geodetic,
    pays_cents: i64,
    /// The second of play after which it comes late.
    due_s: f64,
}

impl Errand {
    /// The errand as it is kept, `now` being the second of play.
    pub(in crate::play::server) fn kept(&self, now: f64) -> KeptErrand {
        KeptErrand {
            asked_by: self.asked_by,
            shop: self.shop.clone(),
            latitude_rad: self.door.latitude_rad,
            longitude_rad: self.door.longitude_rad,
            height_m: self.door.height_m,
            pays_cents: self.pays_cents,
            left_s: self.due_s - now,
        }
    }

    /// The errand that was kept, gone on with at the second `now` of play.
    pub(in crate::play::server) fn taken_up(kept: KeptErrand, now: f64) -> Self {
        Self {
            asked_by: kept.asked_by,
            shop: kept.shop,
            door: Geodetic::new(kept.latitude_rad, kept.longitude_rad, kept.height_m),
            pays_cents: kept.pays_cents,
            due_s: now + kept.left_s,
        }
    }
}

/// The way from one place to another: how far in metres, and its compass
/// direction in words.
pub(in crate::play::server) fn way(from: Geodetic, to: Geodetic) -> (f64, &'static str) {
    let local = LocalFrame::at(from).to_local(to.to_ecef());
    (
        hypot(local.x, local.z),
        compass_words(local.x.atan2(-local.z)),
    )
}

/// A distance as people say it: to the nearest ten metres.
pub(super) fn roughly(distance_m: f64) -> String {
    format!("{:.0} m", (distance_m / 10.0).round().max(1.0) * 10.0)
}

impl Town {
    /// The nearest open shop an errand from a place may go to: its name, its
    /// door and how far that is in metres.
    fn errand_from(&self, place: Geodetic, hour: f64) -> Option<(String, Geodetic, f64)> {
        self.shops
            .iter()
            .filter(|unit| {
                let is_out = unit.is_indoors() && unit.is_set_up();
                is_out && unit.shop.is_open(hour, &self.economy)
            })
            .map(|unit| (unit, apart(place, unit.door).0))
            .filter(|(_, far)| self.work.goes_to(*far))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(unit, far)| (unit.shop.name.clone(), unit.door, far))
    }
}

impl PlayServer {
    /// Asks the person `asked`, who stands at `from`, for work. Returns what they say.
    pub(super) fn give_errand(
        &mut self,
        peer: PeerId,
        asked: u64,
        from: Geodetic,
        context: &mut ServerContext<'_>,
    ) -> String {
        let now = context.clock.simulated_seconds();
        let hour = self.hour(now);
        let work = self.town.work;
        let found = self.town.errand_from(from, hour);
        let Some(player) = self.players.get_mut(&peer) else {
            return String::new();
        };
        if let Some(errand) = &player.errand
            && player.inventory.count(PARCEL) > 0
        {
            return format!("You still have a parcel to take to {}.", errand.shop);
        }
        let Some((shop, door, far)) = found.filter(|_| work.enabled >= 0.5) else {
            return "Nothing I can think of, sorry.".to_owned();
        };
        if player
            .inventory
            .add(PARCEL, 1, &self.town.catalogue)
            .is_err()
        {
            return "I have a parcel to send, but you are carrying too much.".to_owned();
        }
        let friend = player.regard.stance(asked, &self.town.regard) == Stance::Friend;
        let times = if friend {
            self.town.regard.friend_pays_times.max(0.0)
        } else {
            1.0
        };
        let pays_cents = (work.pays_cents(far) as f64 * times).round() as i64;
        let (_, direction) = way(from, door);
        let said = format!(
            "Could you take this parcel to {shop}? It is about {} {direction}. They will give \
             you {}, or less if you are long about it.",
            roughly(far),
            money_text(pays_cents)
        );
        player.errand = Some(Errand {
            asked_by: asked,
            shop,
            door,
            pays_cents,
            due_s: now + work.allows_s(far),
        });
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!("a player took on an errand over {far:.0} m"),
        );
        said
    }

    /// Hands over the parcel a player has brought to the shop `index`, if it
    /// is for that shop, and pays them. Returns what the keeper says.
    pub(super) fn hand_over_parcel(
        &mut self,
        peer: PeerId,
        index: usize,
        context: &mut ServerContext<'_>,
    ) -> Option<String> {
        let now = context.clock.simulated_seconds();
        let door = self.town.shops.get(index)?.door;
        let player = self.players.get_mut(&peer)?;
        let errand = player.errand.as_ref()?;
        if apart(errand.door, door).0 > SAME_DOOR_M {
            return None;
        }
        player.inventory.remove(PARCEL, 1).ok()?;
        let late = now > errand.due_s;
        if !late {
            player
                .regard
                .note(errand.asked_by, Deed::Served, &self.town.regard);
        }
        let given = self.town.work.gives_cents(errand.pays_cents, late);
        player.errand = None;
        player.inventory.money_cents += given;
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "a player brought a parcel {} and was paid {}",
                if late { "late" } else { "in time" },
                money_text(given)
            ),
        );
        Some(if late {
            format!("The parcel, at last. Here is {}.", money_text(given))
        } else {
            format!(
                "The parcel! Thank you. Here is {} for your trouble.",
                money_text(given)
            )
        })
    }

    /// Where a player's errand takes them, while they have the parcel.
    pub(in crate::play::server) fn errand_prompt(player: &Player) -> Option<String> {
        let errand = player.errand.as_ref()?;
        if player.inventory.count(PARCEL) == 0 {
            return None;
        }
        let (far, direction) = way(player.place, errand.door);
        Some(format!(
            "Parcel for {}: {} {direction}",
            errand.shop,
            roughly(far)
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_errand_taken_up_again_has_as_long_left() {
        let errand = Errand {
            asked_by: 77,
            shop: "Palm Kite Cafe".to_owned(),
            door: Geodetic::from_degrees(34.0, -118.5, 10.0),
            pays_cents: 850,
            due_s: 500.0,
        };
        let later = Errand::taken_up(errand.kept(440.0), 1_000.0);
        assert_eq!(later.due_s, 1_060.0);
        assert_eq!(later.door, errand.door);
    }

    #[test]
    fn the_way_is_told_as_people_tell_it() {
        let from = Geodetic::from_degrees(34.0, -118.5, 10.0);
        let to = Geodetic::from_degrees(34.001, -118.5, 10.0);
        let (far, direction) = way(from, to);
        assert_eq!((roughly(far).as_str(), direction), ("110 m", "north"));
        assert_eq!(roughly(2.0), "10 m");
    }
}
