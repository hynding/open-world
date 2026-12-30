//! The pet dog.
//!
//! A stray sits near where the session starts. A player who walks up
//! and uses it has a dog: it follows them, sits when they stand about,
//! stays when told, rides in their car, waits at the water's edge and
//! where they fly or sail off, runs after a ball they throw and brings
//! it back, and cowers when the ground shakes. How
//! it behaves is `ow_wildlife::Dog`; this module keeps it on the
//! ground, out of the water and in front of the players.

use super::PlayServer;
use super::beast::{Downed, Hurt, beast_transform, in_its_way};
use crate::{ServerContext, spawn_replicated};
use ow_bodies::BodyPlan;
use ow_character::Mode;
use ow_entity::Entity;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_physics::{BodyId, PhysicsPort};
use ow_port_telemetry::Severity;
use ow_session::{Appearance, KeptDog, StandIn};
use ow_wildlife::{Dog, DogMood, DogRules, DogSees, Fetch};

/// What the dog is called.
const DOG_NAME: &str = "Biscuit";
/// Where the stray sits: metres ahead of the start and to its right.
/// Behind and to the left, clear of the car and the motorcycle.
const DOG_SITS_AT_M: (f64, f64) = (-4.0, -2.0);
/// The size the dog is drawn at: width, height and length, in metres.
const DOG_SIZE_M: Vec3 = Vec3::new(0.32, 0.62, 0.95);
/// The colour of its coat.
const DOG_COLOR: [f32; 4] = [0.62, 0.42, 0.2, 1.0];
/// How far a sitting dog leans back, in radians.
const SIT_PITCH_RAD: f64 = 0.45;
/// How far a cowering dog's nose goes down, in radians.
const COWER_PITCH_RAD: f64 = -0.3;
/// Where the dog gets out of a car: metres to the car's left.
const OUT_OF_CAR_M: f64 = 2.6;
/// How far beside its owner it stands when they come back, in metres.
const BESIDE_OWNER_M: f64 = 1.2;
/// How much of its height its legs are, and what it weighs, in kilograms.
const DOG_LEGS_SHARE: f32 = 0.42;
const DOG_KG: f32 = 22.0;
/// How high its middle is, in metres.
const DOG_MIDDLE_M: f64 = 0.4;
/// How near something solid its middle comes, in metres.
const DOG_KEEPS_M: f64 = 0.5;
/// Ground whose normal points up more than this is a slope to walk up, not
/// a wall.
const SLOPE_UP: f64 = 0.5;
/// How long a player is told what the dog did, in seconds.
const TOLD_FOR_S: f64 = 5.0;

/// What the catalogue calls what it runs after.
const FETCHES: &str = "tennis-ball";
/// How near it must be to take it up, in metres, and how much higher or lower it may lie.
const TAKES_WITHIN_M: (f64, f64) = (0.7, 1.0);
/// How long it goes on trying, in seconds.
const FETCHES_FOR_S: f64 = 30.0;
/// Where its mouth is: ahead of its middle and over the ground, in metres.
const MOUTH_M: (f64, f64) = (0.56, 0.5);

/// What the dog is doing, kept as a resource of the server's world for
/// checks and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PetWatch {
    /// How many dogs there are.
    pub dogs: usize,
    /// Whether the dog has an owner.
    pub owned: bool,
    /// What it is doing, or `None` with no dog.
    pub mood: Option<DogMood>,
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

/// What the dog has been thrown.
#[derive(Debug, Clone, Copy)]
struct Thrown {
    /// What it is drawn as, in the air, on the ground and in its mouth.
    entity: Entity,
    /// Whether it has it in its mouth.
    has_it: bool,
    /// Until when it goes on trying, in seconds of play.
    until_s: f64,
}

struct DogUnit {
    dog: Dog,
    owner: Option<PeerId>,
    /// The number its owner is known by again, 0 for the one whose world it is, or `None`
    /// for one who is not.
    whose: Option<u64>,
    /// Whether it was told to stay when its owner left.
    was_staying: bool,
    place: Geodetic,
    entity: Entity,
    /// Whether it is drawn: not while it rides in a car.
    shown: bool,
    /// The mood last written to the log.
    told: DogMood,
    /// Set while it lies where a vehicle has knocked it, or gets up.
    down: Option<Downed>,
    /// Which way round something solid it is going: 1 or -1 along it, or 0
    /// with nothing in its way.
    round_by: f64,
}

/// The pets of a session.
pub(super) struct Pets {
    pub(super) rules: DogRules,
    dog: Option<DogUnit>,
    /// The dog of a save, until the ground it was left on has come.
    kept: Option<KeptDog>,
    /// Whether the stray has been dealt with: put out, or found to have
    /// nowhere to sit.
    placed: bool,
    deepest_water_m: f64,
    struck: u32,
    rounded: u32,
    thrown: Option<Thrown>,
    fetched: u32,
}

fn dog_transform(place: Geodetic, dog: &Dog) -> Transform {
    let pitch = match dog.mood {
        DogMood::Cowering => COWER_PITCH_RAD,
        mood if mood.is_resting() => SIT_PITCH_RAD,
        _ => 0.0,
    };
    beast_transform(place, dog.heading_rad, pitch)
}

fn figure() -> Appearance {
    Appearance::Figure {
        kind: StandIn::Dog,
        size: DOG_SIZE_M,
        color: DOG_COLOR,
        ground_drop: 0.0,
        dents: ow_session::Dents::NONE,
    }
}

impl DogUnit {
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
        let from = self.place.to_ecef() + frame.up * DOG_MIDDLE_M;
        let length = step.length();
        let wall = |way: DVec3| {
            let hit = in_its_way(
                physics,
                from,
                frame.direction_to_world(way).as_vec3(),
                length + DOG_KEEPS_M,
                DOG_SIZE_M,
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
        self.dog.heading_rad = along.x.atan2(-along.z);
        (along * length, true)
    }
}

impl Pets {
    /// How many pets lie limp or are getting up from it.
    pub(super) fn limp_count(&self) -> usize {
        self.dog
            .iter()
            .filter(|unit| unit.down.as_ref().is_some_and(Downed::is_limp))
            .count()
    }

    pub(super) fn new(rules: DogRules, kept: Option<KeptDog>) -> Self {
        Self {
            rules,
            dog: None,
            kept: kept.filter(|_| rules.present >= 0.5),
            placed: false,
            deepest_water_m: 0.0,
            struck: 0,
            rounded: 0,
            thrown: None,
            fetched: 0,
        }
    }

    /// What was drawn as `was` has come down, and is drawn as `lies`, if it is there still.
    pub(super) fn goes_on_after(&mut self, was: Entity, lies: Option<Entity>) {
        if let Some(thrown) = self.thrown.filter(|thrown| thrown.entity == was) {
            self.thrown = lies.map(|entity| Thrown { entity, ..thrown });
        }
    }

    /// Where the dog is, unless it rides in a car.
    pub(super) fn at_large(&self) -> Option<Geodetic> {
        let unit = self.dog.as_ref()?;
        (unit.dog.mood != DogMood::Riding).then_some(unit.place)
    }

    fn watch(&self, owner: Option<Geodetic>) -> PetWatch {
        let Some(unit) = &self.dog else {
            return PetWatch::default();
        };
        PetWatch {
            dogs: 1,
            owned: unit.owner.is_some(),
            mood: Some(unit.dog.mood),
            place: Some(unit.place),
            from_owner_m: owner.map_or(0.0, |owner| {
                let to = LocalFrame::at(unit.place).to_local(owner.to_ecef());
                to.x.hypot(to.z)
            }),
            deepest_water_m: self.deepest_water_m,
            struck: self.struck,
            down: unit.down.is_some(),
            rounded: self.rounded,
            fetched: self.fetched,
        }
    }
}

impl PlayServer {
    /// What the use control would do with the dog, if it is in reach.
    pub(super) fn pet_prompt(
        &self,
        player_place: Geodetic,
        peer: Option<PeerId>,
    ) -> Option<String> {
        let unit = self.pets.dog.as_ref()?;
        let to = LocalFrame::at(unit.place).to_local(player_place.to_ecef());
        if to.x.hypot(to.z) > self.pets.rules.reach_m || to.y.abs() > 2.0 {
            return None;
        }
        match (unit.owner, unit.dog.mood) {
            (None, DogMood::Stray) => Some("Press E to make friends with the dog".to_owned()),
            (Some(owner), DogMood::Staying) if Some(owner) == peer => {
                Some(format!("Press E to call {DOG_NAME}"))
            }
            (Some(owner), DogMood::Following | DogMood::Sitting | DogMood::Waiting)
                if Some(owner) == peer =>
            {
                Some(format!("Press E to tell {DOG_NAME} to stay"))
            }
            _ => None,
        }
    }

    /// Acts on the use control for the dog. Returns true when it did
    /// something.
    pub(super) fn use_pet(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        let on_foot = player.driving.is_none()
            && player.riding.is_none()
            && player.air.is_none()
            && player.character.mode == Mode::OnFoot
            && player.character.is_alive();
        if !on_foot || self.pet_prompt(player.place, Some(peer)).is_none() {
            return false;
        }
        let whose = self.kept_under(peer, context);
        let Some(unit) = self.pets.dog.as_mut() else {
            return false;
        };
        let said = if unit.owner.is_none() {
            if !unit.dog.befriend() {
                return false;
            }
            unit.owner = Some(peer);
            unit.whose = whose;
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!("a player made friends with a dog, {DOG_NAME}"),
            );
            format!("The dog is yours. Its name is {DOG_NAME}.")
        } else {
            match unit.dog.speak_to() {
                Some(DogMood::Staying) => format!("{DOG_NAME} stays."),
                Some(_) => format!("{DOG_NAME} comes."),
                None => return false,
            }
        };
        let until = context.clock.simulated_seconds() + TOLD_FOR_S;
        if let Some(player) = self.players.get_mut(&peer) {
            player.said = Some((said, until));
        }
        true
    }

    /// A player has thrown an item by hand, which is drawn as `entity`: their dog runs after it
    /// if it is a ball, and the dog is with them.
    pub(super) fn dog_sees_thrown(&mut self, peer: PeerId, item: &str, entity: Entity, now: f64) {
        let is_with_them = self.pets.dog.as_ref().is_some_and(|unit| {
            unit.owner == Some(peer)
                && unit.down.is_none()
                && matches!(unit.dog.mood, DogMood::Following | DogMood::Sitting)
        });
        if is_with_them && item == FETCHES && self.pets.rules.fetches_m > 0.0 {
            self.pets.thrown = Some(Thrown {
                entity,
                has_it: false,
                until_s: now + FETCHES_FOR_S,
            });
        }
    }

    /// One tick of a game of fetch, before the dog moves: it takes up what it has got to, holds
    /// it and gives it to its owner. Returns what it does next about it.
    fn step_fetch(&mut self, context: &mut ServerContext<'_>) -> Option<Fetch> {
        let thrown = self.pets.thrown?;
        let now = context.clock.simulated_seconds();
        let rules = self.pets.rules;
        let unit = self.pets.dog.as_ref()?;
        let frame = LocalFrame::at(unit.place);
        let owner = unit.owner.and_then(|owner| {
            let at = frame.to_local(self.players.get(&owner)?.place.to_ecef());
            Some((owner, at.x.hypot(at.z)))
        });
        let plays = now < thrown.until_s
            && unit.down.is_none()
            && matches!(
                unit.dog.mood,
                DogMood::Following | DogMood::Sitting | DogMood::Fetching | DogMood::Bringing
            );
        let ahead = ow_character::heading_vector(unit.dog.heading_rad) * MOUTH_M.0;
        let mouth = frame.to_world(ahead + DVec3::Y * MOUTH_M.1);
        if !thrown.has_it {
            let found = self.equipment.thrown_at(thrown.entity);
            let Some((at, lies)) = found.filter(|_| plays && owner.is_some()) else {
                self.pets.thrown = None;
                return None;
            };
            let to = frame.to_local(at.to_ecef());
            let far_m = to.x.hypot(to.z);
            if far_m > rules.fetches_m {
                self.pets.thrown = None;
                return None;
            }
            if !lies || far_m > TAKES_WITHIN_M.0 || to.y.abs() > TAKES_WITHIN_M.1 {
                return Some(Fetch::After(to.x, -to.z));
            }
            if self.equipment.take_up(thrown.entity).is_none() {
                self.pets.thrown = None;
                return None;
            }
            self.pets.thrown = Some(Thrown {
                has_it: true,
                until_s: now + FETCHES_FOR_S,
                ..thrown
            });
            return Some(Fetch::HasIt);
        }
        let place = unit.place;
        if let Some((owner, away_m)) = owner.filter(|_| plays) {
            if away_m > rules.heel_m {
                if let Some(transform) = context.world.get_mut::<Transform>(thrown.entity) {
                    transform.translation = mouth;
                }
                return Some(Fetch::HasIt);
            }
            self.pets.thrown = None;
            self.pets.fetched += 1;
            let takes = self.players.get_mut(&owner).is_some_and(|player| {
                let taken = player.inventory.add(FETCHES, 1, &self.town.catalogue);
                let said = format!("{DOG_NAME} brings your ball back. Throw it again!");
                player.said = Some((said, now + TOLD_FOR_S));
                taken.is_ok()
            });
            let line = "the dog brought back what its owner threw";
            context.ports.telemetry.log(Severity::Info, "play", line);
            context.world.despawn(thrown.entity);
            if !takes {
                self.comes_down(FETCHES, place, now, context.world);
            }
            return None;
        }
        // It lets it fall where it is.
        self.pets.thrown = None;
        context.world.despawn(thrown.entity);
        self.comes_down(FETCHES, place, now, context.world);
        None
    }

    /// The player the dog has been waiting for, once they are in the world again, and where
    /// they are.
    fn whose_dog_waits(&self, context: &ServerContext<'_>) -> Option<(PeerId, Geodetic)> {
        let unit = self.pets.dog.as_ref()?;
        let whose = unit.whose.filter(|_| unit.owner.is_none())?;
        self.players
            .iter()
            .filter(|(_, player)| player.world_known)
            .find(|(peer, _)| self.kept_under(**peer, context) == Some(whose))
            .map(|(peer, player)| (*peer, player.place))
    }

    /// Puts the dog of a save where it was left, once the ground there has come.
    fn put_out_kept_dog(&mut self, kept: KeptDog, context: &mut ServerContext<'_>) {
        // One that follows its owner comes in with them, wherever that is.
        let owner = self
            .players
            .iter()
            .filter(|(_, player)| !kept.stays && player.world_known)
            .find(|(peer, _)| self.kept_under(**peer, context) == Some(kept.owner))
            .map(|(_, player)| player.place);
        let (latitude_rad, longitude_rad) = owner
            .map_or((kept.latitude_rad, kept.longitude_rad), |at| {
                (at.latitude_rad, at.longitude_rad)
            });
        let Some(height_m) = self.ground.height_m(latitude_rad, longitude_rad) else {
            return;
        };
        self.pets.placed = true;
        self.pets.kept = None;
        let place = Geodetic::new(latitude_rad, longitude_rad, height_m);
        let dog = Dog::staying(kept.heading_rad);
        let (entity, _) = spawn_replicated(context.world, dog_transform(place, &dog), figure());
        self.pets.dog = Some(DogUnit {
            dog,
            owner: None,
            whose: Some(kept.owner),
            was_staying: kept.stays,
            place,
            entity,
            shown: true,
            told: dog.mood,
            down: None,
            round_by: 0.0,
        });
    }

    /// The dog as it is kept, if it is somebody's who will be known again.
    pub(super) fn kept_dog(&self) -> Option<KeptDog> {
        if self.pets.kept.is_some() {
            return self.pets.kept;
        }
        let unit = self.pets.dog.as_ref()?;
        let owner = unit
            .whose
            .filter(|owner| *owner == 0 || self.is_lasting())?;
        Some(KeptDog {
            owner,
            latitude_rad: unit.place.latitude_rad,
            longitude_rad: unit.place.longitude_rad,
            heading_rad: unit.dog.heading_rad,
            stays: if unit.owner.is_some() {
                unit.dog.mood == DogMood::Staying
            } else {
                unit.was_staying
            },
        })
    }

    /// One tick of the dog.
    pub(super) fn step_pets(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let rules = self.pets.rules;
        let seconds = context.clock.simulated_seconds();
        let sea = self.config.ocean.level_m();
        if !self.pets.placed && self.world_spawned {
            if let Some(kept) = self.pets.kept {
                self.put_out_kept_dog(kept, context);
            } else if rules.present < 0.5 {
                self.pets.placed = true;
            } else {
                let start = self.config.start;
                let frame =
                    LocalFrame::at(Geodetic::new(start.latitude_rad, start.longitude_rad, 0.0));
                let ahead = ow_character::heading_vector(self.config.heading_rad);
                let right = DVec3::new(-ahead.z, 0.0, ahead.x);
                let at = Geodetic::from_ecef(
                    frame.to_world(ahead * DOG_SITS_AT_M.0 + right * DOG_SITS_AT_M.1),
                );
                if let Some(height) = self.ground.height_m(at.latitude_rad, at.longitude_rad) {
                    self.pets.placed = true;
                    // Not in the sea.
                    if height > sea + 0.2 {
                        let place = Geodetic::new(at.latitude_rad, at.longitude_rad, height);
                        // Facing the start.
                        let facing = self.config.heading_rad + std::f64::consts::FRAC_PI_2;
                        let dog = Dog::stray(facing);
                        let (entity, _) =
                            spawn_replicated(context.world, dog_transform(place, &dog), figure());
                        self.pets.dog = Some(DogUnit {
                            dog,
                            owner: None,
                            whose: None,
                            was_staying: false,
                            place,
                            entity,
                            shown: true,
                            told: DogMood::Stray,
                            down: None,
                            round_by: 0.0,
                        });
                    }
                }
            }
        }
        let shaking_m_s = self.quakes.shaking_m_s();
        let conflict = self.town.conflict;
        let room = self.may_go_limp();
        let vehicles = self.oncoming(context.ports.physics.as_ref());
        let is_lasting = self.is_lasting();
        let come_back = self.whose_dog_waits(context);
        let fetch = self.step_fetch(context);
        let Some(unit) = self.pets.dog.as_mut() else {
            return;
        };
        // An owner who has left the session leaves a stray behind, but where the world lasts
        // it waits for them.
        if unit
            .owner
            .is_some_and(|owner| !self.players.contains_key(&owner))
        {
            unit.owner = None;
            let heading_rad = unit.dog.heading_rad;
            if unit.whose.is_some() && is_lasting {
                unit.was_staying = unit.dog.mood == DogMood::Staying;
                unit.dog = Dog::staying(heading_rad);
            } else {
                unit.whose = None;
                unit.dog = Dog::stray(heading_rad);
            }
        }
        if let Some((peer, place)) = come_back.filter(|_| unit.owner.is_none()) {
            unit.owner = Some(peer);
            if !unit.was_staying {
                // It is with them again.
                let _ = unit.dog.speak_to();
                let at = Geodetic::from_ecef(LocalFrame::at(place).to_world(DVec3::new(
                    BESIDE_OWNER_M,
                    0.0,
                    0.0,
                )));
                let (latitude_rad, longitude_rad) = (at.latitude_rad, at.longitude_rad);
                let height_m = self
                    .ground
                    .surface_m(latitude_rad, longitude_rad, place.height_m);
                if let Some(height_m) = height_m.filter(|height_m| *height_m > sea) {
                    unit.place = Geodetic::new(latitude_rad, longitude_rad, height_m);
                }
            }
        }
        let owner = unit.owner.and_then(|owner| self.players.get(&owner));
        if let Some(down) = &mut unit.down {
            let mut hurt = Hurt {
                rules: self.ragdoll_rules,
                room,
                sea_m: sea,
                gravity_m_s2: self.gear.nature.gravity_m_s2,
                ground: &self.ground,
                physics: context.ports.physics.as_mut(),
                world: context.world,
            };
            let plan = BodyPlan::four_legged(DOG_SIZE_M, DOG_LEGS_SHARE, DOG_KG);
            let up = down.step(dt, &plan, unit.entity, DOG_COLOR, &conflict, &mut hurt);
            unit.place = down.place();
            if up {
                unit.down = None;
            }
            let owner_place = owner.map(|player| player.place);
            context.world.insert_resource(self.pets.watch(owner_place));
            return;
        }
        let struck = vehicles
            .iter()
            .filter(|_| self.wildlife.rules.harm >= 0.5 && unit.shown)
            .find(|vehicle| vehicle.strikes(unit.place.to_ecef(), dt * 2.0));
        if let Some(vehicle) = struck
            && let Some(down) = Downed::by(vehicle, unit.place, unit.dog.heading_rad, &conflict)
        {
            unit.down = Some(down);
            self.pets.struck += 1;
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                "a vehicle knocked the dog over; it will get up",
            );
            let until = seconds + TOLD_FOR_S;
            for peer in [vehicle.by, unit.owner].into_iter().flatten() {
                if let Some(player) = self.players.get_mut(&peer) {
                    let said = format!("{DOG_NAME} was knocked over, and will get up.");
                    player.said = Some((said, until));
                }
            }
            return;
        }
        let frame = LocalFrame::at(unit.place);
        let sees = DogSees {
            owner: owner.map(|player| {
                let to = frame.to_local(player.place.to_ecef());
                (to.x, -to.z)
            }),
            owner_m_s: owner.map_or(0.0, |player| f64::from(player.speed_m_s)),
            can_follow: owner.is_some_and(|player| {
                player.driving.is_none()
                    && player.riding.is_none()
                    && player.air.is_none()
                    && player.character.mode != Mode::Swimming
            }),
            in_car: owner.is_some_and(|player| player.driving.is_some()),
            shaking_m_s,
            fetch,
        };
        let was = unit.dog.mood;
        let (east, north) = unit.dog.step(dt, &sees, &rules);
        if east != 0.0 || north != 0.0 {
            let physics = context.ports.physics.as_ref();
            let its_owner = owner.and_then(|player| player.body);
            let (step, round) = unit.round_walls(DVec3::new(east, 0.0, -north), physics, its_owner);
            self.pets.rounded += u32::from(round);
            let mut next = Geodetic::from_ecef(frame.to_world(step));
            match self
                .ground
                .surface_m(next.latitude_rad, next.longitude_rad, unit.place.height_m)
            {
                Some(height) if height >= sea - rules.wades_m => {
                    next.height_m = height;
                    unit.place = next;
                    self.pets.deepest_water_m = self.pets.deepest_water_m.max(sea - height);
                }
                _ => unit.dog.blocked(),
            }
        }
        if unit.dog.mood == DogMood::Riding {
            // It is wherever the car is.
            if let Some(car) = owner
                .and_then(|player| player.driving)
                .and_then(|index| self.cars.get(index))
            {
                unit.place = car.place;
            }
        } else if was == DogMood::Riding {
            // Out on the car's left, on the ground.
            if let Some(player) = owner {
                let side = player.character.facing_rad - std::f64::consts::FRAC_PI_2;
                let out = LocalFrame::at(player.place).to_world(DVec3::new(
                    side.sin() * OUT_OF_CAR_M * 0.5,
                    0.0,
                    -side.cos() * OUT_OF_CAR_M * 0.5,
                ));
                let mut place = Geodetic::from_ecef(out);
                place.height_m = self
                    .ground
                    .surface_m(
                        place.latitude_rad,
                        place.longitude_rad,
                        player.place.height_m,
                    )
                    .unwrap_or(player.place.height_m);
                unit.place = place;
            }
        }
        let shown = unit.dog.mood != DogMood::Riding;
        if shown != unit.shown {
            unit.shown = shown;
            if let Some(appearance) = context.world.get_mut::<Appearance>(unit.entity) {
                *appearance = if shown { figure() } else { Appearance::Hidden };
            }
        }
        if let Some(transform) = context.world.get_mut::<Transform>(unit.entity) {
            *transform = dog_transform(unit.place, &unit.dog);
        }
        if unit.dog.mood != unit.told {
            unit.told = unit.dog.mood;
            if unit.owner.is_some() {
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    &format!("the dog is now {}", unit.dog.mood.words()),
                );
            }
        }
        let owner_place = owner.map(|player| player.place);
        context.world.insert_resource(self.pets.watch(owner_place));
    }
}
