//! What the server tells clients about the world.
//!
//! The simulation always runs as a server half and a client half, even in single
//! player. The server builds a [`Snapshot`] each tick, encodes it to bytes, and
//! sends it through the network port; the client decodes it and draws it. This
//! crate holds that shared vocabulary and its wire format.

mod appearance;
mod replication;
mod snapshot;

pub use appearance::{Appearance, PrimitiveShape};
pub use replication::{NetId, NetIdAllocator, Replicated, build_snapshot};
pub use snapshot::{ReplicatedEntity, SNAPSHOT_FORMAT_VERSION, Snapshot};
