//! Charging electric cars.
//!
//! Some street lights have a box on their post that a car can be charged at.
//! Whoever plugs one in pays for the electricity as it flows, until the
//! battery is full, someone drives off, their money or the mains run out, or
//! the light is knocked down.

use super::{CarUnit, PlayServer};
use crate::ServerContext;
use ow_agents::compass_words;
use ow_built::StreetLight;
use ow_destruction::{ObjectKey, ObjectKind};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_inventory::money_text;
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;

/// How much is paid at a time, in cents.
const PAID_AT_A_TIME_CENTS: f64 = 25.0;
/// A car that goes faster than this is not standing, in metres per second.
const STANDS_BELOW_M_S: f32 = 0.5;
/// The nearest a driver is told that a charging post is, in metres: nobody
/// needs the way to one they stand beside.
const TOLD_IN_STEPS_OF_M: f64 = 10.0;

/// A car that is being charged.
#[derive(Debug, Clone, Copy)]
pub(super) struct Charging {
    /// Who pays.
    payer: PeerId,
    /// What has flowed and is not paid for yet, in cents.
    owed_cents: f64,
    paid_cents: i64,
}

/// How the charging of cars goes, kept as a resource of the server's world
/// for checks and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ChargingWatch {
    /// How many cars are being charged now.
    pub plugged_in: usize,
    /// How many times one was plugged in.
    pub begun: u32,
    /// What has been paid, in cents.
    pub paid_cents: i64,
}

impl PlayServer {
    /// The nearest street light that works as a charging post, and how far
    /// off it is in metres.
    fn nearest_charger(&self, from: Geodetic) -> Option<(Geodetic, f64)> {
        let here = from.to_ecef();
        let stands = |tile: TileId, light: &StreetLight| {
            let key = ObjectKey::new(ObjectKind::Prop, light.number);
            !self.damage.book.condition(tile, key).is_destroyed()
        };
        self.ground
            .built_worked()
            .flat_map(|(tile, worked)| worked.chargers.iter().map(|light| (tile.id, light)))
            .map(|(tile, light)| {
                let foot = Geodetic::from_degrees(
                    light.point.latitude_deg,
                    light.point.longitude_deg,
                    f64::from(light.base_m),
                );
                (tile, light, foot, foot.to_ecef().distance(here))
            })
            .filter(|(tile, light, ..)| stands(*tile, light))
            .min_by(|a, b| a.3.total_cmp(&b.3))
            .map(|(_, _, foot, away_m)| (foot, away_m))
    }

    /// Whether an electric car stands where the cable of a post reaches it.
    pub(super) fn can_charge(&self, unit: &CarUnit) -> bool {
        self.power.is_on()
            && unit.car.speed_m_s.abs() < STANDS_BELOW_M_S
            && self
                .nearest_charger(unit.place)
                .is_some_and(|(_, away_m)| away_m <= self.garage.electric.cable_reach_m)
    }

    /// The line of a car's panel about charging it.
    pub(super) fn charging_line(&self, unit: &CarUnit) -> String {
        let full = unit.fuel * 100.0;
        match &unit.charging {
            Some(charging) => format!(
                "3 Unplug it: {full:.0}% charged, {} so far",
                money_text(charging.paid_cents)
            ),
            None => {
                let price = self.garage.electric.price_cents(1.0 - unit.fuel);
                format!(
                    "3 Charge it, it is {full:.0}% full: {} for all of it",
                    money_text(price.round() as i64)
                )
            }
        }
    }

    /// What the driver of a car that stands with little charge is told.
    pub(super) fn low_battery_words(&self, unit: &CarUnit) -> String {
        let state = if unit.has_fuel(&self.garage.fuel) {
            "The battery is low"
        } else {
            "The battery is flat"
        };
        match self.nearest_charger(unit.place) {
            Some((_, away_m)) if away_m <= self.garage.electric.cable_reach_m => {
                format!("{state}. Press E to get out and charge it")
            }
            Some((foot, away_m)) => {
                let to = LocalFrame::at(unit.place).to_local(foot.to_ecef());
                format!(
                    "{state}. A charging post is {:.0} m to the {}. Press E to get out",
                    (away_m / TOLD_IN_STEPS_OF_M).round() * TOLD_IN_STEPS_OF_M,
                    compass_words(to.x.atan2(-to.z))
                )
            }
            None => format!("{state}. Press E to get out"),
        }
    }

    /// Plugs a car in for a player who pays, or unplugs it.
    pub(super) fn plug_in_or_out(
        &mut self,
        peer: PeerId,
        index: usize,
        context: &mut ServerContext<'_>,
    ) {
        let Some(unit) = self.cars.get_mut(index) else {
            return;
        };
        let line = if unit.charging.take().is_some() {
            "a player unplugged an electric car"
        } else {
            unit.charging = Some(Charging {
                payer: peer,
                owed_cents: 0.0,
                paid_cents: 0,
            });
            self.garage.charging.begun += 1;
            "a player plugged an electric car in"
        };
        context.ports.telemetry.log(Severity::Info, "play", line);
    }

    /// Lets the electricity flow for `dt` seconds.
    pub(super) fn step_charging(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let rules = self.garage.electric;
        for index in 0..self.cars.len() {
            let Some(unit) = self.cars.get(index) else {
                continue;
            };
            let Some(mut charging) = unit.charging else {
                continue;
            };
            let may_go_on = !unit.gone && unit.driver.is_none() && self.can_charge(unit);
            let share = rules.charged(dt).min(1.0 - unit.fuel).max(0.0);
            let is_full = unit.fuel >= 1.0;
            charging.owed_cents += rules.price_cents(share);
            let mut can_pay = true;
            if charging.owed_cents >= PAID_AT_A_TIME_CENTS || is_full || !may_go_on {
                let due = charging.owed_cents.floor() as i64;
                can_pay = self
                    .players
                    .get_mut(&charging.payer)
                    .is_some_and(|player| player.inventory.pay(due).is_ok());
                if can_pay {
                    charging.owed_cents -= due as f64;
                    charging.paid_cents += due;
                    self.garage.charging.paid_cents += due;
                }
            }
            let goes_on = may_go_on && can_pay && !is_full;
            let Some(unit) = self.cars.get_mut(index) else {
                continue;
            };
            if goes_on {
                unit.fuel = (unit.fuel + share).min(1.0);
            } else {
                let line = format!(
                    "an electric car was charged to {:.0}% for {}",
                    unit.fuel * 100.0,
                    money_text(charging.paid_cents)
                );
                context.ports.telemetry.log(Severity::Info, "play", &line);
            }
            unit.charging = goes_on.then_some(charging);
        }
        self.garage.charging.plugged_in = self
            .cars
            .iter()
            .filter(|unit| unit.charging.is_some())
            .count();
        context.world.insert_resource(self.garage.charging);
    }
}
