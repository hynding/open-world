//! Taking a car that has broken down to where it is seen to.
//!
//! A tow truck lifts one off the roadside, and its driver rides along. Their car is seen to at
//! a gas station, or at a charging post when its battery is flat. Whoever lets it down there
//! is paid by how far it was; whoever leaves it anywhere else is not.

use super::{TowedCar, Traffic, stood_on};
use crate::ServerContext;
use crate::play::server::{PlayServer, Player};
use ow_agents::compass_words;
use ow_economy::ShopKind;
use ow_geo::{Geodetic, LocalFrame};
use ow_inventory::money_text;
use ow_math::hypot;
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::{NetId, Replicated};
use ow_traffic::Fault;
use ow_vehicles::CarKind;

/// How near the pumps or the post the car has to be let down, in metres, and how much nearer
/// whoever brings it is told that this will do.
const THERE_WITHIN_M: f64 = 32.0;
const POST_WITHIN_M: f64 = 14.0;
/// How long its driver waits for somebody who has let it down anywhere else, in seconds.
const WAITS_S: f64 = 45.0;
/// How long word of it is shown, in seconds.
const TOLD_FOR_S: f64 = 6.0;
/// Distances are told in steps of this, in metres.
const IN_STEPS_OF_M: f64 = 10.0;

/// A car that was lifted off the roadside.
pub(super) struct Tow {
    car: NetId,
    fault: Fault,
    /// Whether its battery is flat, rather than its tank empty.
    electric: bool,
    from: Geodetic,
    /// Who took it on the hook, and how long it has not hung there, in seconds.
    by: PeerId,
    down_s: f64,
}

impl Traffic {
    /// What a car that has broken down is and where it stands, for whoever would lift it: its
    /// kind, the middle of it and the compass direction it faces, in radians.
    fn lifted(&self, id: u64) -> Option<(CarKind, Geodetic, f64)> {
        let car = self.cars.iter().find(|car| car.id == id)?;
        let place = stood_on(car.place, car.ground_drop);
        Some((car.kind, place, car.heading_rad))
    }
}

impl PlayServer {
    /// The car at the roadside that a tow truck could take.
    pub(in crate::play::server) fn towable(&self) -> Option<TowedCar> {
        let id = self.breakdowns.stands()?;
        let (kind, place, heading_rad) = self.traffic.lifted(id)?;
        Some(TowedCar {
            id,
            kind,
            place,
            heading_rad,
        })
    }

    /// Has the car at the roadside become one that can hang on a hook. Gives its number
    /// among the cars.
    pub(in crate::play::server) fn lift_broken(
        &mut self,
        peer: PeerId,
        context: &mut ServerContext<'_>,
    ) -> Option<usize> {
        let towed = self.towable()?;
        let at = self
            .traffic
            .cars
            .iter()
            .position(|car| car.id == towed.id)?;
        let car = self.traffic.cars.get(at)?;
        let (health, deck_m, body) = (car.health, car.place.height_m, car.body);
        let color = super::car_paint(car.id);
        let physics = &mut *context.ports.physics;
        // Two cannot stand in one place.
        if let Some(body) = body {
            let _ = physics.remove_body(body);
        }
        if let Some(car) = self.traffic.cars.get_mut(at) {
            car.body = None;
        }
        let on_deck = Some(deck_m);
        let index = self.put_car(
            towed.place,
            on_deck,
            towed.heading_rad,
            health,
            color,
            context,
        )?;
        let mut car = self.traffic.cars.remove(at);
        let was = context.world.get::<Replicated>(car.entity).map(|it| it.id);
        self.car_keeps_load(index, was, context.world);
        Traffic::remove(&mut car, context.world, &mut *context.ports.physics);
        self.traffic.frees_place_of(&car);
        let (fault, seconds) = (
            self.breakdowns.lifted(context.world)?,
            context.clock.simulated_seconds(),
        );
        self.breakdowns.over(seconds, context.clock.tick().0);
        self.goes_when_left(index);
        if matches!(fault, Fault::Tyre { .. }) {
            self.set_tyres_flat(index, true);
        }
        let unit = self.cars.get_mut(index)?;
        unit.fuel = if fault == Fault::Empty {
            0.0
        } else {
            car.energy
        };
        self.breakdowns.tow = Some(Tow {
            car: unit.net_id,
            fault,
            electric: unit.electric,
            from: unit.place,
            by: peer,
            down_s: 0.0,
        });
        self.breakdowns.watch.hooked += 1;
        Some(index)
    }

    /// Where the car on the hook is to go, as seen from a place, and whether that is a
    /// charging post.
    fn tow_goal(&self, tow: &Tow, from: Geodetic) -> (Option<(Geodetic, f64)>, bool) {
        if tow.electric && tow.fault == Fault::Empty {
            return (self.nearest_charger(from), true);
        }
        (self.town.nearest_of(ShopKind::Fuel, from), false)
    }

    /// What whoever has a car on the hook that broke down is told on the way.
    pub(in crate::play::server) fn tow_prompt(&self, player: &Player) -> Option<String> {
        let tow = self.breakdowns.tow.as_ref()?;
        let driven = player.driving.and_then(|index| self.cars.get(index))?;
        if !self.is_hitched_to(driven, tow.car) {
            return None;
        }
        let (goal, is_post) = self.tow_goal(tow, driven.place);
        let there_m = if is_post {
            POST_WITHIN_M
        } else {
            THERE_WITHIN_M
        };
        Some(match goal {
            Some((_, away_m)) if away_m <= there_m => {
                "Stop here and press 1 to let the car down".to_owned()
            }
            Some((at, away_m)) => {
                let to = LocalFrame::at(driven.place).to_local(at.to_ecef());
                let far_m = (away_m / IN_STEPS_OF_M).round() * IN_STEPS_OF_M;
                let way = compass_words(to.x.atan2(-to.z));
                if is_post {
                    format!("Tow the car to a charging post: {far_m:.0} m to the {way}")
                } else {
                    format!("Tow the car to the gas station: {far_m:.0} m to the {way}")
                }
            }
            None if is_post => "Tow the car to a charging post".to_owned(),
            None => "Tow the car to a gas station".to_owned(),
        })
    }

    /// One tick of the car that is towed: whether it is where it is to go.
    pub(super) fn step_tow(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let Some(mut tow) = self.breakdowns.tow.take() else {
            return;
        };
        let found = self.cars.iter().enumerate();
        let mut found = found.filter(|(_, unit)| !unit.gone && unit.net_id == tow.car);
        let Some((index, unit)) = found.next() else {
            return;
        };
        if self.is_hitched_behind(unit) {
            tow.down_s = 0.0;
            self.breakdowns.tow = Some(tow);
            return;
        }
        tow.down_s += dt;
        let (goal, is_post) = self.tow_goal(&tow, unit.place);
        let there_m = if is_post {
            POST_WITHIN_M
        } else {
            THERE_WITHIN_M
        };
        // On the way between two ends of the hook it may come down for a moment.
        let is_there = goal.is_some_and(|(_, away_m)| away_m <= there_m + 4.0);
        let place = unit.place;
        if !is_there {
            if tow.down_s < WAITS_S {
                self.breakdowns.tow = Some(tow);
            }
            return;
        }
        if tow.fault != Fault::Empty {
            self.set_tyres_flat(index, false);
        } else if let Some(unit) = self.cars.get_mut(index) {
            unit.fuel = 1.0;
        }
        let local = LocalFrame::at(tow.from).to_local(place.to_ecef());
        let towed_m = hypot(local.x, local.z);
        let cents = self.breakdowns.rules.tow_cents(towed_m);
        self.breakdowns.watch.towed += 1;
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!("a car that had broken down was towed {towed_m:.0} m and is seen to"),
        );
        if let Some(player) = self.players.get_mut(&tow.by) {
            player.inventory.money_cents += cents;
            player.said = Some((
                format!(
                    "They see to the car here. The driver gave you {}.",
                    money_text(cents)
                ),
                context.clock.simulated_seconds() + TOLD_FOR_S,
            ));
        }
    }
}
