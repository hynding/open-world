//! Meshes that bend: each vertex goes with the bones it is tied to.

use crate::{MeshData, RenderError};
use ow_math::Transform;

/// The most bones one mesh may have, whatever a renderer offers.
pub const MOST_BONES: usize = 64;

/// How the vertices of a mesh are tied to its bones.
///
/// A bone is a transform from where the mesh is at rest to where it is now, by
/// the axes of the instance. See [`crate::RenderPort::set_instance_bones`].
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MeshBones {
    /// How many bones there are.
    pub count: usize,
    /// The bones each vertex goes with, by their numbers from 0.
    pub bones: Vec<[u8; 4]>,
    /// How much it goes with each of them: shares that add up to 1.
    pub shares: Vec<[f32; 4]>,
}

/// How far the shares of a vertex may be from adding up to 1.
const SHARES_WITHIN: f32 = 0.01;

impl MeshBones {
    /// Checks that they fit a mesh, so adapters do not each have to.
    pub fn validate(&self, mesh: &MeshData) -> Result<(), RenderError> {
        let invalid = |why: String| Err(RenderError::InvalidData(why));
        if self.count == 0 || self.count > MOST_BONES {
            return invalid(format!(
                "a mesh has 1 to {MOST_BONES} bones, not {}",
                self.count
            ));
        }
        let vertices = mesh.positions.len();
        if self.bones.len() != vertices || self.shares.len() != vertices {
            return invalid(format!(
                "{} vertices of {vertices} are tied to bones",
                self.bones.len().min(self.shares.len())
            ));
        }
        let is_there = |bone: &u8| usize::from(*bone) < self.count;
        if !self.bones.iter().flatten().all(is_there) {
            return invalid("a vertex goes with a bone that is not there".to_owned());
        }
        let adds_up = |shares: &[f32; 4]| {
            shares.iter().all(|share| (0.0..=1.0).contains(share))
                && (shares.iter().sum::<f32>() - 1.0).abs() < SHARES_WITHIN
        };
        if !self.shares.iter().all(adds_up) {
            return invalid("the shares of a vertex do not add up to 1".to_owned());
        }
        Ok(())
    }
}

/// Checks the transforms an instance is to be bent with, whose mesh has `count` bones, or
/// none.
pub fn check_bones(count: Option<usize>, bones: &[Transform]) -> Result<(), RenderError> {
    let Some(count) = count else {
        return Err(RenderError::InvalidData(
            "the mesh of the instance has no bones".to_owned(),
        ));
    };
    if bones.len() != count {
        return Err(RenderError::InvalidData(format!(
            "{} transforms for {count} bones",
            bones.len()
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vertices_go_with_bones_that_are_there() {
        let mesh = MeshData {
            positions: vec![[0.0; 3]; 3],
            indices: vec![0, 1, 2],
            ..MeshData::default()
        };
        let good = MeshBones {
            count: 2,
            bones: vec![[0, 1, 0, 0]; 3],
            shares: vec![[0.25, 0.75, 0.0, 0.0]; 3],
        };
        assert_eq!(good.validate(&mesh), Ok(()));
        let spoiled: [fn(&mut MeshBones); 6] = [
            |it| it.count = 0,
            |it| it.count = MOST_BONES + 1,
            |it| it.bones[1] = [2, 0, 0, 0],
            |it| it.shares[2] = [0.5, 0.0, 0.0, 0.0],
            |it| it.shares[2] = [f32::NAN, 1.0, 0.0, 0.0],
            |it| {
                it.bones.pop();
            },
        ];
        for spoil in spoiled {
            let mut bad = good.clone();
            spoil(&mut bad);
            assert!(bad.validate(&mesh).is_err(), "{bad:?}");
        }
    }
}
