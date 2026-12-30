//! A dog and the ball its owner throws for it.

use super::{PetUnit, TOLD_FOR_S};
use crate::ServerContext;
use crate::play::server::PlayServer;
use ow_entity::Entity;
use ow_geo::LocalFrame;
use ow_math::{DVec3, Transform};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_wildlife::{Fetch, PetMood};

/// What the catalogue calls what it runs after.
const FETCHES: &str = "tennis-ball";
/// How near it must be to take it up, in metres, and how much higher or lower it may lie.
const TAKES_WITHIN_M: (f64, f64) = (0.7, 1.0);
/// How long it goes on trying, in seconds.
const FETCHES_FOR_S: f64 = 30.0;
/// Where its mouth is, as shares of its length ahead of its middle and of its height over the
/// ground.
const MOUTH_SHARE: (f64, f64) = (0.59, 0.8);

/// What a dog has been thrown.
#[derive(Debug, Clone, Copy)]
pub(super) struct Thrown {
    /// What it is drawn as, in the air, on the ground and in its mouth.
    entity: Entity,
    /// Whether it has it in its mouth.
    has_it: bool,
    /// Until when it goes on trying, in seconds of play.
    until_s: f64,
}

impl super::Pets {
    /// What was drawn as `was` has come down, and is drawn as `lies`, if it is there still.
    pub(in crate::play::server) fn goes_on_after(&mut self, was: Entity, lies: Option<Entity>) {
        for unit in &mut self.units {
            if let Some(thrown) = unit.thrown.filter(|thrown| thrown.entity == was) {
                unit.thrown = lies.map(|entity| Thrown { entity, ..thrown });
            }
        }
    }
}

impl PlayServer {
    /// A player has thrown an item by hand, which is drawn as `entity`: one of their dogs that
    /// is with them runs after it if it is a ball.
    pub(in crate::play::server) fn dog_sees_thrown(
        &mut self,
        peer: PeerId,
        item: &str,
        entity: Entity,
        now: f64,
    ) {
        if item != FETCHES {
            return;
        }
        let rules = (self.pets.dog_rules, self.pets.rules);
        let runs = self.pets.units.iter_mut().find(|unit| {
            unit.owner == Some(peer)
                && unit.kind.habits(&rules.0, &rules.1).fetches_m > 0.0
                && unit.down.is_none()
                && unit.thrown.is_none()
                && matches!(unit.pet.mood, PetMood::Following | PetMood::Sitting)
        });
        if let Some(unit) = runs {
            unit.thrown = Some(Thrown {
                entity,
                has_it: false,
                until_s: now + FETCHES_FOR_S,
            });
        }
    }

    /// One tick of a game of fetch, before the dog moves: it takes up what it has got to, holds
    /// it and gives it to its owner. Returns what it does next about it.
    pub(super) fn step_fetch(
        &mut self,
        unit: &mut PetUnit,
        context: &mut ServerContext<'_>,
    ) -> Option<Fetch> {
        let thrown = unit.thrown?;
        let now = context.clock.simulated_seconds();
        let habits = self.pets.habits(unit.kind);
        let frame = LocalFrame::at(unit.place);
        let owner = unit.owner.and_then(|owner| {
            let at = frame.to_local(self.players.get(&owner)?.place.to_ecef());
            Some((owner, at.x.hypot(at.z)))
        });
        let plays = now < thrown.until_s
            && unit.down.is_none()
            && matches!(
                unit.pet.mood,
                PetMood::Following | PetMood::Sitting | PetMood::Fetching | PetMood::Bringing
            );
        let (_, high_m, long_m) = unit.coat().size_m;
        let ahead = ow_character::heading_vector(unit.pet.heading_rad) * (long_m * MOUTH_SHARE.0);
        let mouth = frame.to_world(ahead + DVec3::Y * (high_m * MOUTH_SHARE.1));
        if !thrown.has_it {
            let found = self.equipment.thrown_at(thrown.entity);
            let Some((at, lies)) = found.filter(|_| plays && owner.is_some()) else {
                unit.thrown = None;
                return None;
            };
            let to = frame.to_local(at.to_ecef());
            let far_m = to.x.hypot(to.z);
            if far_m > habits.fetches_m {
                unit.thrown = None;
                return None;
            }
            if !lies || far_m > TAKES_WITHIN_M.0 || to.y.abs() > TAKES_WITHIN_M.1 {
                return Some(Fetch::After(to.x, -to.z));
            }
            if self.equipment.take_up(thrown.entity).is_none() {
                unit.thrown = None;
                return None;
            }
            unit.thrown = Some(Thrown {
                has_it: true,
                until_s: now + FETCHES_FOR_S,
                ..thrown
            });
            return Some(Fetch::HasIt);
        }
        if let Some((owner, away_m)) = owner.filter(|_| plays) {
            if away_m > habits.heel_m {
                if let Some(transform) = context.world.get_mut::<Transform>(thrown.entity) {
                    transform.translation = mouth;
                }
                return Some(Fetch::HasIt);
            }
            unit.thrown = None;
            self.pets.fetched += 1;
            let takes = self.players.get_mut(&owner).is_some_and(|player| {
                let taken = player.inventory.add(FETCHES, 1, &self.town.catalogue);
                let said = format!("{} brings your ball back. Throw it again!", unit.name());
                player.said = Some((said, now + TOLD_FOR_S));
                taken.is_ok()
            });
            let line = "the dog brought back what its owner threw";
            context.ports.telemetry.log(Severity::Info, "play", line);
            context.world.despawn(thrown.entity);
            if !takes {
                self.comes_down(FETCHES, unit.place, now, context.world);
            }
            return None;
        }
        // It lets it fall where it is.
        unit.thrown = None;
        context.world.despawn(thrown.entity);
        self.comes_down(FETCHES, unit.place, now, context.world);
        None
    }
}
