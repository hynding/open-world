//! How a mesh is laid out in graphics memory.
//!
//! The adapters and those who keep to a budget both go by what is worked out here, so what is
//! counted is what is taken.

use crate::MeshData;

/// How far outside a picture a texture coordinate may be by rounding and still count as in it.
const UV_SLACK: f32 = 1e-4;
/// How many steps a number of 16 bits has from the middle of its range to either end.
const STEPS_OF_HALF: f32 = 32_767.0;
/// How far from one of the four values that two bits have an opacity may be, as a share.
const ALPHA_SLACK: f32 = 1e-3;

/// The nearest whole number to one that is not below zero. A browser has no instruction for
/// [`f32::round`], and a mesh has many thousands of colours.
fn nearest(value: f32) -> u32 {
    let whole = value as u32;
    whole + u32::from(value - whole as f32 >= 0.5)
}

/// How the colours of a mesh are laid out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorPacking {
    /// There are none.
    None,
    /// Ten bits each for red, green and blue and two for the opacity: 4 bytes.
    TenBits,
    /// Four small floating-point numbers, for what is brighter than 1 or has an opacity
    /// between those that two bits have: 8 bytes.
    Halves,
}

/// The layout of a mesh in graphics memory: the smallest that shows it as it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MeshPacking {
    /// Positions take 8 bytes, as shares of the box around the mesh, and not 12.
    pub packs_positions: bool,
    /// Texture coordinates take 4 bytes, since all lie within one picture, and not 8. None
    /// when there are none.
    pub packs_uvs: Option<bool>,
    /// The colours.
    pub colors: ColorPacking,
    /// Indices take 2 bytes and not 4.
    pub has_short_indices: bool,
}

impl MeshPacking {
    /// The most vertices a mesh may have for its indices to take 2 bytes each.
    pub const MOST_FOR_SHORT_INDICES: usize = 65_535;

    /// The layout of `mesh` when no vertex may be moved farther than `within_m` along any
    /// axis, in metres. Zero keeps every position as it is.
    pub fn of(mesh: &MeshData, within_m: f32) -> Self {
        let packs_positions = within_m > 0.0
            && mesh.bounds().is_some_and(|bounds| {
                // To the nearest step, which is half of one away at most.
                let half = (bounds.max - bounds.min) * 0.5;
                half.x.max(half.y).max(half.z) / STEPS_OF_HALF * 0.5 <= within_m
            });
        let packs_uvs = (!mesh.uvs.is_empty()).then(|| {
            let in_picture = -UV_SLACK..=1.0 + UV_SLACK;
            (mesh.uvs.iter().flatten()).all(|side| in_picture.contains(side))
        });
        let fits = |[red, green, blue, alpha]: &[f32; 4]| {
            let thirds = alpha * 3.0;
            [red, green, blue, alpha]
                .iter()
                .all(|channel| (0.0..=1.0).contains(*channel))
                && (thirds - nearest(thirds) as f32).abs() <= ALPHA_SLACK
        };
        Self {
            packs_positions,
            packs_uvs,
            colors: if mesh.colors.is_empty() {
                ColorPacking::None
            } else if mesh.colors.iter().all(fits) {
                ColorPacking::TenBits
            } else {
                ColorPacking::Halves
            },
            has_short_indices: mesh.positions.len() <= Self::MOST_FOR_SHORT_INDICES,
        }
    }

    /// How many bytes a vertex takes. A normal always takes 4.
    pub fn bytes_per_vertex(&self) -> u64 {
        let position = if self.packs_positions { 8 } else { 12 };
        let uv = match self.packs_uvs {
            None => 0,
            Some(true) => 4,
            Some(false) => 8,
        };
        let color = match self.colors {
            ColorPacking::None => 0,
            ColorPacking::TenBits => 4,
            ColorPacking::Halves => 8,
        };
        position + 4 + uv + color
    }

    /// How many bytes a mesh laid out so takes, by how many vertices and indices it has.
    pub fn bytes(&self, vertices: usize, indices: usize) -> u64 {
        let index = if self.has_short_indices { 2 } else { 4 };
        vertices as u64 * self.bytes_per_vertex() + indices as u64 * index
    }
}

impl MeshData {
    /// How many bytes of graphics memory the mesh takes when no vertex may be moved farther
    /// than `within_m`, in metres.
    pub fn packed_bytes(&self, within_m: f32) -> u64 {
        MeshPacking::of(self, within_m).bytes(self.positions.len(), self.indices.len())
    }
}

/// A linear colour in ten bits for each of red, green and blue, the red lowest, and two for the
/// opacity.
pub fn ten_bits([red, green, blue, alpha]: [f32; 4]) -> u32 {
    let steps = |value: f32, most: f32| nearest(value.clamp(0.0, 1.0) * most);
    steps(red, 1023.0)
        | steps(green, 1023.0) << 10
        | steps(blue, 1023.0) << 20
        | steps(alpha, 3.0) << 30
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wall(across_m: f32) -> MeshData {
        MeshData {
            positions: vec![[0.0, 0.0, 0.0], [across_m, 0.0, 0.0], [0.0, 2.0, 0.0]],
            normals: vec![[0.0, 0.0, 1.0]; 3],
            uvs: vec![[0.0, 0.0], [1.0 + 1e-6, 0.0], [0.0, 1.0]],
            colors: vec![[0.2, 0.4, 0.9, 1.0]; 3],
            indices: vec![0, 1, 2],
        }
    }

    #[test]
    fn a_mesh_takes_as_little_as_shows_it() {
        // A kilometre in 65,534 steps is 15 millimetres each.
        let near = MeshPacking::of(&wall(1000.0), 0.007);
        assert!(!near.packs_positions);
        assert_eq!(near.bytes_per_vertex(), 12 + 4 + 4 + 4);
        let far = MeshPacking::of(&wall(1000.0), 0.008);
        assert!(far.packs_positions);
        assert_eq!(
            wall(1000.0).packed_bytes(0.008),
            3 * (8 + 4 + 4 + 4) + 3 * 2
        );
        assert!(!MeshPacking::of(&wall(1.0), 0.0).packs_positions);
    }

    #[test]
    fn what_ten_bits_do_not_hold_takes_more() {
        let colored = |color: [f32; 4]| {
            let mesh = MeshData {
                colors: vec![[0.1, 0.1, 0.1, 1.0], color, [0.0; 4]],
                ..wall(1.0)
            };
            MeshPacking::of(&mesh, 0.0).colors
        };
        assert_eq!(colored([1.0, 1.0, 1.0, 1.0]), ColorPacking::TenBits);
        assert_eq!(colored([1.5, 1.0, 1.0, 1.0]), ColorPacking::Halves);
        assert_eq!(colored([1.0, 1.0, 1.0, 0.5]), ColorPacking::Halves);
        let mut metres = wall(1.0);
        metres.uvs[1] = [40.0, 0.0];
        assert_eq!(MeshPacking::of(&metres, 0.0).packs_uvs, Some(false));
        assert_eq!(
            MeshPacking::of(&MeshData::default(), 1.0).colors,
            ColorPacking::None
        );
    }

    #[test]
    fn many_vertices_need_long_indices() {
        let mut mesh = wall(1.0);
        mesh.positions.resize(65_536, [0.0; 3]);
        assert!(!MeshPacking::of(&mesh, 0.0).has_short_indices);
    }

    #[test]
    fn ten_bits_are_laid_out_from_the_red_up() {
        assert_eq!(ten_bits([1.0, 0.0, 0.0, 0.0]), 1023);
        assert_eq!(ten_bits([0.0, 1.0, 0.0, 1.0]), 1023 << 10 | 3 << 30);
        assert_eq!(ten_bits([0.0, 0.0, 2.0, 0.0]), 1023 << 20);
    }
}
