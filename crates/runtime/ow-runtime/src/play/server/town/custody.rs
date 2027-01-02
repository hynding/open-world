//! The police who come for somebody in handcuffs and take them away.
//!
//! Whoever a player has put handcuffs on for a reason, a thief or somebody who came at them, is
//! waited for by a police car. An officer gets out, walks them to the car, and it drives off with
//! them. They are not seen again that day. All of it is in the `calm` rules.

use super::law::{OFFICER_COLOR, POLICE_CAR_IDS};
use super::{Person, Town, apart, given, offset};
use crate::ServerContext;
use crate::play::server::PlayServer;
use crate::play::server::medics::{CREW_RUNS_M_S, CREW_WALKS_M_S, Medic, is_near_enough};
use crate::play::server::traffic::{BESIDE_ROAD_M, Responder, Service};
use ow_geo::{Geodetic, LocalFrame};
use ow_inventory::money_text;
use ow_math::Transform;
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::StandIn;

/// The numbers of the cars that come for somebody, which no other police car has.
const CUSTODY_IDS: u64 = POLICE_CAR_IDS + 0x3_0000_0000;
/// How often it is tried to send a car, in ticks.
const SENDS_EVERY_TICKS: u64 = 60;
/// How near an officer comes to take somebody along, and how far ahead of the officer they then
/// walk, in metres.
const TAKES_WITHIN_M: f64 = 0.8;
const WALKS_AHEAD_M: f64 = 0.62;
/// How near the door of the car an officer has to be to let somebody in, in metres.
const DOOR_WITHIN_M: f64 = 0.9;
/// How far from the side of the car its back door is stood at, and how far behind the middle
/// that is, in metres.
const DOOR_BESIDE_M: f64 = 0.55;
const DOOR_BACK_M: f64 = 0.5;
/// How long an officer tries to come to somebody or to the car before the car is taken to be out
/// of reach on foot, in seconds.
const WALKS_AT_MOST_S: f64 = 90.0;

/// How far the police have come.
enum Stage {
    /// None has set out.
    Rung,
    /// A car of this number is on its way.
    Coming(u64),
    /// The officer is out of the car of this number.
    Out {
        car: u64,
        officer: Medic,
        /// Whether they have whoever it is with them.
        leads: bool,
        since_s: f64,
    },
}

/// Somebody in handcuffs for whom the police come.
struct Pickup {
    id: u64,
    /// The player who put the handcuffs on.
    by: PeerId,
    since_s: f64,
    stage: Stage,
}

/// Those the police come for.
#[derive(Default)]
pub(super) struct Custody {
    pickups: Vec<Pickup>,
    numbered: u64,
    pub(super) taken: u32,
}

impl Custody {
    /// Rings the police for somebody a player has put handcuffs on.
    pub(super) fn ring(&mut self, id: u64, by: PeerId) {
        self.pickups.push(Pickup {
            id,
            by,
            since_s: 0.0,
            stage: Stage::Rung,
        });
    }

    /// Whether the police are on their way to somebody, or with them, so that the handcuffs are
    /// kept on.
    pub(super) fn comes_for(&self, id: u64) -> bool {
        let mut pickups = self.pickups.iter();
        pickups.any(|pickup| pickup.id == id && !matches!(pickup.stage, Stage::Rung))
    }

    /// Whether an officer has somebody with them.
    pub(super) fn leads(&self, id: u64) -> bool {
        let mut pickups = self.pickups.iter();
        pickups
            .any(|pickup| pickup.id == id && matches!(pickup.stage, Stage::Out { leads: true, .. }))
    }

    /// Where the cars are that come, by the number of whom they come for, and where the officers
    /// are who have got out.
    pub(super) fn officers(&self) -> Vec<Geodetic> {
        let pickups = self.pickups.iter();
        pickups
            .filter_map(|pickup| match &pickup.stage {
                Stage::Out { officer, .. } => Some(officer.place),
                _ => None,
            })
            .collect()
    }
}

impl Town {
    /// Takes somebody out of the town for the rest of the day.
    fn takes_out(&mut self, id: u64) -> Option<Person> {
        let index = self.people.iter().position(|person| person.id == id)?;
        let person = self.people.remove(index);
        let slots = self.stretches.get_mut(&person.tile);
        let slot = slots
            .and_then(|list| list.get_mut(person.stretch))
            .and_then(|stretch| stretch.slots.get_mut(person.slot));
        if let Some(slot) = slot {
            slot.out = false;
            slot.has_left = true;
        }
        let today = self.today;
        self.taken_away.retain(|_, day| *day == today);
        self.taken_away.insert(id, today);
        Some(person)
    }
}

/// Where somebody is let into the back of a car: at its right side.
fn back_door(car: &Responder) -> Geodetic {
    let (sin, cos) = car.heading_rad.sin_cos();
    let right_m = car.half_m.0 + DOOR_BESIDE_M;
    offset(
        &LocalFrame::at(car.place),
        cos * right_m - sin * DOOR_BACK_M,
        -sin * right_m - cos * DOOR_BACK_M,
        car.place.height_m,
    )
}

impl PlayServer {
    /// One tick of the police who come for people in handcuffs.
    pub(in crate::play::server) fn step_custody(
        &mut self,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) {
        let pickups = std::mem::take(&mut self.calming.custody.pickups);
        let mut on = Vec::with_capacity(pickups.len());
        for pickup in pickups {
            on.extend(self.goes_for(pickup, dt, context));
        }
        // Whoever was put in handcuffs meanwhile comes after them.
        on.append(&mut self.calming.custody.pickups);
        self.calming.custody.pickups = on;
    }

    /// Moves one on by a tick. Returns it unless it is over.
    fn goes_for(
        &mut self,
        mut pickup: Pickup,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) -> Option<Pickup> {
        let rules = self.calming.rules;
        pickup.since_s += dt;
        let mut people = self.town.people.iter();
        let held = people.find(|person| person.id == pickup.id);
        let held = held.filter(|person| person.is_cuffed && person.composure.is_held());
        let Some(at) = held.map(|person| person.place) else {
            // Somebody took the handcuffs off, or they were left behind.
            self.pickup_ends(pickup.stage, context);
            return None;
        };
        match &mut pickup.stage {
            Stage::Rung => {
                let is_time = pickup.since_s >= rules.police_after_s
                    && context.clock.tick().0.is_multiple_of(SENDS_EVERY_TICKS);
                if is_time && let Some(car) = self.sends_for(at, context) {
                    pickup.stage = Stage::Coming(car);
                }
            }
            Stage::Coming(number) => {
                let number = *number;
                match self.traffic.responder(number) {
                    Some(car) if car.is_there || is_near_enough(&car, at) => {
                        self.traffic.halt_responder(number);
                        let officer = self.gets_out(&car, -1.0, OFFICER_COLOR, context);
                        pickup.stage = Stage::Out {
                            car: number,
                            officer,
                            leads: false,
                            since_s: 0.0,
                        };
                    }
                    Some(_) => {}
                    // It ran into something: another one.
                    None => pickup.stage = Stage::Rung,
                }
            }
            Stage::Out {
                car: number,
                officer,
                leads,
                since_s,
            } => {
                *since_s += dt;
                let car = self.traffic.responder(*number);
                let Some(car) = car.filter(|_| *since_s < WALKS_AT_MOST_S) else {
                    context.world.despawn(officer.entity);
                    self.traffic.dismiss_responder(*number);
                    pickup.stage = Stage::Rung;
                    return Some(pickup);
                };
                if *leads {
                    let door = back_door(&car);
                    officer.goes(door, CREW_WALKS_M_S, dt, &self.ground);
                    officer.show(StandIn::Person, context.world);
                    self.is_led(pickup.id, officer, context);
                    if apart(officer.place, door).0 <= DOOR_WITHIN_M {
                        self.is_taken_away(&pickup, context);
                        self.pickup_ends(pickup.stage, context);
                        return None;
                    }
                } else {
                    officer.goes(at, CREW_RUNS_M_S, dt, &self.ground);
                    officer.show(StandIn::Person, context.world);
                    if apart(officer.place, at).0 <= TAKES_WITHIN_M {
                        *leads = true;
                        *since_s = 0.0;
                        let line = "an officer leads somebody in handcuffs to a police car";
                        context.ports.telemetry.log(Severity::Info, "play", line);
                    }
                }
            }
        }
        Some(pickup)
    }

    /// Sends a police car to a place. Returns its number.
    fn sends_for(&mut self, at: Geodetic, context: &mut ServerContext<'_>) -> Option<u64> {
        let players = self.watchers();
        let shapes = self.traffic_shapes();
        self.calming.custody.numbered += 1;
        let number = CUSTODY_IDS + self.calming.custody.numbered;
        let car = self.traffic.send_responder(
            Service::Police,
            (number, at.to_ecef(), BESIDE_ROAD_M),
            &players,
            &shapes,
            context.world,
            &mut *context.ports.physics,
        )?;
        let from_m = self
            .traffic
            .responder(car)
            .map_or(0.0, |car| apart(car.place, at).0);
        let line = format!("a police car sets out {from_m:.0} m from somebody in handcuffs");
        context.ports.telemetry.log(Severity::Info, "play", &line);
        Some(car)
    }

    /// Has somebody in handcuffs walk before an officer.
    fn is_led(&mut self, id: u64, officer: &Medic, context: &mut ServerContext<'_>) {
        let (sin, cos) = officer.heading_rad.sin_cos();
        let mut place = offset(
            &LocalFrame::at(officer.place),
            sin * WALKS_AHEAD_M,
            cos * WALKS_AHEAD_M,
            officer.place.height_m,
        );
        let ground = &self.ground;
        place.height_m = ground
            .surface_m(place.latitude_rad, place.longitude_rad, place.height_m)
            .unwrap_or(place.height_m);
        let mut people = self.town.people.iter_mut();
        let Some(person) = people.find(|person| person.id == id) else {
            return;
        };
        person.place = place;
        person.heading_rad = officer.heading_rad;
        if let Some(transform) = context.world.get_mut::<Transform>(person.entity) {
            *transform = Self::person_transform(place, officer.heading_rad);
        }
    }

    /// Somebody gets into the police car, and is not seen again that day.
    fn is_taken_away(&mut self, pickup: &Pickup, context: &mut ServerContext<'_>) {
        let Some(mut person) = self.town.takes_out(pickup.id) else {
            return;
        };
        person.vanish(&mut *context.ports.physics, context.world);
        self.calming.custody.taken += 1;
        let name = given(&person.identity);
        let line = "the police have taken somebody in handcuffs away";
        context.ports.telemetry.log(Severity::Info, "play", line);
        self.tell_near(
            person.place,
            &format!("The police take {name} away."),
            context,
        );
        let cents = (self.calming.rules.thanks_dollars.max(0.0) * 100.0).round() as i64;
        let until_s = context.clock.simulated_seconds() + super::law::TOLD_FOR_S;
        if let Some(player) = self.players.get_mut(&pickup.by)
            && cents > 0
        {
            player.inventory.money_cents += cents;
            let thanks = money_text(cents);
            let said = format!("The police take {name} away. They thank you with {thanks}.");
            player.said = Some((said, until_s));
        }
    }

    /// Lets the car and the officer of a pickup go.
    fn pickup_ends(&mut self, stage: Stage, context: &mut ServerContext<'_>) {
        match stage {
            Stage::Rung => {}
            Stage::Coming(car) => self.traffic.dismiss_responder(car),
            Stage::Out { car, officer, .. } => {
                context.world.despawn(officer.entity);
                self.traffic.dismiss_responder(car);
            }
        }
    }
}
