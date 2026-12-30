//! Parking meters, and the tickets of whoever does not pay.
//!
//! Whoever leaves a car beside a meter while it takes money is told so. They pay for an hour at
//! the meter. A car whose time has run out for long enough gets a ticket, which is paid when
//! somebody drives it off. Cars that stood there before anybody drove them are left alone. How
//! much it costs and when is in the `meter` rules.

use super::{PlayServer, Player};
use crate::ServerContext;
use ow_built::FittingKind;
use ow_character::Mode;
use ow_geo::Geodetic;
use ow_inventory::money_text;
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_rules::rule_struct;
use ow_session::NetId;

/// How near a meter the middle of a car stands that is parked at it, in metres.
const PARKED_WITHIN_M: f64 = 4.5;
/// How near a meter somebody stands who pays at it, in metres.
const REACH_M: f64 = 1.4;
/// How far a car may shift and still stand in the same place, in metres.
const SHIFTS_M: f64 = 2.0;
/// The time between two looks at the parked cars, in seconds.
const LOOKS_EVERY_S: f64 = 1.0;
/// How long words about a meter are shown, in seconds.
const TOLD_FOR_S: f64 = 6.0;
/// The seconds in an hour and in a minute.
const HOUR_S: f64 = 3_600.0;
const MINUTE_S: f64 = 60.0;

rule_struct! {
    /// What parking at a meter costs, and when.
    pub struct MeterRules under "meter" {
        /// What an hour costs, in dollars. At 0 no meter takes money and nobody gets a ticket.
        dollars_an_hour: 2.0,
        /// The hour of the day from which meters take money, 0 to 24.
        from_hour: 9.0,
        /// The hour of the day at which they stop, 0 to 24.
        until_hour: 18.0,
        /// How long a car may stand there unpaid before it gets a ticket, in minutes.
        grace_min: 5.0,
        /// What a ticket costs, in dollars.
        ticket_dollars: 35.0,
    }
}

/// What meters have done in a session, kept as a resource of the server's world for checks and
/// tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MeterWatch {
    /// How many hours were paid for.
    pub paid: u32,
    /// How many tickets were written.
    pub tickets: u32,
    /// How many of them were paid.
    pub settled: u32,
}

/// A car that somebody left at a meter.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Parked {
    /// The number of the car among those of the players, and what it is known as.
    index: usize,
    net_id: NetId,
    /// Who left it.
    by: PeerId,
    /// Where it stands, and the foot of the meter.
    place: Geodetic,
    meter: Geodetic,
    /// The second of play until which it is paid for, if it was, and until which it gets no
    /// ticket.
    paid_until_s: Option<f64>,
    ticket_at_s: f64,
    has_ticket: bool,
}

impl Parked {
    /// Whether somebody still has to pay for it at a second of play.
    fn is_owed(&self, seconds: f64) -> bool {
        !self.has_ticket && self.paid_until_s.is_none_or(|until_s| until_s <= seconds)
    }
}

/// The parking meters of a session.
#[derive(Debug, Default)]
pub(super) struct Meters {
    pub(super) rules: MeterRules,
    parked: Vec<Parked>,
    watch: MeterWatch,
    looks_in_s: f64,
}

impl Meters {
    /// Whether meters take money at an hour of the day.
    fn take_money(&self, hour: f64) -> bool {
        self.price_cents() > 0 && (self.rules.from_hour..self.rules.until_hour).contains(&hour)
    }

    fn price_cents(&self) -> i64 {
        (self.rules.dollars_an_hour.max(0.0) * 100.0).round() as i64
    }

    fn ticket_cents(&self) -> i64 {
        (self.rules.ticket_dollars.max(0.0) * 100.0).round() as i64
    }

    fn grace_s(&self) -> f64 {
        self.rules.grace_min.max(0.0) * MINUTE_S
    }
}

impl PlayServer {
    /// The car that a player could pay for at the meter they stand at, as its number among
    /// those at meters.
    fn at_meter(&self, peer: PeerId, player: &Player, seconds: f64) -> Option<usize> {
        if player.character.mode != Mode::OnFoot || player.driving.is_some() {
            return None;
        }
        let here = player.place.to_ecef();
        let found = self.meters.parked.iter().position(|car| {
            car.by == peer && car.is_owed(seconds) && car.meter.to_ecef().distance(here) <= REACH_M
        });
        found.filter(|_| self.meters.take_money(self.hour(seconds)))
    }

    /// What the use control would do at a meter.
    pub(super) fn meter_prompt(
        &self,
        peer: PeerId,
        player: &Player,
        seconds: f64,
    ) -> Option<String> {
        self.at_meter(peer, player, seconds)?;
        let cents = self.meters.price_cents();
        let price = money_text(cents);
        Some(if player.inventory.money_cents < cents {
            format!("An hour at the meter is {price} and you are short")
        } else {
            format!("Press E to pay for an hour at the meter: {price}")
        })
    }

    /// The use control at a meter. Returns whether the press was used up.
    pub(super) fn use_meter(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let seconds = context.clock.simulated_seconds();
        let found = self
            .players
            .get(&peer)
            .and_then(|player| self.at_meter(peer, player, seconds));
        let cents = self.meters.price_cents();
        let (Some(at), Some(player)) = (found, self.players.get_mut(&peer)) else {
            return false;
        };
        // Whoever is short keeps their money.
        if player.inventory.pay(cents).is_err() {
            return true;
        }
        player.said = Some((
            "Your car may stand here for an hour.".to_owned(),
            seconds + TOLD_FOR_S,
        ));
        let grace_s = self.meters.grace_s();
        if let Some(car) = self.meters.parked.get_mut(at) {
            car.paid_until_s = Some(seconds + HOUR_S);
            car.ticket_at_s = seconds + HOUR_S + grace_s;
        }
        self.meters.watch.paid += 1;
        let line = format!("a player paid {} at a parking meter", money_text(cents));
        context.ports.telemetry.log(Severity::Info, "play", &line);
        true
    }

    /// Has whoever drives a car off pay the ticket on its window.
    pub(super) fn settle_ticket(&mut self, peer: PeerId, index: usize, seconds: f64) {
        let Some(at) = self.meters.parked.iter().position(|car| car.index == index) else {
            return;
        };
        let car = self.meters.parked.swap_remove(at);
        if !car.has_ticket {
            return;
        }
        let ticket_cents = self.meters.ticket_cents();
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        let cents = ticket_cents.min(player.inventory.money_cents.max(0));
        player.inventory.money_cents -= cents;
        let price = money_text(cents);
        player.said = Some((
            format!("You pay the parking ticket on the window: {price}."),
            seconds + TOLD_FOR_S,
        ));
        self.meters.watch.settled += 1;
    }

    /// One tick of `dt` seconds of the cars at meters.
    pub(super) fn step_meters(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        self.meters.looks_in_s -= dt;
        if self.meters.looks_in_s > 0.0 {
            return;
        }
        self.meters.looks_in_s = LOOKS_EVERY_S;
        let seconds = context.clock.simulated_seconds();
        let takes_money = self.meters.take_money(self.hour(seconds));
        let cars = &self.cars;
        self.meters.parked.retain(|car| {
            cars.get(car.index).is_some_and(|unit| {
                !unit.gone
                    && unit.net_id == car.net_id
                    && unit.driver.is_none()
                    && unit.place.to_ecef().distance(car.place.to_ecef()) <= SHIFTS_M
            })
        });
        if takes_money {
            self.find_parked(seconds);
            self.write_tickets(seconds, context);
        }
        context.world.insert_resource(self.meters.watch);
    }

    /// Notes the cars that players have just left at meters, and tells them.
    fn find_parked(&mut self, seconds: f64) {
        let mut found = Vec::new();
        for (peer, player) in &self.players {
            let Some(net_id) = player.phone.drove.filter(|_| player.driving.is_none()) else {
                continue;
            };
            if self.meters.parked.iter().any(|car| car.net_id == net_id) {
                continue;
            }
            let left = self
                .cars
                .iter()
                .enumerate()
                .find(|(_, unit)| unit.net_id == net_id && !unit.gone && unit.driver.is_none());
            let Some((index, unit)) = left else {
                continue;
            };
            let middle = unit.place.to_ecef();
            let nearest = self
                .damage
                .of_kind(FittingKind::Meter)
                .map(|meter| (meter.foot.to_ecef().distance(middle), meter.foot))
                .filter(|(far_m, _)| *far_m <= PARKED_WITHIN_M)
                .min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((_, meter)) = nearest {
                found.push(Parked {
                    index,
                    net_id,
                    by: *peer,
                    place: unit.place,
                    meter,
                    paid_until_s: None,
                    ticket_at_s: seconds + self.meters.grace_s(),
                    has_ticket: false,
                });
            }
        }
        let price = money_text(self.meters.price_cents());
        for car in found {
            if let Some(player) = self.players.get_mut(&car.by) {
                player.said = Some((
                    format!("Your car stands at a parking meter: {price} an hour."),
                    seconds + TOLD_FOR_S,
                ));
            }
            self.meters.parked.push(car);
        }
    }

    /// Puts tickets on the cars whose time has run out.
    fn write_tickets(&mut self, seconds: f64, context: &mut ServerContext<'_>) {
        let price = money_text(self.meters.ticket_cents());
        for car in &mut self.meters.parked {
            if !car.is_owed(seconds) || seconds < car.ticket_at_s {
                continue;
            }
            car.has_ticket = true;
            self.meters.watch.tickets += 1;
            if let Some(player) = self.players.get_mut(&car.by) {
                player.said = Some((
                    format!("Your car got a parking ticket: {price}."),
                    seconds + TOLD_FOR_S,
                ));
            }
            let line = format!(
                "a car at a parking meter at {:.6}, {:.6} got a ticket",
                car.place.latitude_deg(),
                car.place.longitude_deg()
            );
            context.ports.telemetry.log(Severity::Info, "play", &line);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meters_take_money_by_day_and_not_when_they_are_free() {
        let mut meters = Meters::default();
        let at = |meters: &Meters| [8.9, 9.0, 17.9, 18.0].map(|hour| meters.take_money(hour));
        assert_eq!(at(&meters), [false, true, true, false]);
        meters.rules.dollars_an_hour = 0.0;
        assert_eq!(at(&meters), [false; 4]);
    }
}
