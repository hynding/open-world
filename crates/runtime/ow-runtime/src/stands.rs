//! Where the parts of a model from a file are in it.

use ow_math::{Transform, Vec3};

/// Where a node of a file is: what its axes and its origin are in the file.
#[derive(Clone, Copy)]
pub(crate) struct Stands {
    pub(crate) axes: [Vec3; 3],
    pub(crate) at: Vec3,
}

impl Stands {
    pub(crate) const HERE: Self = Self {
        axes: [Vec3::X, Vec3::Y, Vec3::Z],
        at: Vec3::ZERO,
    };

    pub(crate) fn direction(&self, along: Vec3) -> Vec3 {
        let [x, y, z] = self.axes;
        x * along.x + y * along.y + z * along.z
    }

    pub(crate) fn point(&self, at: Vec3) -> Vec3 {
        self.at + self.direction(at)
    }

    /// Where something on this one is.
    pub(crate) fn carried(&self, on: &Transform) -> Self {
        let axis = |axis: Vec3, long: f32| self.direction(on.rotation.rotate(axis) * long);
        Self {
            axes: [
                axis(Vec3::X, on.scale.x),
                axis(Vec3::Y, on.scale.y),
                axis(Vec3::Z, on.scale.z),
            ],
            at: self.point(on.translation.as_vec3()),
        }
    }

    /// What a matrix of four columns does.
    pub(crate) fn of_matrix(matrix: &[[f32; 4]; 4]) -> Self {
        let [x, y, z, at] = matrix.map(|[x, y, z, _]| Vec3::new(x, y, z));
        Self {
            axes: [x, y, z],
            at,
        }
    }

    /// Where something is here that stands on this one so.
    pub(crate) fn then(&self, on: &Self) -> Self {
        Self {
            axes: on.axes.map(|axis| self.direction(axis)),
            at: self.point(on.at),
        }
    }

    /// Whether right and left have changed places in it.
    pub(crate) fn is_mirrored(&self) -> bool {
        let [x, y, z] = self.axes;
        x.cross(y).dot(z) < 0.0
    }

    /// Which way a surface looks here that looks along `normal` on the node.
    pub(crate) fn normal(&self, normal: Vec3) -> Vec3 {
        let [x, y, z] = self.axes;
        let turned = y.cross(z) * normal.x + z.cross(x) * normal.y + x.cross(y) * normal.z;
        let turned = if self.is_mirrored() { -turned } else { turned };
        turned.normalize_or(Vec3::Y)
    }
}
