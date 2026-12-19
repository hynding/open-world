//! The project's own entity and component store.
//!
//! The core owns this interface so that no engine's entity system leaks into
//! simulation code. An engine adapter mirrors the parts it draws into its own
//! storage. Iteration order depends only on the order of operations, never on
//! memory addresses or hashing, so a replay visits entities in the same order.

mod entity;
mod storage;
mod world;

pub use entity::Entity;
pub use world::{EntityError, World};

/// Anything that can be stored on an entity or as a world resource.
pub trait Component: 'static + Send + Sync {}

impl<T: 'static + Send + Sync> Component for T {}
