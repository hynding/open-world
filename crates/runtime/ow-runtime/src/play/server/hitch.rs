//! Trailers behind cars, cars on the fork of a tow truck, and cars on the bed of a carrier.
//!
//! A car with a ball that stands near the drawbar of a trailer takes it on, and a tow truck
//! one end of a car. A car carrier winches a whole car onto its bed. From then on [`ow_vehicles::draws`] holds the two together, tick by
//! tick, until somebody lets go of it, one of the two is gone, or they are torn apart.

use super::kerb::PlaceKey;
use super::offered::Sight;
use super::{CAR_REACH_M, CarUnit, EXIT_SPEED_M_S, PlayServer, Player, Prop};
use crate::ServerContext;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Quat, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_physics::{BodyId, PhysicsPort};
use ow_port_telemetry::Severity;
use ow_session::NetId;
use ow_sound::NoiseKind;
use ow_vehicles::{Aboard, CarControls, CarKind, CarRules, HitchRules, Hung, draws};

/// How long a player is told what came of it, in seconds.
const TOLD_FOR_S: f64 = 5.0;
/// Cars farther than this from a hitch are not measured, in metres.
const LOOKED_AT_WITHIN_M: f64 = 16.0;

/// The share of its mass that a car is drawn with at each of its four wheels on a bed: with
/// the whole of it the two would shake each other.
const DRAWN_ABOARD: f64 = 0.4;

/// Something loose that weighs less than this, in kilograms, does not jam under a car that
/// hangs behind another: it shoots out at its side, this fast in metres per second. It is
/// looked for this far around the car, in metres, when the car goes faster than this, in
/// metres per second.
const LIGHT_KG: f32 = 10.0;
const SHOOTS_OUT_M_S: f32 = 6.0;
const AROUND_M: f32 = 0.25;
const ROLLS_M_S: f32 = 0.5;
/// Two cars that are put out again with the ball and the eye this near over each other, in
/// metres, were hitched when they were written down.
const WAS_HITCHED_M: f64 = 0.35;

/// Two cars held together.
#[derive(Debug, Clone, Copy)]
struct Hold {
    ahead: NetId,
    behind: NetId,
    by_tail: bool,
    /// How far apart they were at first, in metres, and for how long they have been drawn
    /// together, in seconds.
    from_m: f64,
    for_s: f64,
    /// The cable by which a car is winched onto a bed.
    cable: Option<Cable>,
}

/// The cable of a car carrier, and the car at the end of it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Cable {
    /// How much of it is out, in metres.
    out_m: f64,
    /// How far each wheel was at first from where the cable wants it, in metres.
    from_m: [f64; 4],
    /// Whether the car is on its way down again.
    lets_down: bool,
}

/// Every pair that is held together.
#[derive(Default)]
pub(super) struct Hitches {
    pub(super) rules: HitchRules,
    held: Vec<Hold>,
    watch: HitchWatch,
}

impl Hitches {
    pub(super) fn new(rules: HitchRules) -> Self {
        Self {
            rules,
            ..Self::default()
        }
    }

    fn is_behind(&self, car: NetId) -> bool {
        self.held.iter().any(|hold| hold.behind == car)
    }

    fn is_ahead(&self, car: NetId) -> bool {
        self.held.iter().any(|hold| hold.ahead == car)
    }

    /// Whether a car is on the bed of another, or on its way there or back.
    fn is_aboard(&self, car: NetId) -> bool {
        let mut held = self.held.iter();
        held.any(|hold| hold.behind == car && hold.cable.is_some())
    }

    /// Whether a car is on its way down from a bed.
    fn comes_down(&self, car: NetId) -> bool {
        let down = |hold: &Hold| hold.cable.is_some_and(|cable| cable.lets_down);
        self.held
            .iter()
            .any(|hold| hold.behind == car && down(hold))
    }
}

/// What is hitched, kept as a resource of the server's world for checks and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct HitchWatch {
    /// Where the car ahead and what is behind it are, for each pair.
    pub pairs: Vec<[Geodetic; 2]>,
    /// How far the ball and the eye of each pair are apart, in metres.
    pub apart_m: Vec<f64>,
    /// How many times something was hitched.
    pub hitched: u32,
    /// How many times something was torn off its hitch.
    pub torn: u32,
}

/// Something that can be hung behind a car: one of the cars, one still at the kerb, or one
/// that has broken down at the roadside.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Behind {
    Car(usize),
    Kerb(PlaceKey),
    Roadside,
}

/// What somebody could do about a hitch.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Offer {
    /// Hang it behind a car, by its tail or not.
    Take(usize, Behind, bool),
    /// Let go of what hangs behind a car.
    LetGo(NetId, CarKind),
    /// Let a car roll off the bed it is on.
    LetDown(NetId),
    /// There is a trailer, and no car near enough to pull it.
    NoCar,
}

/// Where a point of a body is, and how fast it goes, in Earth-centred metres.
fn point_of(physics: &dyn PhysicsPort, body: BodyId, at_m: Vec3) -> Option<(DVec3, DVec3)> {
    let state = physics.body_state(body).ok()?;
    let arm = state.transform.rotation.rotate(at_m);
    let velocity = state.linear_velocity + state.angular_velocity.cross(arm);
    let at = state.transform.translation + arm.as_dvec3();
    (at.is_finite() && velocity.is_finite()).then(|| (at, velocity.as_dvec3()))
}

/// The cable between a carrier and a car, as much of it as is out where the two stand.
fn cable_of(
    physics: &dyn PhysicsPort,
    (carrier, car): (BodyId, BodyId),
    aboard: &Aboard,
) -> Option<Cable> {
    let truck = physics.body_state(carrier).ok()?.transform;
    let [first, ..] = aboard.wheels_m;
    let [stands, ..] = aboard.stands_m;
    let wheel = point_of(physics, car, first)?.0;
    let local = (truck.rotation.inverse()).rotate((wheel - truck.translation).as_vec3());
    let out_m = (local.z - stands.z).max(0.0);
    let mut from_m = [0.0; 4];
    for ((from, at_m), stands_m) in from_m.iter_mut().zip(aboard.wheels_m).zip(aboard.stands_m) {
        let (wheel, _) = point_of(physics, car, at_m)?;
        let (held, _) = point_of(physics, carrier, aboard.held_m(stands_m, out_m))?;
        *from = wheel.distance(held);
    }
    Some(Cable {
        out_m: out_m.into(),
        from_m,
        lets_down: false,
    })
}

/// Holds a car by its four wheels where its cable has it, `left` being the share of how far
/// they were off at first that they may still be off. Gives how far off the farthest of them
/// is, in metres, or nothing where it has been torn off.
fn hold_aboard(
    (physics, rules, dt): (&mut dyn PhysicsPort, &HitchRules, f64),
    gravity_m_s2: f64,
    (carrier, car): (&CarUnit, &CarUnit),
    aboard: &Aboard,
    cable: &Cable,
    left: f64,
) -> Option<f64> {
    let mut most_m: f64 = 0.0;
    let mut forces = Vec::with_capacity(aboard.wheels_m.len());
    let mass_kg = car.made.mass_kg;
    let up = LocalFrame::at(car.place).up;
    let weight = up * (mass_kg * gravity_m_s2 / aboard.wheels_m.len() as f64);
    let wheels = aboard.wheels_m.into_iter().zip(aboard.stands_m);
    for ((wheel_m, stands_m), from_m) in wheels.zip(cable.from_m) {
        let at_m = aboard.held_m(stands_m, cable.out_m as f32);
        let (held, held_m_s) = point_of(physics, carrier.body, at_m)?;
        let (wheel, wheel_m_s) = point_of(physics, car.body, wheel_m)?;
        let off = held - wheel;
        let apart_m = off.length();
        let off = off * ((apart_m - from_m * left).max(0.0) / apart_m.max(1e-6));
        if off.length() > rules.lets_go_m {
            return None;
        }
        most_m = most_m.max(apart_m);
        let drawn = draws(rules, off, held_m_s - wheel_m_s, mass_kg * DRAWN_ABOARD, dt);
        let (bears_m, share) = aboard.bears(at_m);
        let (bears, _) = point_of(physics, carrier.body, bears_m)?;
        forces.push(((drawn + weight).as_vec3(), wheel, bears, share));
    }
    for (force, wheel, bears, share) in forces {
        let _ = physics.apply_force_at_point(car.body, force, wheel);
        let _ = physics.apply_force_at_point(carrier.body, force * -share, bears);
    }
    Some(most_m)
}

/// Sends whatever light thing is under a car out at the nearer side of it, as a ball goes
/// when it is squeezed. The raised end of a hung car lets it in, and the low one would hold
/// it fast against the road.
fn clear_under(physics: &mut dyn PhysicsPort, unit: &CarUnit, props: &[Prop]) {
    let Ok(car) = physics.body_state(unit.body) else {
        return;
    };
    if car.linear_velocity.length() < ROLLS_M_S {
        return;
    }
    let half_wide = unit.made.width_m as f32 * 0.5 + AROUND_M;
    let half_long = unit.made.length_m as f32 * 0.5 + AROUND_M;
    let back = car.transform.rotation.inverse();
    for prop in props.iter().filter(|prop| prop.mass_kg < LIGHT_KG) {
        let Ok(thing) = physics.body_state(prop.body) else {
            continue;
        };
        let off = back.rotate((thing.transform.translation - car.transform.translation).as_vec3());
        if off.x.abs() < half_wide && off.z.abs() < half_long && off.y < 0.0 {
            let side = Vec3::new(if off.x < 0.0 { -1.0 } else { 1.0 }, 0.0, 0.0);
            let out = car.linear_velocity + car.transform.rotation.rotate(side) * SHOOTS_OUT_M_S;
            let _ = physics.set_body_velocity(prop.body, out, Vec3::ZERO);
        }
    }
}

/// Where a point of a car is by what is known of it without the physics.
fn point_at(place: Geodetic, heading_rad: f64, at_m: Vec3) -> DVec3 {
    let ahead = ow_character::heading_vector(heading_rad);
    let right = ow_character::heading_vector(heading_rad + std::f64::consts::FRAC_PI_2);
    let at_m = at_m.as_dvec3();
    let local = right * at_m.x + DVec3::new(0.0, at_m.y, 0.0) - ahead * at_m.z;
    LocalFrame::at(place).to_world(local)
}

impl PlayServer {
    /// Everything that could be hung behind something: its kind, where it is, the compass
    /// direction it faces in radians, and the rules it goes by.
    fn loose_behind(&self) -> impl Iterator<Item = (Behind, CarKind, Geodetic, f64, CarRules)> {
        let own = self
            .cars
            .iter()
            .enumerate()
            .filter(|(_, unit)| {
                !unit.gone
                    && unit.driver.is_none()
                    && !self.hitches.is_behind(unit.net_id)
                    && !self.hitches.is_ahead(unit.net_id)
            })
            .map(|(index, unit)| {
                let way = (unit.place, unit.heading_rad);
                (Behind::Car(index), unit.kind, way.0, way.1, unit.made)
            });
        let parked = self.kerb.standing().map(|(key, kind, place, heading_rad)| {
            let made = kind.rules(&self.car_rules);
            (Behind::Kerb(key), kind, place, heading_rad, made)
        });
        let broken = self.towable().map(|car| {
            let made = car.kind.rules(&self.car_rules);
            (Behind::Roadside, car.kind, car.place, car.heading_rad, made)
        });
        own.chain(parked).chain(broken)
    }

    /// How a car could take something behind it: by its tail or not, and how far apart the
    /// ball and the eye are over the ground, in metres. What is to go onto a bed stands on the
    /// road behind it, unless it `is_there` already.
    fn could_take(
        &self,
        ahead: &CarUnit,
        (kind, place, heading_rad, made): (CarKind, Geodetic, f64, &CarRules),
        is_there: bool,
    ) -> Option<(bool, f64)> {
        let rules = &self.hitches.rules;
        if ahead.place.to_ecef().distance(place.to_ecef()) > LOOKED_AT_WITHIN_M {
            return None;
        }
        [false, true]
            .into_iter()
            .filter_map(|by_tail| {
                let (one, other) = ((ahead.kind, &ahead.made), (kind, made));
                let hung = Hung::between(one, other, by_tail, rules)?;
                let cable_m = Aboard::between(one, other, by_tail)
                    .filter(|_| !is_there)
                    .map_or(0.0, |aboard| aboard.cable_m);
                let ball_m = hung.ball_m + Vec3::Z * cable_m;
                let ball = point_at(ahead.place, ahead.heading_rad, ball_m);
                let eye = point_at(place, heading_rad, hung.eye_m);
                let off =
                    LocalFrame::at(place).to_local(ball) - LocalFrame::at(place).to_local(eye);
                Some((by_tail, off.x.hypot(off.z)))
            })
            .filter(|(_, apart_m)| *apart_m <= rules.reach_m)
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// What whoever is at the wheel of a car could do about what is behind it.
    fn offer_from_seat(&self, index: usize) -> Option<Offer> {
        let ahead = self.cars.get(index).filter(|unit| !unit.gone)?;
        if self.hitches.rules.enabled < 0.5 || ahead.car.speed_m_s.abs() > EXIT_SPEED_M_S {
            return None;
        }
        if let Some(hold) = (self.hitches.held.iter()).find(|hold| hold.ahead == ahead.net_id) {
            let behind = self.cars.iter().find(|unit| unit.net_id == hold.behind)?;
            return self.release_of(behind);
        }
        self.loose_behind()
            .filter(|(behind, ..)| *behind != Behind::Car(index))
            .filter_map(|(behind, kind, place, heading_rad, made)| {
                let (by_tail, apart_m) =
                    self.could_take(ahead, (kind, place, heading_rad, &made), false)?;
                Some((Offer::Take(index, behind, by_tail), apart_m))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(offer, _)| offer)
    }

    /// How what hangs behind something, or stands on its bed, is let go of.
    fn release_of(&self, unit: &CarUnit) -> Option<Offer> {
        if !self.hitches.is_aboard(unit.net_id) {
            return Some(Offer::LetGo(unit.net_id, unit.kind));
        }
        let goes = self.hitches.comes_down(unit.net_id);
        (!goes).then_some(Offer::LetDown(unit.net_id))
    }

    /// What somebody on foot could do about the trailer, or the car on a fork, that is
    /// nearer to them than any car they could drive.
    fn offer_on_foot(&self, player: &Player) -> Option<Offer> {
        if player.driving.is_some() || player.riding.is_some() || !player.character.is_alive() {
            return None;
        }
        let here = player.place.to_ecef();
        let hung = self.cars.iter().filter(|unit| {
            !unit.gone && unit.driver.is_none() && self.hitches.is_behind(unit.net_id)
        });
        let hung = hung.map(|unit| (self.release_of(unit), unit.away_m(here)));
        let loose = self
            .loose_behind()
            .filter(|(_, _, place, ..)| place.to_ecef().distance(here) < LOOKED_AT_WITHIN_M)
            .map(|(behind, kind, place, heading_rad, made)| {
                let half_m = (made.length_m - made.width_m).max(0.0) * 0.5;
                let along = ow_character::heading_vector(heading_rad);
                let to = LocalFrame::at(place).to_local(here);
                let nearer = along * to.dot(along).clamp(-half_m, half_m);
                let away_m = (to - nearer).length();
                let offer = if kind != CarKind::Trailer {
                    // Any other car is there to be driven.
                    None
                } else {
                    let cars = self.cars.iter().enumerate().filter(|(_, unit)| {
                        !unit.gone
                            && !self.hitches.is_ahead(unit.net_id)
                            && unit.car.speed_m_s.abs() <= EXIT_SPEED_M_S
                    });
                    let nearest = cars
                        .filter_map(|(index, unit)| {
                            let of = (kind, place, heading_rad, &made);
                            let (by_tail, apart_m) = self.could_take(unit, of, false)?;
                            Some((index, by_tail, apart_m))
                        })
                        .min_by(|a, b| a.2.total_cmp(&b.2));
                    Some(nearest.map_or(Offer::NoCar, |(index, by_tail, _)| {
                        Offer::Take(index, behind, by_tail)
                    }))
                };
                (offer, away_m)
            });
        let nearest = hung
            .chain(loose)
            .chain(
                self.cars
                    .iter()
                    .filter(|unit| !unit.gone && self.hitches.is_ahead(unit.net_id))
                    .map(|unit| (None, unit.away_m(here))),
            )
            .min_by(|a, b| a.1.total_cmp(&b.1));
        nearest
            .filter(|(_, away_m)| *away_m <= CAR_REACH_M)
            .and_then(|(offer, _)| offer)
    }

    /// What to say to somebody at the wheel who can hitch or let go of something.
    pub(super) fn hitch_prompt_seated(&self, index: usize) -> Option<&'static str> {
        Some(match self.offer_from_seat(index)? {
            Offer::Take(_, behind, _) => match self.kind_of(behind)? {
                CarKind::Trailer => "Press 1 to hitch the trailer, E to get out",
                _ if self.has_a_bed(index) => "Press 1 to winch the car onto the bed, E to get out",
                _ => "Press 1 to lift the car, E to get out",
            },
            Offer::LetGo(_, CarKind::Trailer) => "Press 1 to unhitch the trailer, E to get out",
            Offer::LetGo(..) => "Press 1 to let the car down, E to get out",
            Offer::LetDown(_) => "Press 1 to let the car roll off the bed, E to get out",
            Offer::NoCar => return None,
        })
    }

    /// The same for somebody on foot.
    pub(super) fn hitch_prompt(&self, player: &Player) -> Option<&'static str> {
        Some(match self.offer_on_foot(player)? {
            Offer::Take(..) => "Press E to hitch the trailer",
            Offer::LetGo(_, CarKind::Trailer) => "Press E to unhitch the trailer",
            Offer::LetGo(..) => "Press E to let the car down",
            Offer::LetDown(_) => "Press E to let the car roll off the bed",
            Offer::NoCar => "Back a car up to this trailer to pull it",
        })
    }

    /// The trailer or the car those words are about.
    pub(super) fn hitch_sight(&self, player: &Player) -> Option<Sight> {
        match self.offer_on_foot(player)? {
            Offer::LetGo(net_id, _) | Offer::LetDown(net_id) => Some(Sight::Net(net_id)),
            Offer::Take(_, Behind::Car(index), _) => Some(Sight::Net(self.cars.get(index)?.net_id)),
            Offer::Take(..) | Offer::NoCar => None,
        }
    }

    /// Whether one of the cars has a bed for another.
    fn has_a_bed(&self, index: usize) -> bool {
        let carries = |unit: &CarUnit| unit.kind == CarKind::CarCarrier;
        self.cars.get(index).is_some_and(carries)
    }

    fn kind_of(&self, behind: Behind) -> Option<CarKind> {
        match behind {
            Behind::Car(index) => self.cars.get(index).map(|unit| unit.kind),
            Behind::Roadside => self.towable().map(|car| car.kind),
            Behind::Kerb(key) => {
                (self.kerb.standing()).find_map(|(at, kind, ..)| (at == key).then_some(kind))
            }
        }
    }

    /// Has somebody on foot hitch or unhitch what they stand by. Says whether there was
    /// anything of the kind.
    pub(super) fn use_hitch(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let Some(offer) = (self.players.get(&peer)).and_then(|player| self.offer_on_foot(player))
        else {
            return false;
        };
        self.take_up(peer, offer, context);
        true
    }

    /// Has whoever is at the wheel do so.
    pub(super) fn hitch_from_seat(&mut self, peer: PeerId, context: &mut ServerContext<'_>) {
        let driving = self.players.get(&peer).and_then(|player| player.driving);
        if let Some(offer) = driving.and_then(|index| self.offer_from_seat(index)) {
            self.take_up(peer, offer, context);
        }
    }

    fn take_up(&mut self, peer: PeerId, offer: Offer, context: &mut ServerContext<'_>) {
        let words = match offer {
            Offer::NoCar => return,
            Offer::LetGo(behind, kind) => {
                self.hitches.held.retain(|hold| hold.behind != behind);
                match kind {
                    CarKind::Trailer => "The trailer is unhitched.".to_owned(),
                    _ => "The car is down.".to_owned(),
                }
            }
            Offer::LetDown(behind) => {
                let mut held = self.hitches.held.iter_mut();
                let hold = held.find(|hold| hold.behind == behind);
                if let Some(cable) = hold.and_then(|hold| hold.cable.as_mut()) {
                    cable.lets_down = true;
                }
                "The car rolls off the bed.".to_owned()
            }
            Offer::Take(ahead, behind, by_tail) => {
                let is_somebody_elses = matches!(behind, Behind::Kerb(_));
                let index = match behind {
                    Behind::Car(index) => Some(index),
                    Behind::Kerb(key) => self.wake(key, context),
                    Behind::Roadside => self.lift_broken(peer, context),
                };
                let Some(index) = index.filter(|index| self.hang(ahead, *index, by_tail, context))
                else {
                    return;
                };
                let is_brought = behind == Behind::Roadside;
                let has_a_bed = self.has_a_bed(ahead);
                let kind = self.cars.get_mut(index).map(|unit| {
                    // It is kept from now on, as a car is that somebody has driven, unless
                    // its driver is along.
                    if !is_brought {
                        unit.used_s = Some(context.clock.simulated_seconds());
                    }
                    unit.kind
                });
                let law = if is_somebody_elses {
                    self.offend_if_seen(peer, ow_agents::Offence::TakeCar, context)
                } else {
                    ""
                };
                match kind {
                    Some(CarKind::Trailer) => format!("The trailer is hitched.{law}"),
                    _ if has_a_bed && is_brought => {
                        "The car goes up onto the bed. Its driver rides along with you.".to_owned()
                    }
                    _ if has_a_bed => format!("The car goes up onto the bed.{law}"),
                    _ if is_brought => {
                        "The car is on the hook. Its driver rides along with you.".to_owned()
                    }
                    _ => format!("The car is on the hook.{law}"),
                }
            }
        };
        context
            .ports
            .telemetry
            .log(Severity::Info, "play", &format!("a player: {words}"));
        let until = context.clock.simulated_seconds() + TOLD_FOR_S;
        if let Some(player) = self.players.get_mut(&peer) {
            player.said = Some((words, until));
            let at = player.place.to_ecef();
            self.noise.make(NoiseKind::Clank, at, 0.0);
        }
    }

    /// Hangs one car behind another. Says whether it could.
    fn hang(
        &mut self,
        ahead: usize,
        behind: usize,
        by_tail: bool,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let (Some(first), Some(second)) = (self.cars.get(ahead), self.cars.get(behind)) else {
            return false;
        };
        let rules = &self.hitches.rules;
        let (one, other) = ((first.kind, &first.made), (second.kind, &second.made));
        let physics = context.ports.physics.as_ref();
        let ends = Hung::between(one, other, by_tail, rules).and_then(|hung| {
            let (ball, _) = point_of(physics, first.body, hung.ball_m)?;
            let (eye, _) = point_of(physics, second.body, hung.eye_m)?;
            Some((ball, eye))
        });
        let Some((ball, eye)) = ends.filter(|_| ahead != behind) else {
            return false;
        };
        let cable = Aboard::between(one, other, by_tail)
            .and_then(|aboard| cable_of(physics, (first.body, second.body), &aboard));
        self.hitches.held.push(Hold {
            ahead: first.net_id,
            behind: second.net_id,
            by_tail,
            from_m: ball.distance(eye),
            for_s: 0.0,
            cable,
        });
        self.hitches.watch.hitched += 1;
        true
    }

    /// Hitches the cars that were just put out from a save, or from what was written down, to
    /// what they stand hitched to, and the other way round. The save says where each was and
    /// not that they were hitched: nobody leaves an eye over a ball by chance.
    pub(super) fn hitch_as_left(&mut self, stood: &[usize], context: &mut ServerContext<'_>) {
        if self.hitches.rules.enabled < 0.5 {
            return;
        }
        let mut pairs: Vec<(usize, usize, bool)> = Vec::new();
        for (ahead, first) in self.cars.iter().enumerate() {
            for (behind, second) in self.cars.iter().enumerate() {
                let is_new = stood.contains(&ahead) || stood.contains(&behind);
                let is_taken = [first, second].iter().any(|unit| {
                    let id = unit.net_id;
                    unit.gone || self.hitches.is_behind(id) || self.hitches.is_ahead(id)
                });
                if !is_new || is_taken || ahead == behind {
                    continue;
                }
                let of = (second.kind, second.place, second.heading_rad, &second.made);
                if let Some((by_tail, apart_m)) = self.could_take(first, of, true)
                    && apart_m <= WAS_HITCHED_M
                {
                    pairs.push((ahead, behind, by_tail));
                }
            }
        }
        for (ahead, behind, by_tail) in pairs {
            self.stand_aboard(ahead, behind, by_tail, context);
            self.hang(ahead, behind, by_tail, context);
        }
    }

    /// Stands a car that was on the bed of another there again.
    fn stand_aboard(
        &self,
        ahead: usize,
        behind: usize,
        by_tail: bool,
        context: &mut ServerContext<'_>,
    ) {
        let (Some(first), Some(second)) = (self.cars.get(ahead), self.cars.get(behind)) else {
            return;
        };
        let (one, other) = ((first.kind, &first.made), (second.kind, &second.made));
        let Some(aboard) = Aboard::between(one, other, by_tail) else {
            return;
        };
        let physics = context.ports.physics.as_mut();
        let Ok(truck) = physics.body_state(first.body).map(|state| state.transform) else {
            return;
        };
        let turn = if by_tail { std::f32::consts::PI } else { 0.0 };
        let turn = Quat::from_rotation_y(turn);
        let middle = |places: [Vec3; 4]| places.into_iter().fold(Vec3::ZERO, |a, b| a + b) * 0.25;
        let at_m = middle(aboard.stands_m) - turn.rotate(middle(aboard.wheels_m));
        let stands =
            Transform::from_translation(truck.translation + truck.rotation.rotate(at_m).as_dvec3())
                .with_rotation((truck.rotation * turn).normalize());
        let _ = physics.set_body_transform(second.body, stands);
        let _ = physics.set_body_velocity(second.body, Vec3::ZERO, Vec3::ZERO);
    }

    /// The carriers whose winch is turning.
    pub(super) fn winching(&self) -> Vec<BodyId> {
        let turns = |hold: &&Hold| (hold.cable).is_some_and(|it| it.lets_down || it.out_m > 0.0);
        let held = self.hitches.held.iter().filter(turns);
        let body_of = |hold: &Hold| {
            let mut cars = self.cars.iter().filter(|unit| !unit.gone);
            cars.find(|unit| unit.net_id == hold.ahead)
                .map(|unit| unit.body)
        };
        held.filter_map(body_of).collect()
    }

    /// Whether the car with a number hangs behind this one.
    pub(super) fn is_hitched_to(&self, ahead: &CarUnit, behind: NetId) -> bool {
        let mut held = self.hitches.held.iter();
        held.any(|hold| hold.ahead == ahead.net_id && hold.behind == behind)
    }

    /// Whether a car hangs behind another.
    pub(super) fn is_hitched_behind(&self, unit: &CarUnit) -> bool {
        self.hitches.is_behind(unit.net_id)
    }

    /// The cars that stand on the bed of another, or are on their way there or back. Their
    /// wheels are held, and do not run on anything.
    pub(super) fn cars_aboard(&self) -> Vec<BodyId> {
        let aboard =
            (self.cars.iter()).filter(|unit| !unit.gone && self.hitches.is_aboard(unit.net_id));
        aboard.map(|unit| unit.body).collect()
    }

    /// What the wheels of everything that hangs behind something do: they roll.
    pub(super) fn hitched_cars(&self) -> impl Iterator<Item = (BodyId, CarControls)> {
        self.cars
            .iter()
            .filter(|unit| !unit.gone && self.hitches.is_behind(unit.net_id))
            .map(|unit| (unit.body, CarControls::default()))
    }

    /// Draws everything that is hitched to what pulls it, before the physics steps.
    pub(super) fn step_hitches(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let gravity_m_s2 = self.nature().gravity_m_s2;
        let physics = context.ports.physics.as_mut();
        let Self {
            hitches,
            cars,
            props,
            noise,
            ..
        } = self;
        let Hitches { rules, held, watch } = hitches;
        let rules = *rules;
        let car_of = |id: NetId| cars.iter().find(|unit| !unit.gone && unit.net_id == id);
        watch.pairs.clear();
        watch.apart_m.clear();
        let mut torn = 0;
        held.retain_mut(|hold| {
            let (Some(first), Some(second)) = (car_of(hold.ahead), car_of(hold.behind)) else {
                return false;
            };
            let (one, other) = ((first.kind, &first.made), (second.kind, &second.made));
            if let (Some(aboard), Some(cable)) =
                (Aboard::between(one, other, hold.by_tail), &mut hold.cable)
            {
                hold.for_s += dt;
                let rate_m = rules.winches_m_s.max(0.0) * dt;
                let out_m = f64::from(aboard.cable_m);
                if cable.lets_down {
                    cable.out_m += rate_m;
                    if cable.out_m >= out_m {
                        return false;
                    }
                } else {
                    cable.out_m = (cable.out_m - rate_m).max(0.0);
                }
                let left = (1.0 - hold.for_s / rules.draws_s.max(dt)).clamp(0.0, 1.0);
                let held = hold_aboard(
                    (physics, &rules, dt),
                    gravity_m_s2,
                    (first, second),
                    &aboard,
                    cable,
                    left,
                );
                if let Some(apart_m) = held.filter(|_| rules.enabled >= 0.5) {
                    watch.pairs.push([first.place, second.place]);
                    watch.apart_m.push(apart_m);
                    return true;
                }
                torn += 1;
                noise.make(NoiseKind::Clank, second.place.to_ecef(), 0.0);
                return false;
            }
            let Some(hung) = Hung::between(one, other, hold.by_tail, &rules) else {
                return false;
            };
            let (Some((ball, ball_m_s)), Some((eye, eye_m_s))) = (
                point_of(physics, first.body, hung.ball_m),
                point_of(physics, second.body, hung.eye_m),
            ) else {
                return false;
            };
            hold.for_s += dt;
            // The line that draws them together grows shorter until there is none left.
            let left = (1.0 - hold.for_s / rules.draws_s.max(dt)).clamp(0.0, 1.0);
            let off = ball - eye;
            let apart_m = off.length();
            let off = if apart_m > 1e-6 {
                off * ((apart_m - hold.from_m * left).max(0.0) / apart_m)
            } else {
                DVec3::ZERO
            };
            if rules.enabled < 0.5 || off.length() > rules.lets_go_m {
                torn += 1;
                noise.make(NoiseKind::Clank, ball, 0.0);
                return false;
            }
            let mass_kg = second.made.mass_kg;
            let force = draws(&rules, off, ball_m_s - eye_m_s, mass_kg, dt).as_vec3();
            let _ = physics.apply_force_at_point(second.body, force, eye);
            let _ = physics.apply_force_at_point(first.body, -force, ball);
            clear_under(physics, second, props);
            watch.pairs.push([first.place, second.place]);
            watch.apart_m.push(apart_m);
            true
        });
        watch.torn += torn;
        if torn > 0 {
            context
                .ports
                .telemetry
                .log(Severity::Info, "play", "something was torn off its hitch");
        }
        context.world.insert_resource(self.hitches.watch.clone());
    }
}
