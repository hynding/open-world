//! Marking entities for replication and gathering them into a snapshot.

use crate::{Appearance, Guise, ReplicatedEntity, Snapshot};
use ow_entity::World;
use ow_math::Transform;

/// An identifier for a replicated entity that is the same on the server and on
/// every client. Entity handles differ between worlds; this does not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NetId(pub u64);

/// The component that marks an entity as visible to clients.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Replicated {
    /// The entity's identifier on the network.
    pub id: NetId,
}

/// Hands out network identifiers. Stored as a world resource on the server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetIdAllocator {
    next: u64,
}

impl Default for NetIdAllocator {
    fn default() -> Self {
        Self { next: 1 }
    }
}

impl NetIdAllocator {
    /// The next unused identifier.
    pub fn allocate(&mut self) -> NetId {
        let id = NetId(self.next);
        self.next += 1;
        id
    }
}

/// Gathers every entity that has [`Replicated`], a [`Transform`] and an
/// [`Appearance`] into a snapshot for the given tick, ordered by identifier, with the
/// [`Guise`] of those who have one.
pub fn build_snapshot(world: &World, tick: u64) -> Snapshot {
    // What points at them is put in order first: they are long to move about.
    let mut found = Vec::with_capacity(world.count::<Replicated>());
    found.extend(world.iter3::<Replicated, Transform, Appearance>());
    found.sort_by_key(|(_, replicated, ..)| replicated.id);
    let entities = found
        .into_iter()
        .map(
            |(entity, replicated, transform, appearance)| ReplicatedEntity {
                id: replicated.id,
                transform: *transform,
                appearance: appearance.clone(),
                guise: world.get::<Guise>(entity).copied(),
            },
        )
        .collect();
    Snapshot { tick, entities }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_math::DVec3;

    #[test]
    fn only_fully_described_entities_are_replicated_in_id_order() {
        let mut world = World::new();
        let mut ids = NetIdAllocator::default();
        let (first, second) = (ids.allocate(), ids.allocate());

        let b = world.spawn_with(Replicated { id: second });
        world
            .insert(b, Transform::from_translation(DVec3::X))
            .unwrap();
        world.insert(b, Appearance::Hidden).unwrap();
        let a = world.spawn_with(Replicated { id: first });
        world.insert(a, Transform::IDENTITY).unwrap();
        world.insert(a, Appearance::Hidden).unwrap();
        let incomplete = world.spawn_with(Replicated { id: ids.allocate() });
        world.insert(incomplete, Transform::IDENTITY).unwrap();
        world.spawn_with(Transform::IDENTITY);

        let snapshot = build_snapshot(&world, 12);
        assert_eq!(snapshot.tick, 12);
        assert_eq!(
            snapshot.entities.iter().map(|e| e.id).collect::<Vec<_>>(),
            vec![first, second]
        );
    }
}
