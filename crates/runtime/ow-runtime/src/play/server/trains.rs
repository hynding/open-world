//! The rides that run on landmarks, and the players on them: trains on
//! their tracks, carousels and drop towers.
//!
//! Where a ride is follows from the time (`ow_assembly::RideRun`), so the
//! server only has to say who is on it. Whoever asks beside a train in the
//! station, or a horse of a carousel that stands, gets on, and is let off
//! there again, when they ask then or when it next stands after they asked.
//! Trains meet nobody: they pass through people on the rails. The deck of a
//! carousel carries round whoever stands on it. Some seats are kept for
//! townspeople, whom every player's own computer puts there. A ride with
//! anything of its landmark broken comes in and stays shut.

use super::PlayServer;
use super::offered::{RIDE_DOOR_M, Sight};
use crate::play::server::Player;
use crate::{PlacedLandmark, ServerContext};
use ow_assembly::{Bearing, Ride, RideRun, TrainRules};
use ow_character::{Character, Mode};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Quat, Transform, Vec3, wrap_angle};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::StandIn;

/// What the rides have done in a session, kept as a resource of the server's world for checks and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TrainWatch {
    /// How many times someone has got on.
    pub got_on: u32,
    /// How many times someone has got off.
    pub got_off: u32,
    /// How many players are aboard now.
    pub aboard: usize,
}

/// A place on a ride.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Berth {
    /// Which ride.
    ride: usize,
    /// Which of its cars, and which seat in it.
    car: usize,
    seat: usize,
    /// Whether the rider has asked to get off.
    leaving: bool,
}

/// One ride being run.
struct Running {
    placed: PlacedLandmark,
    /// Which landmark it is on.
    landmark: usize,
    /// Which of the landmark's rides it is.
    index: usize,
    /// Whether something of its landmark is broken.
    broken: bool,
    run: RideRun,
    /// How far it has gone, as `Ride::gone` has it.
    gone: f32,
    /// How far the deck of a carousel turned in the last tick, in radians.
    turned_rad: f32,
}

impl Running {
    fn ride(&self) -> Option<&Ride> {
        self.placed.model.rides.get(self.index)
    }

    /// Where a spot by a car is in the world, given in the car's own axes in
    /// metres.
    fn spot(&self, car: Bearing, at: Vec3) -> Transform {
        self.placed
            .place(car.at + car.rotation.rotate(at), car.rotation)
    }

    /// Where on the ground a place by the landmark's axes is.
    fn there(&self, at: Vec3) -> DVec3 {
        self.placed.place(at, Quat::IDENTITY).translation
    }

    /// Each car, and where someone gets on it when the ride stands.
    fn doors(&self) -> impl Iterator<Item = (usize, DVec3)> {
        self.ride()
            .into_iter()
            .flat_map(|ride| ride.doors(0.0))
            .map(|(car, door)| (car, self.there(door)))
    }
}

/// The rides of a session.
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
                .enumerate()
                .flat_map(|(landmark, placed)| {
                    placed
                        .model
                        .rides
                        .iter()
                        .enumerate()
                        .filter(|(_, ride)| ride.takes_people())
                        .map(move |(index, _)| Running {
                            placed: placed.clone(),
                            landmark,
                            index,
                            broken: false,
                            run: RideRun::default(),
                            gone: 0.0,
                            turned_rad: 0.0,
                        })
                })
                .collect(),
            powered: true,
            watch: TrainWatch::default(),
        }
    }

    /// Where whoever sits in a berth gets off once the ride stands.
    pub(super) fn platform_of(&self, berth: Berth) -> Option<Geodetic> {
        let running = self.running.get(berth.ride)?;
        let (_, door) = running.doors().find(|(car, _)| *car == berth.car)?;
        Some(Geodetic::from_ecef(door))
    }

    /// Whether a place is on a carousel.
    pub(super) fn is_carousel(&self, berth: Berth) -> bool {
        matches!(
            self.running.get(berth.ride).and_then(Running::ride),
            Some(Ride::Carousel(_))
        )
    }

    /// How whoever has a place on a ride sits there.
    pub(super) fn pose(&self, berth: Berth) -> StandIn {
        let ride = self.running.get(berth.ride).and_then(Running::ride);
        if ride.is_some_and(|ride| ride.is_astride(berth.car)) {
            StandIn::Riding
        } else {
            StandIn::Sitting
        }
    }

    /// The ride whose cars someone at a place is beside when it stands, with
    /// its cars in reach, the nearest first.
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

/// How long after a ride has set off, and how long before it stands again, whoever is on it is
/// told that they can get off, in seconds.
const TOLD_AT_FIRST_S: f64 = 8.0;
const TOLD_AT_LAST_S: f64 = 12.0;

/// What a kind of ride is called in what players are told.
struct Words {
    /// What it is called, if not what its landmark is.
    name: Option<&'static str>,
    /// When it stops, and when it stands again.
    stops: &'static str,
    stands: &'static str,
    /// That it is back or stops, before the time that takes.
    comes: &'static str,
    /// That it sets off, before the time until then.
    leaves: &'static str,
    /// That there is no seat free.
    taken: &'static str,
}

impl Words {
    fn of(ride: &Ride) -> Self {
        match ride {
            Ride::Train(_) => Self {
                name: None,
                stops: "the train is back",
                stands: "the train is back in the station",
                comes: "The train is back",
                leaves: "The train leaves",
                taken: "This car is full",
            },
            Ride::Carousel(_) => Self {
                name: Some("carousel"),
                stops: "the carousel stops",
                stands: "the carousel stops",
                comes: "The carousel stops",
                leaves: "The carousel starts",
                taken: "Someone is riding this one",
            },
            Ride::Drop(_) => Self {
                name: Some("drop tower"),
                stops: "the seats are down",
                stands: "the seats are down",
                comes: "The seats are down",
                leaves: "The seats go up",
                taken: "The seats on this side are taken",
            },
        }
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

/// Takes someone who stands on the deck of a carousel round with it.
fn carry_round(rides: &[Running], player: &mut Player) {
    let turning = rides.iter().filter(|running| running.turned_rad > 0.0);
    for running in turning {
        let Some(Ride::Carousel(carousel)) = running.ride() else {
            continue;
        };
        if !may_board(player) {
            return;
        }
        let feet = running.placed.local(player.place.to_ecef());
        if !carousel.carries(feet) {
            continue;
        }
        let middle = carousel.shape().middle;
        let turn = Quat::from_rotation_y(running.turned_rad);
        let to = running.there(middle + turn.rotate(feet - middle));
        player.place = Geodetic {
            height_m: player.place.height_m,
            ..Geodetic::from_ecef(to)
        };
        player.character.facing_rad =
            wrap_angle(player.character.facing_rad - f64::from(running.turned_rad));
        return;
    }
}

impl PlayServer {
    /// A free seat in one of these cars of a ride, the first car first.
    fn free_berth(&self, ride: usize, cars: &[usize]) -> Option<Berth> {
        let machine = self.trains.running.get(ride)?.ride()?;
        cars.iter()
            .flat_map(|car| (0..machine.seats(*car).len()).map(move |seat| (*car, seat)))
            .filter(|(car, seat)| !machine.is_townspeoples(*car, *seat))
            .find(|(car, seat)| {
                !self
                    .players
                    .values()
                    .filter_map(|player| player.berth)
                    .any(|berth| (berth.ride, berth.car, berth.seat) == (ride, *car, *seat))
            })
            .map(|(car, seat)| Berth {
                ride,
                car,
                seat,
                leaving: false,
            })
    }

    /// What a player beside a train or aboard one is told, at a moment in
    /// seconds of play.
    pub(super) fn train_prompt(&self, player: &Player, seconds: f64) -> Option<String> {
        if let Some(berth) = player.berth {
            let running = self.trains.running.get(berth.ride)?;
            let ride = running.ride()?;
            let words = Words::of(ride);
            let back_s = ride.back_in_s(seconds);
            if running.run.stands() {
                let leaves_s = ride.leaves_in_s(seconds).ceil();
                let is_due = self.trains.powered && !running.broken && !berth.leaving;
                return Some(if is_due {
                    format!("{} in {leaves_s:.0} s. Press E to get off", words.leaves)
                } else {
                    "Press E to get off".to_owned()
                });
            }
            // Between those moments there is more to see than words.
            let is_told = ride.gone_for_s(seconds) < TOLD_AT_FIRST_S || back_s < TOLD_AT_LAST_S;
            if !is_told && !berth.leaving {
                return Some(String::new());
            }
            return Some(if berth.leaving {
                format!("You get off when {}", words.stands)
            } else {
                format!("Press E to get off when {}", words.stops)
            });
        }
        if !may_board(player) {
            return None;
        }
        let (index, cars) = self.trains.in_reach(player.place.to_ecef())?;
        let running = self.trains.running.get(index)?;
        let ride = running.ride()?;
        let words = Words::of(ride);
        let name = words.name.unwrap_or(&running.placed.name);
        Some(if running.broken {
            format!("The {name} is broken and shut")
        } else if !running.run.stands() {
            let back_s = ride.back_in_s(seconds).ceil();
            format!("{} in {back_s:.0} s", words.comes)
        } else if !self.trains.powered {
            format!("The {name} has no power")
        } else if self.free_berth(index, &cars).is_none() {
            words.taken.to_owned()
        } else {
            format!("Press E to ride the {name}")
        })
    }

    /// The door of the ride those words are about.
    pub(super) fn train_sight(&self, player: &Player) -> Option<Sight> {
        let here = player.place.to_ecef();
        let (index, _) = self.trains.in_reach(here)?;
        let doors = self.trains.running.get(index)?.doors();
        let away_m = |door: &DVec3| door.distance(here);
        let nearest = doors
            .map(|(_, door)| door)
            .min_by(|a, b| away_m(a).total_cmp(&away_m(b)))?;
        Some(Sight::spot(Geodetic::from_ecef(nearest), 0.0, RIDE_DOOR_M))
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
                .is_some_and(|running| running.run.stands() && !running.broken);
        let berth = self.free_berth(index, &cars).filter(|_| open);
        if let (Some(berth), Some(player)) = (berth, self.players.get_mut(&peer)) {
            player.berth = Some(berth);
            player.surf = None;
            self.trains.watch.got_on += 1;
        }
        true
    }

    /// One tick of the rides: runs them, carries whoever is aboard and
    /// lets off those who asked.
    pub(super) fn step_trains(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        if self.trains.running.is_empty() {
            return;
        }
        let seconds = context.clock.simulated_seconds();
        let grid = self.grid();
        let mut all_powered = true;
        for running in &mut self.trains.running {
            let powered = grid.is_on_at(running.placed.foot);
            all_powered &= powered;
            running.broken = self.landmarks.is_broken(running.landmark);
            if let Some(ride) = running.placed.model.rides.get(running.index) {
                let before = running.gone;
                running.gone = running.run.step(ride, seconds, powered && !running.broken);
                // Setting off again it has gone less than before.
                running.turned_rad = match ride {
                    Ride::Carousel(_) => (running.gone - before).max(0.0),
                    Ride::Train(_) | Ride::Drop(_) => 0.0,
                };
            }
        }
        self.trains.powered = all_powered;
        for player in self.players.values_mut() {
            let Some(berth) = player.berth else {
                carry_round(&self.trains.running, player);
                continue;
            };
            let aboard = self.trains.running.get(berth.ride).and_then(|running| {
                let ride = running.ride()?;
                let car = ride.car_at(berth.car, running.gone)?;
                Some((running, ride, car, *ride.seats(berth.car).get(berth.seat)?))
            });
            let Some((running, ride, car, seat)) = aboard else {
                player.berth = None;
                continue;
            };
            let at = running.spot(car, seat);
            let frame = LocalFrame::at(Geodetic::from_ecef(at.translation));
            let ahead = frame.direction_to_local(at.rotation.rotate(-Vec3::Z).as_dvec3());
            let facing_rad = ahead.x.atan2(-ahead.z);
            if (berth.leaving && running.run.stands()) || !player.character.is_alive() {
                let off = ride
                    .doors(running.gone)
                    .into_iter()
                    .find(|(car, _)| *car == berth.car)
                    .map_or(at.translation, |(_, door)| running.there(door));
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
                    &format!(
                        "a player got off the {}",
                        Words::of(ride).name.unwrap_or(&running.placed.name)
                    ),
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
