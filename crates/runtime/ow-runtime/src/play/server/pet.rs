//! The pet dog.
//!
//! A stray sits near where the session starts. A player who walks up
//! and uses it has a dog: it follows them, sits when they stand about,
//! stays when told, rides in their car, waits at the water's edge and
//! where they fly or sail off, and cowers when the ground shakes. How
//! it behaves is `ow_wildlife::Dog`; this module keeps it on the
//! ground, out of the water and in front of the players.

use super::PlayServer;
use crate::{ServerContext, spawn_replicated};
use ow_character::Mode;
use ow_entity::Entity;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DQuat, DVec3, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::{Appearance, StandIn};
use ow_wildlife::{Dog, DogMood, DogRules, DogSees};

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
/// How long a player is told what the dog did, in seconds.
const TOLD_FOR_S: f64 = 5.0;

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
}

struct DogUnit {
    dog: Dog,
    owner: Option<PeerId>,
    place: Geodetic,
    entity: Entity,
    /// Whether it is drawn: not while it rides in a car.
    shown: bool,
    /// The mood last written to the log.
    told: DogMood,
}

/// The pets of a session.
pub(super) struct Pets {
    pub(super) rules: DogRules,
    dog: Option<DogUnit>,
    /// Whether the stray has been dealt with: put out, or found to have
    /// nowhere to sit.
    placed: bool,
    deepest_water_m: f64,
}

fn dog_transform(place: Geodetic, dog: &Dog) -> Transform {
    let pitch = match dog.mood {
        DogMood::Cowering => COWER_PITCH_RAD,
        mood if mood.is_resting() => SIT_PITCH_RAD,
        _ => 0.0,
    };
    let frame = LocalFrame::at(place);
    let rotation = frame.orientation()
        * DQuat::from_rotation_y(-dog.heading_rad)
        * DQuat::from_rotation_x(pitch);
    Transform::from_translation(frame.origin).with_rotation(rotation.as_quat())
}

fn figure() -> Appearance {
    Appearance::Figure {
        kind: StandIn::Dog,
        size: DOG_SIZE_M,
        color: DOG_COLOR,
        ground_drop: 0.0,
    }
}

impl Pets {
    pub(super) fn new(rules: DogRules) -> Self {
        Self {
            rules,
            dog: None,
            placed: false,
            deepest_water_m: 0.0,
        }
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
        let Some(unit) = self.pets.dog.as_mut() else {
            return false;
        };
        let said = if unit.owner.is_none() {
            if !unit.dog.befriend() {
                return false;
            }
            unit.owner = Some(peer);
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

    /// One tick of the dog.
    pub(super) fn step_pets(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let rules = self.pets.rules;
        let seconds = context.clock.simulated_seconds();
        let sea = self.config.ocean.level_m(seconds);
        if !self.pets.placed && self.world_spawned {
            if rules.present < 0.5 {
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
                            place,
                            entity,
                            shown: true,
                            told: DogMood::Stray,
                        });
                    }
                }
            }
        }
        let shaking_m_s = self.quakes.shaking_m_s();
        let Some(unit) = self.pets.dog.as_mut() else {
            return;
        };
        // An owner who has left the session leaves a stray behind.
        if unit
            .owner
            .is_some_and(|owner| !self.players.contains_key(&owner))
        {
            unit.owner = None;
            unit.dog = Dog::stray(unit.dog.heading_rad);
        }
        let owner = unit.owner.and_then(|owner| self.players.get(&owner));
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
        };
        let was = unit.dog.mood;
        let (east, north) = unit.dog.step(dt, &sees, &rules);
        if east != 0.0 || north != 0.0 {
            let mut next = Geodetic::from_ecef(frame.to_world(DVec3::new(east, 0.0, -north)));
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
