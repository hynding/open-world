//! The navigation port.
//!
//! The road graph and route planning live in the core. Building a walkable
//! mesh from raw geometry and searching it is specialist work, so it sits
//! behind this port.

use ow_math::DVec3;
use std::fmt;

/// A navigation mesh held by the adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NavMeshHandle(pub u64);

/// Why a navigation call failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NavError {
    /// The mesh does not exist.
    UnknownMesh(NavMeshHandle),
    /// The geometry could not be turned into a mesh; the text says why.
    BuildFailed(String),
    /// No path joins the two points.
    NoPath,
}

impl fmt::Display for NavError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownMesh(m) => write!(f, "unknown navigation mesh {}", m.0),
            Self::BuildFailed(why) => write!(f, "navigation mesh could not be built: {why}"),
            Self::NoPath => write!(f, "no path joins the two points"),
        }
    }
}

impl std::error::Error for NavError {}

/// The size of whoever will walk the mesh.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AgentSize {
    /// The walker's radius in metres.
    pub radius_m: f32,
    /// The walker's height in metres.
    pub height_m: f32,
    /// The tallest step the walker can climb, in metres.
    pub max_step_m: f32,
    /// The steepest slope the walker can climb, in radians.
    pub max_slope_rad: f32,
}

impl Default for AgentSize {
    fn default() -> Self {
        Self {
            radius_m: 0.35,
            height_m: 1.8,
            max_step_m: 0.4,
            max_slope_rad: 45.0_f32.to_radians(),
        }
    }
}

/// What a navigation adapter can do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NavCapabilities {
    /// A name for logs.
    pub adapter_name: String,
    /// Paths go round obstacles. False for the null adapter, which draws
    /// straight lines.
    pub avoids_obstacles: bool,
}

/// What the core needs from a navigation mesh library.
pub trait NavPort: Send {
    /// What this adapter can do.
    fn capabilities(&self) -> NavCapabilities;
    /// Builds a walkable mesh from triangles given in metres relative to `origin`.
    fn build(
        &mut self,
        origin: DVec3,
        vertices: &[[f32; 3]],
        indices: &[u32],
        agent: AgentSize,
    ) -> Result<NavMeshHandle, NavError>;
    /// Releases a mesh.
    fn remove(&mut self, mesh: NavMeshHandle) -> Result<(), NavError>;
    /// Finds a path as a list of world positions from `from` to `to`.
    fn find_path(
        &self,
        mesh: NavMeshHandle,
        from: DVec3,
        to: DVec3,
    ) -> Result<Vec<DVec3>, NavError>;
}
