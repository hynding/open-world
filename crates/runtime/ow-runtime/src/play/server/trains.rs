//! The trains that run on landmarks, and the players riding them.
//!
//! Where a train is follows from the time (`ow_assembly::TrainRun`), so
//! the server only has to say who is on it. Whoever asks beside a train
//! that stands in the station gets on, and is let off there again, when
//! they ask then or when it is next in after they asked. Trains meet
//! nobody: they pass through people on the rails.

use super::PlayServer;
use crate::play::server::Player;
use crate::{PlacedLandmark, ServerContext};
use ow_assembly::{Bearing, Train, TrainRules, TrainRun};
use ow_character::{Character, Mode};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;

/// What the trains have done in a session, kept as a resource of the
/// server's world for checks and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TrainWatch {
    /// How many times someone has got on.
    pub got_on: u32,
    /// How many times someone has got off.
    pub got_off: u32,
    /// How many players are aboard now.
    pub aboard: usize,
}

/// A place on a train.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Berth {
    /// Which train.
    train: usize,
    /// Which of its cars, and which seat in it.
    car: usize,
    seat: usize,
    /// Whether the rider has asked to get off.
    leaving: bool,
}

/// One train being run.
struct Running {
    placed: PlacedLandmark,
    /// Which of the landmark's trains it is.
    index: usize,
    run: TrainRun,
    /// How far from the station it is, in metres.
    at_m: f32,
}

impl Running {
    fn train(&self) -> Option<&Train> {
        self.placed.model.trains.get(self.index)
    }

    /// Where a spot by a car is in the world, given in the car's own axes in
    /// metres.
    fn spot(&self, car: Bearing, at: Vec3) -> Transform {
        self.placed
            .place(car.at + car.rotation.rotate(at), car.rotation)
    }

    /// Each car, and where someone gets on it when the train stands in the
    /// station.
    fn doors(&self) -> impl Iterator<Item = (usize, DVec3)> {
        self.train().into_iter().flat_map(move |train| {
            train
                .cars_at(0.0)
                .enumerate()
                .map(move |(car, bearing)| (car, self.spot(bearing, train.door).translation))
        })
    }
}

/// The trains of a session.
pub(super) struct Trains {
    pub(super) rules: TrainRules,
    running: Vec<Running>,
    /// Whether there was power when they were last run.
    powered: bool,
    watch: TrainWatch,
}

impl Trains {
    pub(super) fn new(rules: TrainRules, landmarks: &[PlacedLandmark]) -> Self {
        Self {
            rules,
            running: landmarks
                .iter()
                .flat_map(|placed| {
                    let takes_people = |(index, train): (usize, &Train)| {
                        (!train.seats.is_empty()).then_some(index)
                    };
                    placed
                        .model
                        .trains
                        .iter()
                        .enumerate()
                        .filter_map(takes_people)
                        .map(|index| Running {
                            placed: placed.clone(),
                            index,
                            run: TrainRun::default(),
                            at_m: 0.0,
                        })
                })
                .collect(),
            powered: true,
            watch: TrainWatch::default(),
        }
    }

    /// The train whose cars someone at a place is beside when it stands in
    /// the station, with its cars in reach, the nearest first.
    fn in_reach(&self, here: DVec3) -> Option<(usize, Vec<usize>)> {
        if self.rules.enabled < 0.5 {
            return None;
        }
        self.running
            .iter()
            .enumerate()
            .find_map(|(index, running)| {
                let mut cars: Vec<(f64, usize)> = running
                    .doors()
                    .map(|(car, door)| (door.distance(here), car))
                    .filter(|(away_m, _)| *away_m <= self.rules.reach_m)
                    .collect();
                cars.sort_by(|a, b| a.0.total_cmp(&b.0));
                (!cars.is_empty()).then(|| (index, cars.into_iter().map(|(_, car)| car).collect()))
            })
    }
}

/// Whether a player is free to walk up to a train and get on.
fn may_board(player: &Player) -> bool {
    player.character.mode == Mode::OnFoot
        && player.character.is_alive()
        && player.world_known
        && player.driving.is_none()
        && player.riding.is_none()
        && player.air.is_none()
        && !player.is_carried()
        && !player.composure.is_down()
}

impl PlayServer {
    /// A free seat in one of these cars of a train, the first car first.
    fn free_berth(&self, train: usize, cars: &[usize]) -> Option<Berth> {
        let seats = self.trains.running.get(train)?.train()?.seats.len();
        cars.iter()
            .flat_map(|car| (0..seats).map(move |seat| (*car, seat)))
            .find(|(car, seat)| {
                !self
                    .players
                    .values()
                    .filter_map(|player| player.berth)
                    .any(|berth| (berth.train, berth.car, berth.seat) == (train, *car, *seat))
            })
            .map(|(car, seat)| Berth {
                train,
                car,
                seat,
                leaving: false,
            })
    }

    /// What a player beside a train or aboard one is told, at a moment in
    /// seconds of play.
    pub(super) fn train_prompt(&self, player: &Player, seconds: f64) -> Option<String> {
        if let Some(berth) = player.berth {
            let stands = self.trains.running.get(berth.train)?.run.stands();
            return Some(
                match (stands, berth.leaving) {
                    (true, _) => "Press E to get off",
                    (false, false) => "Press E to get off when the train is back",
                    (false, true) => "You get off when the train is back in the station",
                }
                .to_owned(),
            );
        }
        if !may_board(player) {
            return None;
        }
        let (index, cars) = self.trains.in_reach(player.place.to_ecef())?;
        let running = self.trains.running.get(index)?;
        let name = &running.placed.name;
        Some(if !running.run.stands() {
            let back_s = running.train()?.track.back_in_s(seconds).ceil();
            format!("The train is back in {back_s:.0} s")
        } else if !self.trains.powered {
            format!("The {name} has no power")
        } else if self.free_berth(index, &cars).is_none() {
            "This car is full".to_owned()
        } else {
            format!("Press E to ride the {name}")
        })
    }

    /// The use key aboard a train. Returns whether the player is on one.
    pub(super) fn leave_train(&mut self, peer: PeerId) -> bool {
        let berth = self
            .players
            .get_mut(&peer)
            .and_then(|player| player.berth.as_mut());
        match berth {
            Some(berth) => {
                berth.leaving = true;
                true
            }
            None => false,
        }
    }

    /// The use key beside a train. Returns whether it was for the train.
    pub(super) fn board_train(&mut self, peer: PeerId) -> bool {
        let Some(player) = self.players.get(&peer).filter(|player| may_board(player)) else {
            return false;
        };
        let Some((index, cars)) = self.trains.in_reach(player.place.to_ecef()) else {
            return false;
        };
        let open = self.trains.powered
            && self
                .trains
                .running
                .get(index)
                .is_some_and(|running| running.run.stands());
        let berth = self.free_berth(index, &cars).filter(|_| open);
        if let (Some(berth), Some(player)) = (berth, self.players.get_mut(&peer)) {
            player.berth = Some(berth);
            player.surf = None;
            self.trains.watch.got_on += 1;
        }
        true
    }

    /// One tick of the trains: runs them, carries whoever is aboard and
    /// lets off those who asked.
    pub(super) fn step_trains(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        if self.trains.running.is_empty() {
            return;
        }
        let seconds = context.clock.simulated_seconds();
        let powered = self.power.is_on();
        self.trains.powered = powered;
        for running in &mut self.trains.running {
            if let Some(train) = running.placed.model.trains.get(running.index) {
                running.at_m = running.run.step(&train.track, seconds, powered);
            }
        }
        for player in self.players.values_mut() {
            let Some(berth) = player.berth else {
                continue;
            };
            let aboard = self.trains.running.get(berth.train).and_then(|running| {
                let train = running.train()?;
                let car = train.cars_at(running.at_m).nth(berth.car)?;
                Some((running, train, car, *train.seats.get(berth.seat)?))
            });
            let Some((running, train, car, seat)) = aboard else {
                player.berth = None;
                continue;
            };
            let at = running.spot(car, seat);
            let frame = LocalFrame::at(Geodetic::from_ecef(at.translation));
            let ahead = frame.direction_to_local(at.rotation.rotate(-Vec3::Z).as_dvec3());
            let facing_rad = ahead.x.atan2(-ahead.z);
            if (berth.leaving && running.run.stands()) || !player.character.is_alive() {
                let off = running.spot(car, train.door).translation;
                let (health, stamina_s) = (player.character.health, player.character.stamina_s);
                player.character = Character::new(DVec3::ZERO, facing_rad, &self.character_rules);
                player.character.health = health;
                player.character.stamina_s = stamina_s;
                player.place = Geodetic::from_ecef(off);
                player.berth = None;
                self.trains.watch.got_off += 1;
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    &format!("a player got off the {}", running.placed.name),
                );
                continue;
            }
            let moved = at.translation - player.place.to_ecef();
            player.place = Geodetic::from_ecef(at.translation);
            player.climb_m_s = (moved.dot(frame.up) / dt.max(1e-6)) as f32;
            player.speed_m_s = if running.run.stands() {
                0.0
            } else {
                (moved.length() / dt.max(1e-6)) as f32
            };
            player.character.position = DVec3::new(0.0, player.place.height_m, 0.0);
            player.character.velocity = DVec3::ZERO;
            player.character.facing_rad = facing_rad;
            player.character.mode = Mode::OnFoot;
            player.above_m = (player.place.height_m - running.placed.foot.height_m) as f32;
            player.sprinting = false;
        }
        self.trains.watch.aboard = self
            .players
            .values()
            .filter(|player| player.berth.is_some())
            .count();
        context.world.insert_resource(self.trains.watch);
    }
}
