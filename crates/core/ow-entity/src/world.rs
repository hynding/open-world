//! The world: entities, their components, and shared resources.

use crate::entity::Allocator;
use crate::storage::{AnyStorage, SparseSet};
use crate::{Component, Entity};
use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::fmt;
use std::hash::{BuildHasherDefault, Hasher};

/// Takes the number of a type as it is for where to look it up: it is as good as random
/// already, and something is looked up thousands of times in a tick.
#[derive(Default)]
struct AsItIs(u64);

impl Hasher for AsItIs {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.0 = self.0.rotate_left(8) ^ u64::from(*byte);
        }
    }

    fn write_u64(&mut self, number: u64) {
        self.0 ^= number;
    }
}

type ByType<T> = HashMap<TypeId, T, BuildHasherDefault<AsItIs>>;

/// Why an entity operation failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntityError {
    /// The entity was despawned, or never existed in this world.
    NotAlive(Entity),
}

impl fmt::Display for EntityError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAlive(e) => write!(f, "entity {}v{} is not alive", e.index(), e.generation()),
        }
    }
}

impl std::error::Error for EntityError {}

/// Holds every entity, component and resource of one simulation.
#[derive(Default)]
pub struct World {
    entities: Allocator,
    storages: ByType<Box<dyn AnyStorage>>,
    resources: ByType<Box<dyn Any + Send + Sync>>,
}

impl fmt::Debug for World {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("World")
            .field("entities", &self.entities.live_count())
            .field("component_types", &self.storages.len())
            .field("resources", &self.resources.len())
            .finish()
    }
}

impl World {
    /// An empty world.
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates an entity with no components.
    pub fn spawn(&mut self) -> Entity {
        self.entities.allocate()
    }

    /// Removes an entity and all its components. Returns false if it was not alive.
    pub fn despawn(&mut self, entity: Entity) -> bool {
        if !self.entities.release(entity) {
            return false;
        }
        for storage in self.storages.values_mut() {
            storage.remove_entity(entity);
        }
        true
    }

    /// True when the entity exists and has not been despawned.
    pub fn is_alive(&self, entity: Entity) -> bool {
        self.entities.is_alive(entity)
    }

    /// The number of living entities.
    pub fn entity_count(&self) -> usize {
        self.entities.live_count()
    }

    /// Every living entity, in slot order.
    pub fn entities(&self) -> impl Iterator<Item = Entity> + '_ {
        self.entities.iter_alive()
    }

    fn storage<T: Component>(&self) -> Option<&SparseSet<T>> {
        self.storages
            .get(&TypeId::of::<T>())?
            .as_any()
            .downcast_ref()
    }

    fn storage_mut<T: Component>(&mut self) -> Option<&mut SparseSet<T>> {
        self.storages
            .get_mut(&TypeId::of::<T>())?
            .as_any_mut()
            .downcast_mut()
    }

    /// Attaches a component, returning the one it replaced, if any.
    pub fn insert<T: Component>(
        &mut self,
        entity: Entity,
        component: T,
    ) -> Result<Option<T>, EntityError> {
        if !self.is_alive(entity) {
            return Err(EntityError::NotAlive(entity));
        }
        let storage = self
            .storages
            .entry(TypeId::of::<T>())
            .or_insert_with(|| Box::new(SparseSet::<T>::default()));
        Ok(storage
            .as_any_mut()
            .downcast_mut::<SparseSet<T>>()
            .and_then(|set| set.insert(entity, component)))
    }

    /// Creates an entity and attaches one component to it.
    pub fn spawn_with<T: Component>(&mut self, component: T) -> Entity {
        let entity = self.spawn();
        let storage = self
            .storages
            .entry(TypeId::of::<T>())
            .or_insert_with(|| Box::new(SparseSet::<T>::default()));
        if let Some(set) = storage.as_any_mut().downcast_mut::<SparseSet<T>>() {
            set.insert(entity, component);
        }
        entity
    }

    /// Reads a component.
    pub fn get<T: Component>(&self, entity: Entity) -> Option<&T> {
        self.storage::<T>()?.get(entity)
    }

    /// Reads a component for changing.
    pub fn get_mut<T: Component>(&mut self, entity: Entity) -> Option<&mut T> {
        self.storage_mut::<T>()?.get_mut(entity)
    }

    /// True when the entity has a component of this type.
    pub fn has<T: Component>(&self, entity: Entity) -> bool {
        self.get::<T>(entity).is_some()
    }

    /// Detaches a component and returns it.
    pub fn remove<T: Component>(&mut self, entity: Entity) -> Option<T> {
        self.storage_mut::<T>()?.remove(entity)
    }

    /// The number of entities that have a component of this type.
    pub fn count<T: Component>(&self) -> usize {
        self.storage::<T>().map_or(0, SparseSet::len)
    }

    /// Every entity with a component of this type.
    pub fn iter<T: Component>(&self) -> impl Iterator<Item = (Entity, &T)> {
        self.storage::<T>().into_iter().flat_map(SparseSet::iter)
    }

    /// Every entity with a component of this type, for changing.
    pub fn iter_mut<T: Component>(&mut self) -> impl Iterator<Item = (Entity, &mut T)> {
        self.storage_mut::<T>()
            .into_iter()
            .flat_map(SparseSet::iter_mut)
    }

    /// Every entity that has both component types.
    pub fn iter2<A: Component, B: Component>(&self) -> impl Iterator<Item = (Entity, &A, &B)> {
        let second = self.storage::<B>();
        self.iter::<A>()
            .filter_map(move |(entity, a)| Some((entity, a, second?.get(entity)?)))
    }

    /// Every entity that has all three component types.
    pub fn iter3<A: Component, B: Component, C: Component>(
        &self,
    ) -> impl Iterator<Item = (Entity, &A, &B, &C)> {
        let third = self.storage::<C>();
        self.iter2::<A, B>()
            .filter_map(move |(entity, a, b)| Some((entity, a, b, third?.get(entity)?)))
    }

    /// Calls `visit` for every entity that has both component types, with the
    /// first open for changing. `A` and `B` must be different types; when they
    /// are the same nothing is visited.
    pub fn for_each2_mut<A: Component, B: Component>(
        &mut self,
        mut visit: impl FnMut(Entity, &mut A, &B),
    ) {
        let Some(mut first) = self.storages.remove(&TypeId::of::<A>()) else {
            return;
        };
        if let (Some(set_a), Some(set_b)) = (
            first.as_any_mut().downcast_mut::<SparseSet<A>>(),
            self.storage::<B>(),
        ) {
            for (entity, a) in set_a.iter_mut() {
                if let Some(b) = set_b.get(entity) {
                    visit(entity, a, b);
                }
            }
        }
        self.storages.insert(TypeId::of::<A>(), first);
    }

    /// Stores a value shared by the whole world, replacing any earlier one.
    pub fn insert_resource<T: Component>(&mut self, resource: T) -> Option<T> {
        let old = self
            .resources
            .insert(TypeId::of::<T>(), Box::new(resource))?;
        old.downcast::<T>().ok().map(|boxed| *boxed)
    }

    /// Reads a shared value.
    pub fn resource<T: Component>(&self) -> Option<&T> {
        self.resources.get(&TypeId::of::<T>())?.downcast_ref()
    }

    /// Reads a shared value for changing.
    pub fn resource_mut<T: Component>(&mut self) -> Option<&mut T> {
        self.resources.get_mut(&TypeId::of::<T>())?.downcast_mut()
    }

    /// Removes a shared value and returns it.
    pub fn remove_resource<T: Component>(&mut self) -> Option<T> {
        self.resources
            .remove(&TypeId::of::<T>())?
            .downcast::<T>()
            .ok()
            .map(|boxed| *boxed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq, Clone, Copy)]
    struct Position(f64);
    #[derive(Debug, PartialEq, Clone, Copy)]
    struct Velocity(f64);
    #[derive(Debug, PartialEq)]
    struct Name(&'static str);

    #[test]
    fn components_can_be_added_read_changed_and_removed() {
        let mut world = World::new();
        let e = world.spawn();
        assert_eq!(world.insert(e, Position(1.0)), Ok(None));
        assert_eq!(world.insert(e, Position(2.0)), Ok(Some(Position(1.0))));
        world.get_mut::<Position>(e).unwrap().0 = 3.0;
        assert_eq!(world.get::<Position>(e), Some(&Position(3.0)));
        assert!(!world.has::<Velocity>(e));
        assert_eq!(world.remove::<Position>(e), Some(Position(3.0)));
        assert_eq!(world.get::<Position>(e), None);
    }

    #[test]
    fn despawn_removes_components_and_stale_handles_do_not_match() {
        let mut world = World::new();
        let old = world.spawn_with(Position(1.0));
        assert!(world.despawn(old));
        assert!(!world.despawn(old));
        let new = world.spawn_with(Position(9.0));
        assert_eq!(new.index(), old.index());
        assert_ne!(new, old);
        assert_eq!(world.get::<Position>(old), None);
        assert_eq!(world.get::<Position>(new), Some(&Position(9.0)));
        assert_eq!(
            world.insert(old, Velocity(1.0)),
            Err(EntityError::NotAlive(old))
        );
        assert_eq!(world.entity_count(), 1);
    }

    #[test]
    fn joins_visit_only_entities_with_every_component() {
        let mut world = World::new();
        let moving = world.spawn_with(Position(0.0));
        world.insert(moving, Velocity(2.0)).unwrap();
        let still = world.spawn_with(Position(5.0));
        let named = world.spawn_with(Position(7.0));
        world.insert(named, Velocity(1.0)).unwrap();
        world.insert(named, Name("car")).unwrap();

        world.for_each2_mut::<Position, Velocity>(|_, p, v| p.0 += v.0);
        assert_eq!(world.get::<Position>(moving), Some(&Position(2.0)));
        assert_eq!(world.get::<Position>(still), Some(&Position(5.0)));
        assert_eq!(world.iter2::<Position, Velocity>().count(), 2);
        let all: Vec<_> = world
            .iter3::<Position, Velocity, Name>()
            .map(|(e, ..)| e)
            .collect();
        assert_eq!(all, vec![named]);
        world.for_each2_mut::<Position, Position>(|_, _, _| panic!("same type must not visit"));
        assert_eq!(world.count::<Position>(), 3);
    }

    #[test]
    fn iteration_order_is_repeatable() {
        let build = || {
            let mut world = World::new();
            let entities: Vec<_> = (0..50)
                .map(|i| world.spawn_with(Position(f64::from(i))))
                .collect();
            for e in entities.iter().step_by(3) {
                world.despawn(*e);
            }
            for i in 0..10 {
                world.spawn_with(Position(100.0 + f64::from(i)));
            }
            world
                .iter::<Position>()
                .map(|(_, p)| p.0)
                .collect::<Vec<_>>()
        };
        assert_eq!(build(), build());
    }

    #[test]
    fn resources_are_stored_once_per_type() {
        let mut world = World::new();
        assert_eq!(world.insert_resource(Name("first")), None);
        assert_eq!(world.insert_resource(Name("second")), Some(Name("first")));
        world.resource_mut::<Name>().unwrap().0 = "third";
        assert_eq!(world.resource::<Name>(), Some(&Name("third")));
        assert_eq!(world.remove_resource::<Name>(), Some(Name("third")));
        assert_eq!(world.resource::<Name>(), None);
    }

    #[test]
    fn entity_bits_round_trip() {
        let mut world = World::new();
        let a = world.spawn();
        world.despawn(a);
        let b = world.spawn();
        assert_eq!(Entity::from_bits(b.to_bits()), b);
        assert_eq!(world.entities().collect::<Vec<_>>(), vec![b]);
    }
}
