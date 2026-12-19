//! A navigation adapter that walks in straight lines.

use ow_math::DVec3;
use ow_port_nav::{AgentSize, NavCapabilities, NavError, NavMeshHandle, NavPort};
use std::collections::BTreeSet;

/// A navigation adapter with no mesh. Every path is the straight line between
/// its ends.
#[derive(Debug, Default)]
pub struct NullNav {
    next_id: u64,
    meshes: BTreeSet<NavMeshHandle>,
}

impl NullNav {
    /// A new adapter with no meshes.
    pub fn new() -> Self {
        Self::default()
    }
}

impl NavPort for NullNav {
    fn capabilities(&self) -> NavCapabilities {
        NavCapabilities {
            adapter_name: "null".to_owned(),
            avoids_obstacles: false,
        }
    }

    fn build(
        &mut self,
        _origin: DVec3,
        vertices: &[[f32; 3]],
        indices: &[u32],
        _agent: AgentSize,
    ) -> Result<NavMeshHandle, NavError> {
        if !indices.len().is_multiple_of(3) || indices.iter().any(|i| *i as usize >= vertices.len())
        {
            return Err(NavError::BuildFailed(
                "indices do not describe triangles of the given vertices".to_owned(),
            ));
        }
        self.next_id += 1;
        let handle = NavMeshHandle(self.next_id);
        self.meshes.insert(handle);
        Ok(handle)
    }

    fn remove(&mut self, mesh: NavMeshHandle) -> Result<(), NavError> {
        if self.meshes.remove(&mesh) {
            Ok(())
        } else {
            Err(NavError::UnknownMesh(mesh))
        }
    }

    fn find_path(
        &self,
        mesh: NavMeshHandle,
        from: DVec3,
        to: DVec3,
    ) -> Result<Vec<DVec3>, NavError> {
        if self.meshes.contains(&mesh) {
            Ok(vec![from, to])
        } else {
            Err(NavError::UnknownMesh(mesh))
        }
    }
}
