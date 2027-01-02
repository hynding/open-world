//! The cabs players call: one comes along the roads, waits for whoever called it, and drives
//! them and whoever gets in with them to where they want to go. Where no road leads to them,
//! or on from them, the ride is not seen: they are set down at the other end.

use super::phone::{Cab, To};
use super::town::apart;
use super::traffic::{BESIDE_ROAD_M, Service};
use super::{PlayServer, Player};
use crate::ServerContext;
use ow_character::{Character, CharacterRules};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use std::collections::BTreeSet;

/// The number of the first cab.
const CAB_IDS: u64 = 0x6361_6200_0000_0000;
/// How far from the road whoever called a cab may be, in metres: the nearest that will do.
const STANDS_WITHIN_M: [f64; 3] = [BESIDE_ROAD_M, 45.0, 90.0];
/// How far whoever called a cab may walk before it makes for where they are now, in metres.
const COMES_ANEW_M: f64 = 25.0;
/// How long it stands after somebody got in, for others to do so too, in seconds.
const MOVES_OFF_AFTER_S: f64 = 2.5;
/// How often it looks for the way on, in seconds.
const LOOKS_EVERY_S: f64 = 2.0;
/// How near the end of the way it knows it looks for more of it, in metres.
const LOOKS_WITHIN_M: f64 = 250.0;
/// How near the place it is going to it makes for the road beside that, and how far from the
/// road the place may be, in metres.
const NEARLY_THERE_M: f64 = 700.0;
const STOP_FROM_ROAD_M: f64 = 150.0;
/// How long it may stand still on its way to somebody before it has not found them, in
/// seconds.
const HELD_UP_S: f64 = 75.0;
/// How much nearer it has to come in how long to be getting anywhere, in metres and seconds.
const HEADWAY_M: f64 = 40.0;
const HEADWAY_WITHIN_S: f64 = 150.0;
/// How long what a driver says is shown, in seconds.
const TOLD_FOR_S: f64 = 6.0;

/// What is said when a cab has nowhere to go any more.
const NO_FARTHER: &str = "The cab can go no farther.";

/// What a cab on the road does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Leg {
    /// It is on its way to whoever called it, to this place.
    Comes(ow_geo::Geodetic),
    /// It has stood by them for so many seconds.
    Waits(f64),
    /// It stands for so many seconds more, and then drives on.
    MovesOff(f64),
    /// It is driving, `last` when it makes for the place itself.
    Drives { last: bool },
    /// It pulls over for somebody to get out: whether its driver has found where.
    PullsOver { found: bool },
}

/// A cab on the road.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Drive {
    /// Which car.
    pub(super) car: u64,
    /// Where it goes.
    pub(super) to: To,
    /// What that costs, in cents.
    pub(super) cents: i64,
    pub(super) leg: Leg,
    /// How long until it looks for its way again, in seconds.
    looks_s: f64,
    /// How near the stop it has been, in metres, and how long ago, in seconds.
    nearest_m: f64,
    since_s: f64,
}

/// Has a player be at a stop once the ground there is known.
fn taken_to(player: &mut Player, stop: &super::phone::CabStop, rules: &CharacterRules) {
    let health = player.character.health;
    player.character = Character::new(ow_math::DVec3::ZERO, stop.heading_rad, rules);
    player.character.health = health;
    player.place = stop.place;
    player.bus = None;
    player.along = None;
    // Put there once the ground is.
    player.world_known = false;
}

impl PlayServer {
    /// Sends a cab along the roads to a player who goes somewhere for so many cents. Returns nothing if none can come.
    pub(super) fn send_cab(
        &mut self,
        peer: PeerId,
        (to, cents): (To, i64),
        context: &mut ServerContext<'_>,
    ) -> Option<Cab> {
        if self.cab_rules.drives < 0.5 {
            return None;
        }
        let place = self.players.get(&peer)?.place;
        // As near to them as a road that a cab can come along goes.
        let beside_m = STANDS_WITHIN_M
            .into_iter()
            .find(|beside_m| self.traffic.can_come_near(place, *beside_m))?;
        self.cabs_sent += 1;
        let players = self.watchers();
        let shapes = self.traffic_shapes();
        let car = self.traffic.send_responder(
            Service::Cab,
            (CAB_IDS + self.cabs_sent, place.to_ecef(), beside_m),
            &players,
            &shapes,
            context.world,
            &mut *context.ports.physics,
        )?;
        let from_m = apart(self.traffic.responder(car)?.place, place).0;
        let line = format!("a cab set out {from_m:.0} m from a player");
        context.ports.telemetry.log(Severity::Info, "play", &line);
        Some(Cab::OnTheRoad(Drive {
            car,
            to,
            cents,
            leg: Leg::Comes(place),
            looks_s: LOOKS_EVERY_S,
            nearest_m: f64::INFINITY,
            since_s: 0.0,
        }))
    }

    /// The numbers of the cabs on the road and who called each.
    pub(super) fn cabs_called(&self) -> impl Iterator<Item = (PeerId, Drive)> + '_ {
        self.players
            .iter()
            .filter_map(|(peer, player)| match player.phone.cab {
                Some(Cab::OnTheRoad(drive)) => Some((*peer, drive)),
                _ => None,
            })
    }

    /// The ride of the cab a player sits in.
    fn cab_of(&self, player: &Player) -> Option<Drive> {
        let car = player.bus?.bus;
        self.cabs_called()
            .map(|(_, drive)| drive)
            .find(|drive| drive.car == car)
    }

    /// What somebody in a cab is told.
    pub(super) fn cab_prompt(&self, player: &Player) -> Option<String> {
        let drive = self.cab_of(player)?;
        if matches!(drive.leg, Leg::PullsOver { .. }) {
            return Some("The cab pulls over".to_owned());
        }
        let stop = self.stop_at(drive.to)?;
        let km = apart(player.place, stop.place).0 / 1_000.0;
        Some(format!(
            "To {}: {km:.1} km. Press E to get out, Q to be there at once",
            stop.name
        ))
    }

    /// Everybody in the cab of a number.
    fn aboard(&self, car: u64) -> Vec<PeerId> {
        self.players
            .iter()
            .filter(|(_, player)| player.bus.is_some_and(|seat| seat.bus == car))
            .map(|(peer, _)| *peer)
            .collect()
    }

    /// Has whoever sits in a cab be where it is going at once. Returns whether `peer` sits
    /// in one.
    pub(super) fn skip_ride(&mut self, peer: PeerId) -> bool {
        let Some(drive) = self
            .players
            .get(&peer)
            .and_then(|player| self.cab_of(player))
        else {
            return false;
        };
        self.be_there(drive);
        true
    }

    /// Sets everybody in a cab down at the other end.
    fn be_there(&mut self, drive: Drive) {
        let Some(stop) = self.stop_at(drive.to) else {
            return;
        };
        for player in self.players.values_mut() {
            if player.bus.is_some_and(|seat| seat.bus == drive.car) {
                taken_to(player, &stop, &self.character_rules);
                player.phone.cab = Some(Cab::There {
                    to: drive.to,
                    cents: drive.cents,
                    // As they got in.
                    paid: true,
                });
            }
        }
    }

    /// Has a player who waits for a cab be at a stop, whom none has driven there.
    pub(super) fn ride_unseen(&mut self, peer: PeerId, (to, cents): (To, i64), seconds: f64) {
        let stop = self.stop_at(to);
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        player.phone.cab = None;
        let Some(stop) = stop.filter(|_| super::phone::may_get_in(player)) else {
            let words = "The cab did not find you and drove off.".to_owned();
            player.said = Some((words, seconds + TOLD_FOR_S));
            return;
        };
        taken_to(player, &stop, &self.character_rules);
        player.phone.cab = Some(Cab::There {
            to,
            cents,
            paid: false,
        });
    }

    /// One tick of the cabs on the road.
    pub(super) fn step_cabs(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let called: Vec<(PeerId, Drive)> = self.cabs_called().collect();
        let wanted: BTreeSet<u64> = called.iter().map(|(_, drive)| drive.car).collect();
        self.traffic.dismiss_cabs_but(&wanted);
        for (peer, drive) in called {
            let next = self.step_cab(peer, drive, dt, context);
            if let Some(player) = self.players.get_mut(&peer)
                && matches!(player.phone.cab, Some(Cab::OnTheRoad(known)) if known.car == drive.car)
            {
                player.phone.cab = next;
            }
        }
        self.note_cab_doors();
    }

    /// Says something to a player, as the driver of their cab.
    fn driver_says(&mut self, peer: PeerId, words: String, seconds: f64) {
        if let Some(player) = self.players.get_mut(&peer) {
            player.said = Some((words, seconds + TOLD_FOR_S));
        }
    }

    /// One tick of a cab: what becomes of it.
    fn step_cab(
        &mut self,
        peer: PeerId,
        drive: Drive,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) -> Option<Cab> {
        let seconds = context.clock.simulated_seconds();
        let mut log = |line: &str| context.ports.telemetry.log(Severity::Info, "play", line);
        let mut drive = Drive {
            looks_s: drive.looks_s - dt,
            ..drive
        };
        let aboard = self.aboard(drive.car);
        let place = self.players.get(&peer)?.place;
        let Some(car) = self.traffic.responder(drive.car) else {
            // A wreck, or gone.
            if let Leg::Comes(_) | Leg::Waits(_) = drive.leg {
                return Some(Cab::Coming {
                    left_s: self.cab_rules.comes_after_s.max(0.0),
                    to: drive.to,
                    cents: drive.cents,
                });
            }
            self.driver_says(peer, NO_FARTHER.to_owned(), seconds);
            return None;
        };
        let looks = drive.looks_s <= 0.0;
        if looks {
            drive.looks_s = LOOKS_EVERY_S;
        }
        match drive.leg {
            Leg::Comes(for_place) => {
                if car.is_there {
                    self.driver_says(peer, "Your cab is here.".to_owned(), seconds);
                    log(&format!(
                        "a cab stands at {:.6}, {:.6}, {:.0} m from the player who called it",
                        car.place.latitude_rad.to_degrees(),
                        car.place.longitude_rad.to_degrees(),
                        apart(car.place, place).0
                    ));
                    drive.leg = Leg::Waits(0.0);
                } else if car.stood_s > HELD_UP_S {
                    return Some(Cab::Coming {
                        left_s: 0.0,
                        to: drive.to,
                        cents: drive.cents,
                    });
                } else if looks && apart(for_place, place).0 > COMES_ANEW_M {
                    // Where no road leads to where they are now it goes to where they were.
                    let _ = STANDS_WITHIN_M
                        .into_iter()
                        .any(|beside_m| self.traffic.redirect_near(drive.car, place, beside_m));
                    drive.leg = Leg::Comes(place);
                }
            }
            Leg::Waits(_) if !aboard.is_empty() => {
                drive.leg = Leg::MovesOff(MOVES_OFF_AFTER_S);
            }
            Leg::Waits(waited_s) if waited_s > self.cab_rules.waits_s.max(1.0) => {
                let words = "The cab waited for you and drove off.".to_owned();
                self.driver_says(peer, words, seconds);
                return None;
            }
            Leg::Waits(waited_s) => drive.leg = Leg::Waits(waited_s + dt),
            _ if aboard.is_empty() => return None,
            Leg::PullsOver { found } => {
                let leaves = |player: &Player| {
                    player
                        .bus
                        .is_some_and(|seat| seat.bus == drive.car && seat.leaving)
                };
                if !self.players.values().any(leaves) {
                    drive.leg = Leg::MovesOff(MOVES_OFF_AFTER_S);
                } else if !found {
                    let found = self.traffic.pull_over(drive.car);
                    drive.leg = Leg::PullsOver { found };
                }
            }
            Leg::MovesOff(left_s) if left_s > dt => drive.leg = Leg::MovesOff(left_s - dt),
            Leg::MovesOff(_) => {
                drive.leg = Leg::Drives { last: false };
                drive.looks_s = 0.0;
                drive.nearest_m = f64::INFINITY;
                drive.since_s = 0.0;
            }
            Leg::Drives { last } => {
                let Some(stop) = self.stop_at(drive.to) else {
                    // The friend they were on their way to has left.
                    self.driver_says(peer, NO_FARTHER.to_owned(), seconds);
                    return None;
                };
                let left_m = apart(car.place, stop.place).0;
                if left_m < drive.nearest_m - HEADWAY_M {
                    drive.nearest_m = left_m;
                    drive.since_s = 0.0;
                }
                drive.since_s += dt;
                if last && car.is_there {
                    log(&format!(
                        "a cab drove a player to {} for {}, and stands {left_m:.0} m from it",
                        stop.name,
                        ow_inventory::money_text(drive.cents)
                    ));
                    for rider in aboard {
                        let words = format!("{}. Have a good one.", stop.name);
                        self.driver_says(rider, words, seconds);
                        if let Some(seat) = self
                            .players
                            .get_mut(&rider)
                            .and_then(|player| player.bus.as_mut())
                        {
                            seat.leaving = true;
                        }
                    }
                    drive.leg = Leg::PullsOver { found: true };
                } else if drive.since_s > HEADWAY_WITHIN_S {
                    // No road it knows leads on from here.
                    log(&format!(
                        "a cab found no way on, {left_m:.0} m from {}",
                        stop.name
                    ));
                    self.be_there(drive);
                    return Some(Cab::There {
                        to: drive.to,
                        cents: drive.cents,
                        paid: true,
                    });
                } else if looks && !last {
                    let beside = left_m < NEARLY_THERE_M
                        && self
                            .traffic
                            .redirect_near(drive.car, stop.place, STOP_FROM_ROAD_M);
                    if beside {
                        drive.leg = Leg::Drives { last: true };
                    } else if self
                        .traffic
                        .errand_left_m(drive.car)
                        .is_none_or(|way_m| way_m < LOOKS_WITHIN_M || car.is_there)
                    {
                        self.traffic.head_towards(drive.car, stop.place.to_ecef());
                    }
                } else if looks && self.traffic.errand_left_m(drive.car).is_none() {
                    // It took a wrong turning.
                    drive.leg = Leg::Drives { last: false };
                }
            }
        }
        Some(Cab::OnTheRoad(drive))
    }

    /// Has the cab of a number stop where it can, if it is one.
    pub(super) fn stop_cab(&mut self, car: u64) {
        for player in self.players.values_mut() {
            if let Some(Cab::OnTheRoad(drive)) = &mut player.phone.cab
                && drive.car == car
            {
                drive.leg = Leg::PullsOver { found: false };
            }
        }
    }
}
