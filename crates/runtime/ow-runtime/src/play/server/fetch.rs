//! Having the car you drove last brought to you, by phone.
//!
//! The drive is not shown: some time after the call the car stands beside whoever
//! asked for it, on level ground off the road.

use super::open_ground::Room;
use super::town::{Panel, apart};
use super::{PlayServer, SEA_REACHES_M};
use crate::ServerContext;
use ow_geo::{Geodetic, LocalFrame};
use ow_inventory::money_text;
use ow_math::{DQuat, DVec3, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::NetId;
use std::f64::consts::TAU;

/// How far from whoever asked for it the car is put at first, in metres, and how many
/// ways round are tried.
const BESIDE_M: f64 = 7.0;
const WAYS_ROUND: u32 = 8;
/// The farthest from them it may end up, in metres.
const WITHIN_M: f64 = 60.0;
/// How much room it needs around its middle, in metres.
const CAR_ROOM_M: f64 = 2.8;
/// How far its middle stays from anybody and from other cars, in metres.
const CLEAR_OF_PEOPLE_M: f64 = 3.6;
const CLEAR_OF_CARS_M: f64 = 6.0;
/// A car nearer than this is walked to, in metres.
const NEAR_ENOUGH_M: f64 = 40.0;
/// How long what is said about it is shown, in seconds.
const TOLD_FOR_S: f64 = 6.0;

/// A car on its way to whoever drove it last.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Fetch {
    /// How long it still takes, in seconds.
    left_s: f64,
    car: NetId,
    /// What it costs once it is there, in cents.
    cents: i64,
}

impl PlayServer {
    /// Which of the cars is known by a number, unless somebody drives, mends or tows
    /// it.
    fn free_car(&self, car: NetId) -> Option<usize> {
        let index = self
            .cars
            .iter()
            .position(|unit| !unit.gone && unit.net_id == car)?;
        let unit = self.cars.get(index)?;
        let is_free = unit.driver.is_none() && !unit.mending && self.tow_of(unit.body).is_none();
        is_free.then_some(index)
    }

    /// Has the car a player drove last set out for them, or gives the words for why
    /// it does not.
    pub(super) fn send_for_car(&mut self, peer: PeerId, seconds: f64) -> Result<(), String> {
        let rules = self.cab_rules;
        if rules.brings_cars < 0.5 {
            return Err("Nobody brings cars here.".to_owned());
        }
        let Some(player) = self.players.get(&peer) else {
            return Ok(());
        };
        let Some(car) = player.phone.drove else {
            return Err("You have not driven a car yet.".to_owned());
        };
        if player.phone.fetch.is_some() {
            return Err("It is on its way.".to_owned());
        }
        let Some(unit) = self.free_car(car).and_then(|index| self.cars.get(index)) else {
            return Err("Your car is not free to be brought.".to_owned());
        };
        if apart(player.place, unit.place).0 < NEAR_ENOUGH_M {
            return Err("It stands close by.".to_owned());
        }
        let cents = (rules.brings_dollars.max(0.0) * 100.0).round() as i64;
        if player.inventory.money_cents < cents {
            return Err(format!("That is {}. You are short.", money_text(cents)));
        }
        let left_s = rules.brings_after_s.max(0.0);
        if let Some(player) = self.players.get_mut(&peer) {
            player.phone.fetch = Some(Fetch { left_s, car, cents });
            player.panel = Panel::Closed;
            player.said = Some((
                "Your car is on its way to you.".to_owned(),
                seconds + TOLD_FOR_S,
            ));
        }
        Ok(())
    }

    /// One tick of the cars that are being brought.
    pub(super) fn step_fetches(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let due: Vec<(PeerId, Fetch)> = self
            .players
            .iter_mut()
            .filter_map(|(peer, player)| {
                let fetch = player.phone.fetch.as_mut()?;
                fetch.left_s -= dt;
                (fetch.left_s <= 0.0).then_some((*peer, *fetch))
            })
            .collect();
        for (peer, fetch) in due {
            let brought = self.bring(peer, fetch, context);
            let Some(player) = self.players.get_mut(&peer) else {
                continue;
            };
            let words = match brought {
                // The ground is not there yet.
                None => continue,
                Some(true) => {
                    player.inventory.money_cents -= fetch.cents.min(player.inventory.money_cents);
                    let price = money_text(fetch.cents);
                    context.ports.telemetry.log(
                        Severity::Info,
                        "play",
                        &format!("a player had their car brought for {price}"),
                    );
                    format!("Your car is here. That was {price}.")
                }
                Some(false) => "There was no way to bring your car there.".to_owned(),
            };
            player.phone.fetch = None;
            player.said = Some((words, context.clock.simulated_seconds() + TOLD_FOR_S));
        }
    }

    /// Stands a car beside a player, and says whether that could be done; nothing
    /// while the ground there is not known.
    fn bring(
        &mut self,
        peer: PeerId,
        fetch: Fetch,
        context: &mut ServerContext<'_>,
    ) -> Option<bool> {
        let player = self.players.get(&peer)?;
        let (place, facing_rad) = (player.place, player.character.facing_rad);
        let Some(index) = self.free_car(fetch.car) else {
            return Some(false);
        };
        let spot = match self.beside(place, facing_rad, index) {
            Room::Unknown => return None,
            Room::Nowhere => return Some(false),
            Room::At(spot) => spot,
        };
        let unit = self.cars.get_mut(index)?;
        let rest_m = f64::from(unit.car.rest_height_m());
        let at = Geodetic::new(
            spot.latitude_rad,
            spot.longitude_rad,
            spot.height_m + rest_m + 0.05,
        );
        let frame = LocalFrame::at(at);
        let turned = frame.orientation() * DQuat::from_rotation_y(-facing_rad);
        let transform = Transform::from_translation(frame.origin).with_rotation(turned.as_quat());
        let physics = context.ports.physics.as_mut();
        let _ = physics.set_body_transform(unit.body, transform);
        let _ = physics.set_body_velocity(unit.body, Vec3::ZERO, Vec3::ZERO);
        unit.place = at;
        unit.heading_rad = facing_rad;
        if let Some(drawn) = context.world.get_mut::<Transform>(unit.entity) {
            *drawn = transform;
        }
        // Being put down is not a crash.
        self.car_put_down_going(index, Vec3::ZERO);
        Some(true)
    }

    /// Dry, level room beside a place for one of the cars: ahead of whoever faces
    /// `facing_rad` there if it can be, else to another side.
    fn beside(&self, place: Geodetic, facing_rad: f64, car: usize) -> Room {
        let frame = LocalFrame::at(place);
        let dry_m = self.config.ocean.level_m() + SEA_REACHES_M;
        for way in 0..WAYS_ROUND {
            let angle = facing_rad + f64::from(way) / f64::from(WAYS_ROUND) * TAU;
            let to = DVec3::new(angle.sin(), 0.0, -angle.cos()) * BESIDE_M;
            let spot = match self.room_near(Geodetic::from_ecef(frame.to_world(to)), CAR_ROOM_M) {
                Room::At(spot) => spot,
                Room::Nowhere => continue,
                Room::Unknown => return Room::Unknown,
            };
            let is_clear = spot.height_m > dry_m
                && apart(spot, place).0 < WITHIN_M
                && self
                    .players
                    .values()
                    .all(|player| apart(spot, player.place).0 > CLEAR_OF_PEOPLE_M)
                && self.cars.iter().enumerate().all(|(index, unit)| {
                    index == car || unit.gone || apart(spot, unit.place).0 > CLEAR_OF_CARS_M
                });
            if is_clear {
                return Room::At(spot);
            }
        }
        Room::Nowhere
    }
}
