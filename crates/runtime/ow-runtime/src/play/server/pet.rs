//! Pets: dogs, cats, rabbits and parrots that belong to the players.
//!
//! A stray dog sits near where the session starts, and is the player's who walks up to it.
//! Others are won with a treat or adopted ([`keep`]). They follow their owner, sit when
//! they stand about, stay when told, ride in their car, wait at the water's edge and where
//! they fly or sail off, find them again when they are back on their feet, and cower when the
//! ground shakes. A dog runs after a ball its owner throws ([`ball`]). How each behaves is
//! `ow_wildlife::Pet`; this module keeps them on the ground, out of the water and in front of
//! the players.

mod ball;
mod inspected;
mod keep;
mod kept;

pub(super) use keep::AtPet;

use super::PlayServer;
use super::beast::{Downed, Hurt, beast_transform, in_its_way};
use super::offered::Sight;
use super::struck::Oncoming;
use crate::{ServerContext, spawn_replicated};
use ball::Thrown;
use ow_bodies::BodyPlan;
use ow_character::Mode;
use ow_entity::Entity;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_physics::{BodyId, PhysicsPort};
use ow_port_telemetry::Severity;
use ow_session::{Appearance, KeptPet, StandIn};
use ow_wildlife::{DogRules, Fetch, Habits, Pet, PetCoat, PetKind, PetMood, PetRules, PetSees};

/// Where the stray sits: metres ahead of the start and to its right.
/// Behind and to the left, clear of the car and the motorcycle.
const DOG_SITS_AT_M: (f64, f64) = (-4.0, -2.0);
/// How far a pet that sits leans back, in radians, and one on the wing that has sat down.
const SIT_PITCH_RAD: f64 = 0.45;
const PERCH_PITCH_RAD: f64 = 0.8;
/// How far a cowering pet's nose goes down, in radians.
const COWER_PITCH_RAD: f64 = -0.3;
/// Where a pet gets out of a car: metres to the car's left.
const OUT_OF_CAR_M: f64 = 2.6;
/// How far beside its owner it stands when they come back, in metres.
const BESIDE_OWNER_M: f64 = 1.2;
/// How much of its height its legs are, and how high its middle is, as shares of its height.
const LEGS_SHARE: f32 = 0.42;
const MIDDLE_SHARE: f64 = 0.65;
/// How near something solid its middle comes, in metres.
const KEEPS_OFF_M: f64 = 0.5;
/// Ground whose normal points up more than this is a slope to walk up, not
/// a wall.
const SLOPE_UP: f64 = 0.5;
/// How long a player is told what a pet did, in seconds.
const TOLD_FOR_S: f64 = 5.0;
/// How far apart the pets of one owner keep round them, in metres, and the turn from one to
/// the next, in radians.
const ROUND_OWNER_M: f64 = 1.1;
const NEXT_RAD: f64 = 2.399_963;
/// How far to the right of its owner a dog brings what they threw, as a share of how near them it
/// likes to be: straight before them they would hide it. It stops half of that short, which must
/// still be near enough to hand it over.
const BRINGS_ASIDE: f64 = 0.45;
/// Where the pets of somebody who walks make for: how far to the right of them and how far
/// ahead, in metres. They stop short of it, so that they go beside their owner, who sees them.
const PLACES_M: [(f64, f64); 6] = [
    (1.2, 2.4),
    (-1.2, 2.4),
    (2.0, 1.8),
    (-2.0, 1.8),
    (0.6, 3.4),
    (-0.6, 3.4),
];
/// Faster than this somebody is under way, in metres per second.
const WALKS_M_S: f64 = 0.5;
/// How far behind its owner one that has found them comes into sight, in metres.
const FOUND_BEHIND_M: f64 = 14.0;
/// Where a shoulder is: how high over the feet and how far to the left, in metres.
const SHOULDER_M: (f64, f64) = (1.44, 0.21);
/// One higher over the ground than this is over what drives there, in metres.
const OVER_CARS_M: f64 = 1.8;

/// What the first dog is doing, kept as a resource of the server's world for
/// checks and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PetWatch {
    /// How many dogs there are.
    pub dogs: usize,
    /// Whether the dog has an owner.
    pub owned: bool,
    /// What it is doing, or `None` with no dog.
    pub mood: Option<PetMood>,
    /// Where it is, or `None` with no dog.
    pub place: Option<Geodetic>,
    /// How far it is from its owner over the ground, in metres; zero
    /// with no owner.
    pub from_owner_m: f64,
    /// The deepest water it has stood in, in metres.
    pub deepest_water_m: f64,
    /// How many times a vehicle has knocked it over.
    pub struck: u32,
    /// Whether it lies where a vehicle has knocked it.
    pub down: bool,
    /// How many ticks it has gone round something solid.
    pub rounded: u32,
    /// How many times it has brought back what its owner threw.
    pub fetched: u32,
}

/// Every pet there is, as [`PetWatch`] is of the first dog.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PetsWatch {
    /// Each of them, in the order they came.
    pub all: Vec<PetSeen>,
}

/// One pet of a [`PetsWatch`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PetSeen {
    /// What it is.
    pub kind: PetKind,
    /// What it is called.
    pub name: &'static str,
    /// Whether it has an owner in the world.
    pub owned: bool,
    /// What it is doing.
    pub mood: PetMood,
    /// Where it is.
    pub place: Geodetic,
    /// How high it is over that, in metres.
    pub aloft_m: f64,
    /// How far it is from its owner over the ground, in metres; zero with no owner.
    pub from_owner_m: f64,
    /// How well it knows its owner, 0 to 1.
    pub trust: f64,
}

/// One pet in the world.
struct PetUnit {
    /// Which it is among all there have been.
    id: u32,
    kind: PetKind,
    /// Which of the looks and of the names of its kind it has.
    coat: u8,
    name: u8,
    pet: Pet,
    owner: Option<PeerId>,
    /// The number its owner is known by again, 0 for the one whose world it is, or `None`
    /// for one who is not.
    whose: Option<u64>,
    /// Whether it was told to stay when its owner left.
    was_staying: bool,
    /// The ground it is on or over.
    place: Geodetic,
    entity: Entity,
    /// Whether it is drawn: not while it rides in a car.
    shown: bool,
    /// The mood last written to the log.
    told: PetMood,
    /// Set while it lies where a vehicle has knocked it, or gets up.
    down: Option<Downed>,
    /// Which way round something solid it is going: 1 or -1 along it, or 0
    /// with nothing in its way.
    round_by: f64,
    /// What it has been thrown.
    thrown: Option<Thrown>,
    /// When stroking it makes it trust its owner more again, in seconds of play.
    strokes_from_s: f64,
    /// The spot by its owner that it makes for, in metres east and north of them.
    /// `None` until they have gone anywhere together.
    beside_m: Option<(f64, f64)>,
}

/// The pets of a session.
pub(super) struct Pets {
    pub(super) dog_rules: DogRules,
    pub(super) rules: PetRules,
    units: Vec<PetUnit>,
    next_id: u32,
    /// The pets of a save, until the ground they were left on has come.
    kept: Vec<KeptPet>,
    /// Whether the stray has been dealt with: put out, or found to have
    /// nowhere to sit.
    placed: bool,
    deepest_water_m: f64,
    struck: u32,
    rounded: u32,
    fetched: u32,
}

/// The size of a look, in metres.
fn size_of(coat: PetCoat) -> Vec3 {
    let (wide, high, long) = coat.size_m;
    Vec3::new(wide as f32, high as f32, long as f32)
}

/// How a pet of a kind is drawn that has one of its looks.
fn figure_of(kind: PetKind, coat: u8) -> Appearance {
    let coat = kind.coat(coat);
    Appearance::Figure {
        kind: match kind {
            PetKind::Dog => StandIn::Dog,
            // A house cat is drawn as a small one of these.
            PetKind::Cat => StandIn::Bobcat,
            PetKind::Rabbit => StandIn::Rabbit,
            PetKind::Parrot => StandIn::Bird,
        },
        size: size_of(coat),
        color: coat.color,
        ground_drop: 0.0,
        dents: ow_session::Dents::NONE,
    }
}

/// Where a pet is drawn that is on or over the ground at a place. One that sits leans back,
/// and one that cowers has its nose down.
fn transform_of(kind: PetKind, pet: &Pet, place: Geodetic) -> Transform {
    let pitch_rad = match pet.mood {
        PetMood::Cowering => COWER_PITCH_RAD,
        // Upright on a shoulder or on the ground, and level on the wing.
        mood if kind.flies() && mood.is_resting() => PERCH_PITCH_RAD,
        mood if mood.is_resting() => SIT_PITCH_RAD,
        _ => 0.0,
    };
    let place = Geodetic {
        height_m: place.height_m + pet.aloft_m,
        ..place
    };
    beast_transform(place, pet.heading_rad, pitch_rad)
}

impl PetUnit {
    /// How it looks.
    fn coat(&self) -> PetCoat {
        self.kind.coat(self.coat)
    }

    /// Its size as it is drawn, in metres.
    fn size_m(&self) -> Vec3 {
        size_of(self.coat())
    }

    /// This pet as a client is shown it.
    pub(super) fn sight(&self) -> Option<Sight> {
        Some(Sight::Entity(self.entity))
    }

    /// How high its middle is over the ground, in metres.
    fn middle_m(&self) -> f64 {
        self.coat().size_m.1 * MIDDLE_SHARE + self.pet.aloft_m
    }

    /// What it is called.
    fn name(&self) -> &'static str {
        self.kind.name(self.name)
    }

    /// How it is drawn.
    fn figure(&self) -> Appearance {
        figure_of(self.kind, self.coat)
    }

    /// The parts of its body, to fall limb by limb.
    fn plan(&self) -> BodyPlan {
        let mass_kg = self.coat().mass_kg as f32;
        if self.kind.flies() {
            BodyPlan::bird(self.size_m(), mass_kg)
        } else {
            BodyPlan::four_legged(self.size_m(), LEGS_SHARE, mass_kg)
        }
    }

    /// Where it is drawn.
    fn transform(&self) -> Transform {
        transform_of(self.kind, &self.pet, self.place)
    }

    /// What it does about a wall in its way over a step of so many metres
    /// east and south: goes along it, keeping to the side it chose, or
    /// stands when it is in a corner. Gives the step it takes and whether
    /// it had to go round.
    fn round_walls(
        &mut self,
        step: DVec3,
        physics: &dyn PhysicsPort,
        ignore: Option<BodyId>,
    ) -> (DVec3, bool) {
        let frame = LocalFrame::at(self.place);
        let from = self.place.to_ecef() + frame.up * self.middle_m();
        let size = self.size_m();
        let length = step.length();
        let wall = |way: DVec3| {
            let hit = in_its_way(
                physics,
                from,
                frame.direction_to_world(way).as_vec3(),
                length + KEEPS_OFF_M,
                size,
                ignore,
            )?;
            let normal = frame.direction_to_local(hit.normal.as_dvec3());
            (normal.y < SLOPE_UP).then_some(DVec3::new(normal.x, 0.0, normal.z))
        };
        let way = step.normalize_or(DVec3::ZERO);
        let Some(normal) = wall(way) else {
            self.round_by = 0.0;
            return (step, false);
        };
        let along = DVec3::new(-normal.z, 0.0, normal.x).normalize_or(DVec3::X);
        if self.round_by == 0.0 {
            self.round_by = if along.dot(way) < 0.0 { -1.0 } else { 1.0 };
        }
        let along = along * self.round_by;
        if wall(along).is_some() {
            // A corner: the other way next time.
            self.round_by = -self.round_by;
            return (DVec3::ZERO, true);
        }
        self.pet.heading_rad = along.x.atan2(-along.z);
        (along * length, true)
    }
}

/// What the pets of a tick have in common.
struct Tick<'a> {
    dt: f64,
    seconds: f64,
    sea_m: f64,
    shaking_m_s: f64,
    vehicles: &'a [Oncoming],
    /// Whether one more body may fall limp.
    room: bool,
}

impl Pets {
    /// How many pets lie limp or are getting up from it.
    pub(super) fn limp_count(&self) -> usize {
        self.units
            .iter()
            .filter(|unit| unit.down.as_ref().is_some_and(Downed::is_limp))
            .count()
    }

    pub(super) fn new((dog_rules, rules): (DogRules, PetRules), kept: Vec<KeptPet>) -> Self {
        Self {
            dog_rules,
            rules,
            units: Vec::new(),
            next_id: 0,
            kept,
            placed: false,
            deepest_water_m: 0.0,
            struck: 0,
            rounded: 0,
            fetched: 0,
        }
    }

    /// Where the pets are that somebody could run into: not those in a car or on the wing.
    pub(super) fn at_large(&self) -> impl Iterator<Item = Geodetic> + '_ {
        self.units
            .iter()
            .filter(|unit| unit.pet.mood != PetMood::Riding && unit.pet.aloft_m < OVER_CARS_M)
            .filter(|unit| !(unit.kind.flies() && unit.pet.mood == PetMood::Sitting))
            .map(|unit| unit.place)
    }

    fn habits(&self, kind: PetKind) -> Habits {
        kind.habits(&self.dog_rules, &self.rules)
    }

    /// Puts a pet into the world at a place.
    fn put_out(
        &mut self,
        (kind, coat, name): (PetKind, u8, u8),
        pet: Pet,
        place: Geodetic,
        context: &mut ServerContext<'_>,
    ) -> &mut PetUnit {
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);
        let transform = transform_of(kind, &pet, place);
        let (entity, _) = spawn_replicated(context.world, transform, figure_of(kind, coat));
        let unit = PetUnit {
            id,
            kind,
            coat,
            name,
            pet,
            owner: None,
            whose: None,
            was_staying: false,
            place,
            entity,
            shown: true,
            told: pet.mood,
            down: None,
            round_by: 0.0,
            thrown: None,
            strokes_from_s: 0.0,
            beside_m: None,
        };
        let at = self.units.len();
        self.units.push(unit);
        &mut self.units[at]
    }

    fn watch(&self, from_owner_m: impl Fn(&PetUnit) -> f64) -> (PetWatch, PetsWatch) {
        let all = self
            .units
            .iter()
            .map(|unit| PetSeen {
                kind: unit.kind,
                name: unit.name(),
                owned: unit.owner.is_some(),
                mood: unit.pet.mood,
                place: unit.place,
                aloft_m: unit.pet.aloft_m,
                from_owner_m: from_owner_m(unit),
                trust: unit.pet.trust,
            })
            .collect();
        let mut dogs = self.units.iter().filter(|unit| unit.kind == PetKind::Dog);
        let first = dogs.next().map_or_else(PetWatch::default, |unit| PetWatch {
            dogs: 1 + dogs.count(),
            owned: unit.owner.is_some(),
            mood: Some(unit.pet.mood),
            place: Some(unit.place),
            from_owner_m: from_owner_m(unit),
            deepest_water_m: self.deepest_water_m,
            struck: self.struck,
            down: unit.down.is_some(),
            rounded: self.rounded,
            fetched: self.fetched,
        });
        (first, PetsWatch { all })
    }
}

impl PlayServer {
    /// Puts the stray dog out near the start, once the ground there has come.
    fn put_out_stray(&mut self, context: &mut ServerContext<'_>) {
        let start = self.config.start;
        let frame = LocalFrame::at(Geodetic::new(start.latitude_rad, start.longitude_rad, 0.0));
        let ahead = ow_character::heading_vector(self.config.heading_rad);
        let right = DVec3::new(-ahead.z, 0.0, ahead.x);
        let at =
            Geodetic::from_ecef(frame.to_world(ahead * DOG_SITS_AT_M.0 + right * DOG_SITS_AT_M.1));
        let Some(height) = self.ground.height_m(at.latitude_rad, at.longitude_rad) else {
            return;
        };
        self.pets.placed = true;
        // Not in the sea.
        if height > self.config.ocean.level_m() + 0.2 {
            let place = Geodetic::new(at.latitude_rad, at.longitude_rad, height);
            // Facing the start.
            let facing = self.config.heading_rad + std::f64::consts::FRAC_PI_2;
            let pet = Pet::stray(facing);
            self.pets.put_out((PetKind::Dog, 0, 0), pet, place, context);
        }
    }

    /// One tick of the pets.
    pub(super) fn step_pets(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        if self.world_spawned {
            self.put_out_kept_pets(context);
            if !self.pets.placed {
                if self.pets.dog_rules.present < 0.5 {
                    self.pets.placed = true;
                } else {
                    self.put_out_stray(context);
                }
            }
        }
        let vehicles = self.oncoming(context.ports.physics.as_ref());
        let tick = Tick {
            dt,
            seconds: context.clock.simulated_seconds(),
            sea_m: self.config.ocean.level_m(),
            shaking_m_s: self.quakes.shaking_m_s(),
            vehicles: &vehicles,
            room: self.may_go_limp(),
        };
        let mut units = std::mem::take(&mut self.pets.units);
        for index in 0..units.len() {
            // Which of its owner's pets it is, so that they do not all stand in one place.
            let (before, rest) = units.split_at_mut(index);
            let Some(unit) = rest.first_mut() else {
                continue;
            };
            let others = before
                .iter()
                .filter(|other| other.owner.is_some() && other.owner == unit.owner);
            let nth = others.clone().count();
            let perches = unit.kind.flies() && !others.clone().any(|other| other.kind.flies());
            self.step_pet(unit, (nth, perches), &tick, context);
        }
        self.pets.units = units;
        let from_owner_m = |unit: &PetUnit| {
            let owner = unit.owner.and_then(|owner| self.players.get(&owner));
            owner.map_or(0.0, |owner| {
                let to = LocalFrame::at(unit.place).to_local(owner.place.to_ecef());
                to.x.hypot(to.z)
            })
        };
        let (first, all) = self.pets.watch(from_owner_m);
        context.world.insert_resource(first);
        context.world.insert_resource(all);
    }

    /// One tick of one pet, the `nth` of its owner's, which `perches` on their shoulder when it
    /// can.
    fn step_pet(
        &mut self,
        unit: &mut PetUnit,
        (nth, perches): (usize, bool),
        tick: &Tick<'_>,
        context: &mut ServerContext<'_>,
    ) {
        self.look_for_owner(unit, context);
        let fetch = self.step_fetch(unit, context);
        let habits = self.pets.habits(unit.kind);
        let conflict = self.town.conflict;
        let (plan, color) = (unit.plan(), unit.coat().color);
        if let Some(down) = &mut unit.down {
            let mut hurt = Hurt {
                rules: self.ragdoll_rules,
                room: tick.room,
                sea_m: tick.sea_m,
                gravity_m_s2: self.gear.nature.gravity_m_s2,
                ground: &self.ground,
                physics: context.ports.physics.as_mut(),
                world: context.world,
            };
            let up = down.step(tick.dt, &plan, unit.entity, color, &conflict, &mut hurt);
            unit.place = down.place();
            if up {
                unit.down = None;
            }
            return;
        }
        let struck = tick
            .vehicles
            .iter()
            .filter(|_| self.wildlife.rules.harm >= 0.5 && unit.shown)
            .filter(|_| unit.pet.aloft_m <= 0.0)
            .find(|vehicle| vehicle.strikes(unit.place.to_ecef(), tick.dt * 2.0));
        if let Some(vehicle) = struck
            && let Some(down) = Downed::by(vehicle, unit.place, unit.pet.heading_rad, &conflict)
        {
            unit.down = Some(down);
            self.pets.struck += 1;
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!(
                    "a vehicle knocked the {} over; it will get up",
                    unit.kind.word()
                ),
            );
            let until = tick.seconds + TOLD_FOR_S;
            for peer in [vehicle.by, unit.owner].into_iter().flatten() {
                if let Some(player) = self.players.get_mut(&peer) {
                    let said = format!("{} was knocked over, and will get up.", unit.name());
                    player.said = Some((said, until));
                }
            }
            return;
        }

        let frame = LocalFrame::at(unit.place);
        let owner = unit.owner.and_then(|owner| self.players.get(&owner));
        if let Some(player) = owner.filter(|player| f64::from(player.speed_m_s) > WALKS_M_S) {
            // One who only turns round has them where they are.
            let (aside_m, ahead_m) = PLACES_M[nth % PLACES_M.len()];
            let (sin, cos) = player.character.facing_rad.sin_cos();
            unit.beside_m = Some((sin * ahead_m + cos * aside_m, cos * ahead_m - sin * aside_m));
        }
        if let Some(player) = owner.filter(|_| fetch == Some(Fetch::HasIt)) {
            let (sin, cos) = player.character.facing_rad.sin_cos();
            let aside_m = habits.heel_m * BRINGS_ASIDE;
            unit.beside_m = Some((cos * aside_m, -sin * aside_m));
        }
        let shoulder = |player: &super::Player| {
            let stands = perches
                && player.sits.is_none()
                && player.character.mode == Mode::OnFoot
                && !player.character.is_crouched()
                && !player.composure.is_down();
            stands.then_some(SHOULDER_M.0)
        };
        let sees = PetSees {
            owner: owner.map(|player| {
                let to = frame.to_local(player.place.to_ecef());
                let (east, north) = if shoulder(player).is_some() {
                    let left = player.character.facing_rad - std::f64::consts::FRAC_PI_2;
                    (left.sin() * SHOULDER_M.1, left.cos() * SHOULDER_M.1)
                } else if player.driving.is_some() {
                    (0.0, 0.0)
                } else {
                    unit.beside_m.unwrap_or_else(|| {
                        let away_m = if nth == 0 { 0.0 } else { ROUND_OWNER_M };
                        let bearing = nth as f64 * NEXT_RAD;
                        (bearing.sin() * away_m, bearing.cos() * away_m)
                    })
                };
                (to.x + east, -to.z + north)
            }),
            owner_m_s: owner.map_or(0.0, |player| f64::from(player.speed_m_s)),
            can_follow: owner.is_some_and(|player| {
                player.driving.is_none()
                    && player.air.is_none()
                    && (unit.kind.flies()
                        || (player.riding.is_none() && player.character.mode != Mode::Swimming))
            }),
            in_car: owner.is_some_and(|player| player.driving.is_some()),
            shaking_m_s: tick.shaking_m_s,
            fetch,
            shoulder_m: owner.and_then(shoulder),
        };
        let was = unit.pet.mood;
        let (east, north) = unit.pet.step(tick.dt, &sees, &habits);
        if east != 0.0 || north != 0.0 {
            let physics = context.ports.physics.as_ref();
            let its_owner = owner.and_then(|player| player.body);
            let step = DVec3::new(east, 0.0, -north);
            let (step, round) = if unit.pet.mood == PetMood::Sitting {
                (step, false)
            } else {
                unit.round_walls(step, physics, its_owner)
            };
            self.pets.rounded += u32::from(round);
            let mut next = Geodetic::from_ecef(frame.to_world(step));
            let wades_m = if unit.kind.flies() {
                f64::INFINITY
            } else {
                self.pets.dog_rules.wades_m
            };
            match self
                .ground
                .surface_m(next.latitude_rad, next.longitude_rad, unit.place.height_m)
            {
                Some(height) if height >= tick.sea_m - wades_m => {
                    if unit.kind.flies() {
                        next.height_m = height.max(tick.sea_m);
                    } else {
                        next.height_m = height;
                        self.pets.deepest_water_m =
                            self.pets.deepest_water_m.max(tick.sea_m - height);
                    }
                    unit.place = next;
                }
                _ => unit.pet.blocked(),
            }
        }
        if let Some(player) = owner.filter(|_| sees.shoulder_m.is_some())
            && unit.pet.mood == PetMood::Sitting
        {
            // On their shoulder, and looking where they do.
            unit.pet.heading_rad = player.character.facing_rad;
            unit.place.height_m = player.place.height_m;
        }
        if unit.pet.mood == PetMood::Riding {
            // It is wherever the car is.
            if let Some(car) = owner
                .and_then(|player| player.driving)
                .and_then(|index| self.cars.get(index))
            {
                unit.place = car.place;
            }
        } else if was == PetMood::Riding {
            // Out on the car's left, on the ground, one behind the other.
            if let Some(player) = owner {
                let facing = player.character.facing_rad;
                let side = facing - std::f64::consts::FRAC_PI_2;
                let back_m = nth as f64 * KEEPS_OFF_M;
                let out = LocalFrame::at(player.place).to_world(DVec3::new(
                    side.sin() * OUT_OF_CAR_M * 0.5 - facing.sin() * back_m,
                    0.0,
                    -side.cos() * OUT_OF_CAR_M * 0.5 + facing.cos() * back_m,
                ));
                unit.place = self.on_the_ground(out, player.place.height_m);
            }
        } else if unit.pet.finds_owner(&habits)
            && let Some(player) = owner
            && let Some(place) = self.behind(player, context.ports.physics.as_ref())
        {
            unit.pet.has_found();
            unit.place = place;
            let said = format!("{} has found you again.", unit.name());
            if let Some(player) = unit.owner.and_then(|owner| self.players.get_mut(&owner)) {
                player.said = Some((said, tick.seconds + TOLD_FOR_S));
            }
        }
        let shown = unit.pet.mood != PetMood::Riding;
        if shown != unit.shown {
            unit.shown = shown;
            if let Some(appearance) = context.world.get_mut::<Appearance>(unit.entity) {
                *appearance = if shown {
                    unit.figure()
                } else {
                    Appearance::Hidden
                };
            }
        }
        if let Some(transform) = context.world.get_mut::<Transform>(unit.entity) {
            *transform = unit.transform();
        }
        if unit.pet.mood != unit.told {
            unit.told = unit.pet.mood;
            if unit.owner.is_some() {
                let line = format!("the {} is now {}", unit.kind.word(), unit.told.words());
                context.ports.telemetry.log(Severity::Info, "play", &line);
            }
        }
    }

    /// A place in the world, down on whatever is under it about so high, in metres.
    fn on_the_ground(&self, at: DVec3, near_m: f64) -> Geodetic {
        let mut place = Geodetic::from_ecef(at);
        place.height_m = self
            .ground
            .surface_m(place.latitude_rad, place.longitude_rad, near_m)
            .unwrap_or(near_m);
        place
    }

    /// Where a pet comes into sight that has found a player: some way behind them, short of
    /// any wall there, and never in the sea.
    fn behind(&self, player: &super::Player, physics: &dyn PhysicsPort) -> Option<Geodetic> {
        let frame = LocalFrame::at(player.place);
        let back = ow_character::heading_vector(player.character.facing_rad) * -1.0;
        let wall = in_its_way(
            physics,
            player.place.to_ecef() + frame.up,
            frame.direction_to_world(back).as_vec3(),
            FOUND_BEHIND_M,
            Vec3::ONE,
            player.body,
        );
        let far_m = wall.map_or(FOUND_BEHIND_M, |hit| {
            (hit.distance_m - KEEPS_OFF_M).max(0.0)
        });
        let place = self.on_the_ground(frame.to_world(back * far_m), player.place.height_m);
        (place.height_m > self.config.ocean.level_m()).then_some(place)
    }
}
