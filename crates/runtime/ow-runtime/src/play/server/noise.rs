//! What is heard of what happens: knocks, crashes, horns, doors.
//!
//! Whatever makes a noise says so through [`Hearsay::make`] as it happens,
//! and what the physics says came together is added at the end of each tick,
//! with what can be told from how players and drivers stand now and stood
//! before. Every player within earshot is sent it. What goes on all the
//! time, such as an engine, is not said: clients see the car.

use super::PlayServer;
use super::craft::Air;
use super::heard_of;
use crate::ServerContext;
use ow_destruction::Material;
use ow_geo::Geodetic;
use ow_math::{DVec3, Vec3};
use ow_port_net::{Delivery, PeerId};
use ow_port_physics::{BodyId, ContactEvent};
use ow_sound::{MOST_NOISES, Noise, NoiseKind, Noises, level_at_db, voice_of};
use ow_time::SimClock;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// The softest knock that is said, in joules: a stone dropped from the hand.
const SOFTEST_J: f64 = 1.0;
/// Two noises alike that are nearer to each other than this, in metres, and
/// follow within this many seconds, are heard as one.
const AS_ONE_WITHIN_M: f64 = 2.5;
const AS_ONE_WITHIN_S: f64 = 0.12;
/// How quiet a noise is where nobody is told of it any more, in decibels: a
/// whisper across a room.
const NOT_HEARD_DB: f32 = 25.0;
/// The farthest a noise is told of, in metres.
const FARTHEST_M: f64 = 2_500.0;
/// How long a driver is held up by something standing in the lane before
/// they sound the horn, in seconds.
const HORN_AFTER_S: f64 = 2.0;
/// How long something takes to come to rest where it is put, in seconds.
pub(super) const LANDS_IN_S: f64 = 1.0;
/// A winch that goes on is said anew after so many ticks: a little before the sound of it
/// ends, which is a second and a quarter long.
const WINCH_EVERY_TICKS: u64 = 60;
/// Crews that leave a station within so many seconds and metres of others were called by the
/// same tones.
const SAME_CALL_S: f64 = 30.0;
const SAME_STATION_M: f64 = 120.0;
/// How many ticks it takes until somebody who is rung up answers: as long as the sound of it is.
const TAKEN_UP_TICKS: u64 = 126;
/// How long a bus stands before its doors open, in ticks.
const DOORS_OPEN_TICKS: u64 = 48;
/// What was to be heard on a phone this near to one that is put away was to be heard on that one,
/// in metres.
const SAME_PHONE_M: f64 = 3.0;
/// Of this many drivers, one never sounds it.
const PATIENT_ONE_IN: u64 = 3;

/// Whether winches that turn are to be said in this tick.
pub(super) fn winches_sound(clock: &SimClock) -> bool {
    clock.tick().0.is_multiple_of(WINCH_EVERY_TICKS)
}

/// Whether something that has gone on for so many ticks is to be said once more.
pub(super) fn is_said_anew(ticks: u64) -> bool {
    ticks.is_multiple_of(WINCH_EVERY_TICKS)
}

/// What there is to hear of a car in traffic.
pub(super) struct HeardCar {
    pub(super) id: u64,
    pub(super) place: Geodetic,
    pub(super) is_bus: bool,
    /// Whether people get on and off it.
    pub(super) has_doors: bool,
    pub(super) at_stop: bool,
    /// How long its driver has been held up, in seconds.
    pub(super) held_s: f64,
}

/// How a player stood at the last tick, as far as it is heard.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct Stood {
    /// What somebody last said to them, and whether it was a question.
    told: Option<String>,
    /// The bus or tram they ride, and where that stops next.
    rides: Option<(u64, Option<String>)>,
    /// Who speaks with them on the phone.
    on_call: Option<u64>,
    in_car: bool,
    under_canopy: bool,
    on_line: bool,
    is_down: bool,
    splashes: u32,
}

/// What has been heard in a session, kept as a resource of the server's
/// world for checks and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct NoiseWatch {
    /// How many noises of each kind there have been.
    pub made: BTreeMap<NoiseKind, u32>,
    /// How many times a player was told of one.
    pub told: u64,
}

/// The noises of this tick, and what the next is compared with.
#[derive(Default)]
pub(super) struct Hearsay {
    now: Vec<Noise>,
    /// What was made of late and when, in seconds of play.
    late: VecDeque<(f64, Noise)>,
    players: BTreeMap<PeerId, Stood>,
    /// The people who were on the ground.
    fallen: BTreeSet<u64>,
    /// The drivers who were held up long enough to sound the horn.
    held: BTreeSet<u64>,
    /// When each loose thing first touched anything, in seconds of play.
    landed: BTreeMap<BodyId, f64>,
    /// The buses that stood at a stop.
    standing: BTreeSet<u64>,
    /// What goes on by itself for a while, and when each is said next.
    going_on: Vec<GoingOn>,
    /// Where and when the tones of fire stations sounded of late, in seconds of play.
    toned: Vec<(DVec3, f64)>,
    watch: NoiseWatch,
}

/// Something that is said once a second for a while.
struct GoingOn {
    kind: NoiseKind,
    at: DVec3,
    /// What is said with it: see [`Noise::energy_j`].
    energy_j: f64,
    /// How many ticks it is until it is said, and how often it still is.
    in_ticks: u64,
    left: u32,
}

impl Hearsay {
    /// Something is heard at a place in Earth-centred metres from `after_s` whole seconds on,
    /// and for `for_s` of them.
    pub(super) fn goes_on(&mut self, kind: NoiseKind, at: DVec3, after_s: u32, for_s: u32) {
        self.going_on.push(GoingOn {
            kind,
            at,
            energy_j: 0.0,
            in_ticks: u64::from(after_s) * WINCH_EVERY_TICKS,
            left: for_s,
        });
    }

    /// Something is heard once, so many ticks from now: see [`Self::make`].
    pub(super) fn make_later(&mut self, noise: Noise, in_ticks: u64) {
        self.going_on.push(GoingOn {
            kind: noise.kind,
            at: noise.at,
            energy_j: f64::from(noise.energy_j),
            in_ticks,
            left: 1,
        });
    }

    /// One tick of what goes on by itself.
    fn go_on(&mut self) {
        let mut going_on = std::mem::take(&mut self.going_on);
        for one in &mut going_on {
            if one.in_ticks > 0 {
                one.in_ticks -= 1;
            } else if one.left > 0 {
                one.left -= 1;
                one.in_ticks = WINCH_EVERY_TICKS - 1;
                self.make(one.kind, one.at, one.energy_j);
            }
        }
        going_on.retain(|one| one.left > 0);
        self.going_on = going_on;
    }

    /// Something was heard at a place in Earth-centred metres, done with
    /// some energy in joules where that matters.
    pub(super) fn make(&mut self, kind: NoiseKind, at: DVec3, energy_j: f64) {
        let noise = Noise {
            kind,
            at,
            energy_j: energy_j as f32,
        };
        let alike = self
            .now
            .iter_mut()
            .find(|other| other.kind == kind && other.at.distance(at) < AS_ONE_WITHIN_M);
        match alike {
            Some(other) if other.energy_j < noise.energy_j => *other = noise,
            Some(_) => {}
            None => self.now.push(noise),
        }
    }

    /// Takes the noises of this tick, without those that go with one made a
    /// moment ago.
    fn take(&mut self, seconds: f64) -> Vec<Noise> {
        while self
            .late
            .front()
            .is_some_and(|(at_s, _)| seconds - at_s > AS_ONE_WITHIN_S)
        {
            self.late.pop_front();
        }
        let mut noises = std::mem::take(&mut self.now);
        noises.retain(|noise| {
            !self.late.iter().any(|(_, late)| {
                late.kind == noise.kind
                    && late.at.distance(noise.at) < AS_ONE_WITHIN_M
                    && late.energy_j * 2.0 >= noise.energy_j
            })
        });
        for noise in &noises {
            self.late.push_back((seconds, *noise));
            *self.watch.made.entry(noise.kind).or_default() += 1;
        }
        noises
    }
}

/// What someone standing at `ear` would hear of some noises, the loudest
/// first.
fn within_earshot(noises: &[Noise], ear: DVec3) -> Vec<Noise> {
    let mut heard: Vec<(f32, Noise)> = noises
        .iter()
        .filter_map(|noise| {
            let away_m = noise.at.distance(ear);
            let level_db = level_at_db(noise.level_db(), away_m as f32);
            (away_m < FARTHEST_M && level_db > NOT_HEARD_DB).then_some((level_db, *noise))
        })
        .collect();
    heard.sort_by(|a, b| b.0.total_cmp(&a.0));
    heard.truncate(MOST_NOISES);
    heard.into_iter().map(|(_, noise)| noise).collect()
}

impl PlayServer {
    /// Adds what came together and what changed since the last tick, and
    /// tells every player what they are near enough to hear.
    pub(super) fn step_noise(&mut self, context: &mut ServerContext<'_>) {
        self.hear_contacts(context);
        self.hear_players();
        self.hear_drivers();
        self.hear_stations(context.clock.simulated_seconds());
        self.hear_work_on_cars(context);
        self.noise.go_on();
        let fallen: BTreeMap<u64, Geodetic> = self.town.fallen().collect();
        for (id, place) in &fallen {
            if !self.noise.fallen.contains(id) {
                self.noise.make(NoiseKind::Oof, place.to_ecef(), 0.0);
            }
        }
        self.noise.fallen = fallen.into_keys().collect();

        let noises = self.noise.take(context.clock.simulated_seconds());
        if noises.is_empty() {
            return;
        }
        for (peer, player) in &self.players {
            let heard = within_earshot(&noises, player.place.to_ecef());
            if heard.is_empty() {
                continue;
            }
            self.noise.watch.told += heard.len() as u64;
            // A noise that is lost on the way is not worth hearing late.
            let message = Noises { noises: heard }.encode();
            let _ = context.ports.net.send(*peer, Delivery::Unreliable, message);
        }
        context.world.insert_resource(self.noise.watch.clone());
    }

    /// What the physics says came together.
    fn hear_contacts(&mut self, context: &mut ServerContext<'_>) {
        let physics = &mut *context.ports.physics;
        let contacts = physics.drain_contacts();
        let now_s = context.clock.simulated_seconds();
        // At the start everything drops into its place.
        if contacts.is_empty() || now_s < LANDS_IN_S {
            return;
        }
        let mut made_of: BTreeMap<BodyId, Material> = self.damage.bodies().collect();
        let large: BTreeMap<BodyId, NoiseKind> = self.damage.large_bodies().collect();
        made_of.extend(self.slides.bodies());
        made_of.extend(self.props.iter().map(|prop| (prop.body, Material::Wood)));
        // A crate drops the last hand's breadth when it is put into the
        // world, and nobody is told of that.
        let before = std::mem::take(&mut self.noise.landed);
        let props = self.props.iter().map(|prop| prop.body);
        let landed: BTreeMap<BodyId, f64> = props
            .filter_map(|body| {
                let touches =
                    |contact: &ContactEvent| [contact.first, contact.second].contains(&body);
                let since_s = before.get(&body).copied();
                Some((
                    body,
                    since_s.or(contacts.iter().any(touches).then_some(now_s))?,
                ))
            })
            .collect();
        let only_lands = |body: BodyId| {
            landed
                .get(&body)
                .is_some_and(|since_s| now_s - since_s < LANDS_IN_S)
        };
        made_of.extend(self.cars.iter().map(|unit| (unit.body, Material::Steel)));
        made_of.extend(self.traffic.bodies().map(|body| (body, Material::Steel)));
        made_of.extend(self.trams.bodies().map(|body| (body, Material::Steel)));
        made_of.extend(self.railway.bodies().map(|body| (body, Material::Steel)));
        let people = self.players.values().filter_map(|player| player.body);
        made_of.extend(people.map(|body| (body, Material::Fabric)));
        for contact in &contacts {
            if only_lands(contact.first) || only_lands(contact.second) {
                continue;
            }
            // What moves, and how heavy it is. The ground and what is built on
            // it stand still.
            let moving = [contact.first, contact.second].map(|body| {
                let state = physics.body_state(body).ok()?;
                let moves =
                    state.linear_velocity != Vec3::ZERO || state.angular_velocity != Vec3::ZERO;
                let mass_kg = physics.body_mass(body).map_or(0.0, |mass| mass.mass_kg);
                (moves && mass_kg > 0.0 && mass_kg.is_finite())
                    .then_some((body, f64::from(mass_kg)))
            });
            let Some((lighter, mass_kg)) = moving
                .into_iter()
                .flatten()
                .min_by(|a, b| a.1.total_cmp(&b.1))
            else {
                continue;
            };
            let impulse_ns = f64::from(contact.impulse_ns);
            let energy_j = impulse_ns * impulse_ns / (2.0 * mass_kg);
            if energy_j.is_nan() || energy_j < SOFTEST_J {
                continue;
            }
            let Ok(state) = physics.body_state(lighter) else {
                continue;
            };
            let [first, second] = [0, 1].map(|side| {
                let body = [contact.first, contact.second][side];
                let otherwise = if moving[side].is_some() {
                    // A limb of someone, or an animal.
                    Material::Fabric
                } else {
                    // The ground, or what is built on it.
                    Material::Concrete
                };
                made_of.get(&body).copied().unwrap_or(otherwise)
            });
            // What is large has a sound of its own once it is struck or comes down hard.
            let of_large = [contact.first, contact.second]
                .into_iter()
                .filter_map(|body| large.get(&body).copied())
                .find(|kind| energy_j >= heard_of::goes_over_from_j(*kind));
            self.noise.make(
                of_large.unwrap_or(NoiseKind::Struck(first, second)),
                state.transform.translation,
                energy_j,
            );
        }
        self.noise.landed = landed;
    }

    /// What can be told from how the players stand now and stood before.
    fn hear_players(&mut self) {
        let mut stand = BTreeMap::new();
        for (peer, player) in &self.players {
            let told = (self.town.told(&player.panel)).or_else(|| self.told_in_job(player));
            let rides = player.bus.filter(|seat| seat.drives.is_none());
            let now = Stood {
                told: told.map(|(_, said)| said.to_owned()),
                rides: rides.map(|seat| (seat.bus, self.goes_of(seat.bus).next)),
                on_call: self.on_call(player),
                in_car: player.driving.is_some(),
                under_canopy: matches!(player.air, Some(Air::Parachute(_))),
                on_line: matches!(player.air, Some(Air::Swinging { .. })),
                is_down: player.composure.is_down(),
                splashes: player.splashes,
            };
            let before = self.noise.players.get(peer).cloned();
            stand.insert(*peer, now.clone());
            // Someone who has only just come has done nothing yet.
            let Some(before) = before else {
                continue;
            };
            let at = player.place.to_ecef();
            if let Some((by, said)) = told.filter(|_| now.told != before.told) {
                let is_question = said.trim_end().ends_with('?');
                match now.on_call {
                    None => {
                        let kind = if is_question {
                            NoiseKind::Asks
                        } else {
                            NoiseKind::Says
                        };
                        self.noise.make(kind, by.to_ecef(), 0.0);
                    }
                    Some(caller) => {
                        let kind = if is_question {
                            NoiseKind::PhoneAsks
                        } else {
                            NoiseKind::PhoneTalk
                        };
                        let energy_j = voice_of(caller);
                        let noise = Noise { kind, at, energy_j };
                        if before.on_call.is_none() && player.jobs.has_dialled() {
                            // It has to ring at the other end first.
                            self.noise.make(NoiseKind::PhoneDials, at, 0.0);
                            self.noise.make_later(noise, TAKEN_UP_TICKS);
                        } else {
                            self.noise.make(kind, at, f64::from(energy_j));
                        }
                    }
                }
            }
            if before.on_call.is_some() && now.on_call.is_none() {
                self.noise.going_on.retain(|one| {
                    !(matches!(one.kind, NoiseKind::PhoneTalk | NoiseKind::PhoneAsks)
                        && one.at.distance(at) < SAME_PHONE_M)
                });
                self.noise.make(NoiseKind::CallEnds, at, 0.0);
            }
            if let (Some((on, was)), Some((bus, next @ Some(_)))) = (&before.rides, &now.rides)
                && on == bus
                && was != next
            {
                self.noise.make(NoiseKind::NextStop, at, 0.0);
            }
            let car = player.driving.and_then(|index| self.cars.get(index));
            let is_electric = car.is_some_and(|unit| unit.electric);
            let kinds = [
                (now.in_car != before.in_car, NoiseKind::Door),
                (
                    now.in_car && !before.in_car && !is_electric,
                    NoiseKind::Starter,
                ),
                (now.under_canopy && !before.under_canopy, NoiseKind::Canopy),
                (now.on_line && !before.on_line, NoiseKind::Hook),
                (now.is_down && !before.is_down, NoiseKind::Oof),
                (now.splashes != before.splashes, NoiseKind::Splash),
            ];
            for (_, kind) in kinds.into_iter().filter(|(happened, _)| *happened) {
                self.noise.make(kind, at, 0.0);
            }
        }
        self.noise.players = stand;
    }

    /// The horns of drivers who are held up, the brakes of buses, and the doors of cars before a
    /// school.
    fn hear_drivers(&mut self) {
        let (mut held, mut standing) = (BTreeSet::new(), BTreeSet::new());
        for car in self.traffic.heard() {
            if car.held_s >= HORN_AFTER_S && !car.id.is_multiple_of(PATIENT_ONE_IN) {
                held.insert(car.id);
                if !self.noise.held.contains(&car.id) {
                    let kind = if car.is_bus {
                        NoiseKind::BusHorn
                    } else {
                        NoiseKind::Horn
                    };
                    self.noise.make(kind, car.place.to_ecef(), 0.0);
                }
            }
            let stood = self.noise.standing.contains(&car.id);
            if car.has_doors && car.at_stop != stood {
                let doors = Noise {
                    kind: NoiseKind::BusDoors,
                    at: car.place.to_ecef(),
                    energy_j: 0.0,
                };
                // They open once it stands, and close before it goes.
                let in_ticks = if car.at_stop { DOORS_OPEN_TICKS } else { 0 };
                self.noise.make_later(doors, in_ticks);
            }
            if car.at_stop {
                standing.insert(car.id);
                if !stood {
                    // Who stops before a school lets somebody out, and has no brakes that hiss.
                    let kind = if car.is_bus {
                        NoiseKind::AirBrake
                    } else {
                        NoiseKind::Door
                    };
                    self.noise.make(kind, car.place.to_ecef(), 0.0);
                }
            }
        }
        self.noise.held = held;
        self.noise.standing = standing;
    }

    /// The tones that call a crew out, once for all who leave a station together.
    fn hear_stations(&mut self, now_s: f64) {
        self.noise
            .toned
            .retain(|(_, at_s)| (0.0..SAME_CALL_S).contains(&(now_s - at_s)));
        for at in self.traffic.take_called_out() {
            let is_told = |(other, _): &(DVec3, f64)| other.distance(at) < SAME_STATION_M;
            if !self.noise.toned.iter().any(is_told) {
                self.noise.toned.push((at, now_s));
                self.noise.make(NoiseKind::StationTones, at, 0.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HERE: DVec3 = DVec3::new(-2_500_000.0, -4_600_000.0, 3_500_000.0);

    #[test]
    fn noises_alike_and_together_are_one() {
        let mut hearsay = Hearsay::default();
        let glass = NoiseKind::Broke(Material::Glass);
        hearsay.make(glass, HERE, 10.0);
        hearsay.make(glass, HERE + DVec3::X, 90.0);
        hearsay.make(glass, HERE + DVec3::X * 30.0, 10.0);
        hearsay.make(NoiseKind::Punch, HERE, 0.0);
        let first = hearsay.take(1.0);
        assert_eq!(first.len(), 3);
        assert_eq!(first[0].energy_j, 90.0, "the harder of the two");
        // What goes on with it a tick later is part of it, unless it is
        // much harder.
        hearsay.make(glass, HERE, 60.0);
        assert!(hearsay.take(1.02).is_empty());
        hearsay.make(glass, HERE, 900.0);
        assert_eq!(hearsay.take(1.04).len(), 1);
        hearsay.make(glass, HERE, 10.0);
        assert_eq!(hearsay.take(2.0).len(), 1);
        assert_eq!(hearsay.watch.made[&glass], 4);
    }

    #[test]
    fn a_crash_carries_and_a_knock_does_not() {
        let crash = Noise {
            kind: NoiseKind::Broke(Material::Steel),
            at: HERE,
            energy_j: 100_000.0,
        };
        let knock = Noise {
            kind: NoiseKind::Struck(Material::Wood, Material::Soil),
            at: HERE,
            energy_j: 2.0,
        };
        let from = |metres: f64| within_earshot(&[knock, crash], HERE + DVec3::X * metres);
        assert_eq!(from(5.0), [crash, knock], "the loudest first");
        assert_eq!(from(700.0), [crash]);
        assert!(from(5_000.0).is_empty());
        let many = vec![crash; MOST_NOISES + 20];
        assert_eq!(within_earshot(&many, HERE).len(), MOST_NOISES);
    }
}
