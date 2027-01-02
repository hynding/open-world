//! Parking meters, and the tickets of whoever does not pay.
//!
//! Whoever leaves a car beside a meter while it takes money is told so. They pay for an hour at
//! the meter. To a car whose time has run out for long enough a parking officer comes, whom one
//! may be quicker than, and puts a ticket on it, which is paid when somebody drives it off. Cars that stood there before anybody drove them are left alone. How
//! much it costs and when is in the `meter` rules.

use super::medics::Medic;
use super::offered::Sight;
use super::{PlayServer, Player};
use crate::{ServerContext, spawn_replicated};
use ow_built::FittingKind;
use ow_character::{Mode, heading_vector};
use ow_geo::{Geodetic, LocalFrame};
use ow_inventory::money_text;
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_rules::rule_struct;
use ow_session::{Appearance, Dents, NetId, StandIn};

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
/// Within how far of somebody an officer walks to a car, in metres.
const SEEN_WITHIN_M: f64 = 120.0;
/// An officer does not come into view or go out of it nearer to anybody than this, in metres,
/// and needs so much room to walls there.
const NEAREST_M: f64 = 25.0;
const ROOM_M: f64 = 0.6;
/// How far from the line of the meters an officer walks, and how far from it and beside the
/// meter they write, in metres.
const WALKS_IN_M: f64 = 1.1;
const STANDS_IN_M: f64 = 0.1;
const BESIDE_METER_M: f64 = 0.9;
/// The colour of an officer's shirt, as linear red, green, blue and alpha.
const OFFICER_COLOR: [f32; 4] = [0.03, 0.05, 0.1, 1.0];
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
        /// 1 has an officer walk to the car with it where somebody may see that; at 0 it is on
        /// the car at once.
        officers: 1.0,
        /// How far from the car an officer comes into view, in metres.
        officer_from_m: 40.0,
        /// How fast an officer walks, in metres per second.
        officer_m_s: 1.5,
        /// How long an officer takes to write a ticket, in seconds.
        writes_s: 4.0,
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
    /// How many times an officer has set out to a car.
    pub officers: u32,
}

/// A parking officer on their round.
struct Officer {
    who: Medic,
    /// The car they go to, until they are done with it, and for how many seconds they have
    /// written.
    car: Option<NetId>,
    wrote_s: f64,
    /// Where they stand to write, and where they walk on to from there.
    beside: Geodetic,
    onward: Geodetic,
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
#[derive(Default)]
pub(super) struct Meters {
    pub(super) rules: MeterRules,
    parked: Vec<Parked>,
    officer: Option<Officer>,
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

    /// The meter a player could pay at.
    pub(super) fn meter_sight(&self, peer: PeerId, player: &Player, seconds: f64) -> Option<Sight> {
        let car = self
            .meters
            .parked
            .get(self.at_meter(peer, player, seconds)?)?;
        let (long_m, deep_m, high_m) = FittingKind::Meter.size_m();
        Some(Sight::spot(car.meter, 0.0, (long_m, high_m, deep_m)))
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
        context.world.insert_resource(self.meters.watch);
        self.step_officer(dt, context);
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

    /// Sends an officer to the cars whose time has run out, or puts the ticket on them at once
    /// where nobody sees it.
    fn write_tickets(&mut self, seconds: f64, context: &mut ServerContext<'_>) {
        let due: Vec<Parked> = self
            .meters
            .parked
            .iter()
            .filter(|car| car.is_owed(seconds) && seconds >= car.ticket_at_s)
            .copied()
            .collect();
        for car in due {
            let officer = self.meters.officer.as_ref();
            if officer.is_some_and(|officer| officer.car == Some(car.net_id)) {
                continue;
            }
            let watchers = self.watchers();
            let nearest_m = |at: Geodetic| {
                let at = at.to_ecef();
                let away = watchers.iter().map(|eye| eye.distance(at));
                away.fold(f64::INFINITY, f64::min)
            };
            let is_seen = self.meters.rules.officers >= 0.5 && nearest_m(car.place) < SEEN_WITHIN_M;
            if !is_seen {
                self.ticket(car.net_id, seconds, context);
            } else if officer.is_none() {
                match self.way_to(&car, nearest_m) {
                    Some(way) => self.send_meter_officer(&car, way, seconds, context),
                    None => self.ticket(car.net_id, seconds, context),
                }
            }
        }
    }

    /// Where an officer comes from, stands to write and walks on to for a car: along the
    /// pavement, from the end of it that is farther from everybody.
    fn way_to(&self, car: &Parked, nearest_m: impl Fn(Geodetic) -> f64) -> Option<[Geodetic; 3]> {
        let heading_rad = self.cars.get(car.index).map(|unit| unit.heading_rad)?;
        let along = heading_vector(heading_rad);
        // Away from the car is away from the road.
        let frame = LocalFrame::at(car.meter);
        let to_car = frame.to_local(car.place.to_ecef());
        let right = heading_vector(heading_rad + std::f64::consts::FRAC_PI_2);
        let off_road = right * if right.dot(to_car) > 0.0 { -1.0 } else { 1.0 };
        let at = |along_m: f64, off_m: f64| {
            Geodetic::from_ecef(frame.to_world(along * along_m + off_road * off_m))
        };
        let from_m = self.meters.rules.officer_from_m.max(NEAREST_M);
        let ends = [from_m, -from_m].map(|along_m| at(along_m, WALKS_IN_M));
        let [first, second] = ends;
        let (from, to) = if nearest_m(first) >= nearest_m(second) {
            (first, second)
        } else {
            (second, first)
        };
        let is_free = nearest_m(from) > NEAREST_M && self.is_clear_of_buildings(from, ROOM_M);
        is_free.then_some([from, at(BESIDE_METER_M, STANDS_IN_M), to])
    }

    /// Has an officer set out to a car, and tells whoever left it.
    fn send_meter_officer(
        &mut self,
        car: &Parked,
        [from, beside, onward]: [Geodetic; 3],
        seconds: f64,
        context: &mut ServerContext<'_>,
    ) {
        let height_m = self
            .ground
            .height_m(from.latitude_rad, from.longitude_rad)
            .unwrap_or(car.meter.height_m);
        let place = Geodetic { height_m, ..from };
        let look = Appearance::Figure {
            kind: StandIn::Person,
            size: self.person_size(),
            color: OFFICER_COLOR,
            ground_drop: 0.0,
            dents: Dents::NONE,
        };
        let at = Self::person_transform(place, 0.0);
        let (entity, _) = spawn_replicated(context.world, at, look);
        self.meters.officer = Some(Officer {
            who: Medic {
                entity,
                place,
                heading_rad: 0.0,
            },
            car: Some(car.net_id),
            wrote_s: 0.0,
            beside,
            onward,
        });
        self.meters.watch.officers += 1;
        if let Some(player) = self.players.get_mut(&car.by) {
            player.said = Some((
                "A parking officer is on the way to your car.".to_owned(),
                seconds + TOLD_FOR_S,
            ));
        }
        let line = "a parking officer set out to a car at a meter";
        context.ports.telemetry.log(Severity::Info, "play", line);
    }

    /// One tick of the officer who is out.
    fn step_officer(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let Some(mut officer) = self.meters.officer.take() else {
            return;
        };
        let seconds = context.clock.simulated_seconds();
        let speed_m_s = self.meters.rules.officer_m_s.max(0.1);
        // One that has been paid for or driven off meanwhile is not theirs any more.
        officer.car = officer.car.filter(|id| {
            let mut parked = self.meters.parked.iter();
            parked.any(|car| car.net_id == *id && car.is_owed(seconds))
        });
        if let Some(id) = officer.car {
            if officer
                .who
                .goes(officer.beside, speed_m_s, dt, &self.ground)
            {
                let to_car = self
                    .meters
                    .parked
                    .iter()
                    .find(|car| car.net_id == id)
                    .map(|car| LocalFrame::at(officer.who.place).to_local(car.place.to_ecef()));
                if let Some(way) = to_car {
                    officer.who.heading_rad = way.x.atan2(-way.z);
                }
                officer.wrote_s += dt;
                if officer.wrote_s >= self.meters.rules.writes_s {
                    self.ticket(id, seconds, context);
                    officer.car = None;
                }
            }
        } else if officer
            .who
            .goes(officer.onward, speed_m_s, dt, &self.ground)
        {
            let here = officer.who.place.to_ecef();
            let is_looked_at = self
                .watchers()
                .iter()
                .any(|eye| eye.distance(here) < NEAREST_M);
            if !is_looked_at {
                context.world.despawn(officer.who.entity);
                return;
            }
        }
        officer.who.show(StandIn::Person, context.world);
        self.meters.officer = Some(officer);
    }

    /// Puts a ticket on a car, and tells whoever left it.
    fn ticket(&mut self, id: NetId, seconds: f64, context: &mut ServerContext<'_>) {
        let price = money_text(self.meters.ticket_cents());
        let Some(car) = self.meters.parked.iter_mut().find(|car| car.net_id == id) else {
            return;
        };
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
