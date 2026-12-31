//! The picture on the screen of a game: a dark flat with a tile for every cell that is lit.

use crate::car_mesh::push_face;
use ow_games::{SCREEN_HIGH, SCREEN_WIDE, ScreenTint};
use ow_math::Vec3;
use ow_port_render::MeshData;
use ow_session::SCREEN_BYTES;

const _: () = assert!(SCREEN_BYTES * 2 == SCREEN_WIDE * SCREEN_HIGH);

/// How much of a cell its tile covers each way, and how far before the dark it is, in metres.
const COVERS: f32 = 0.88;
const BEFORE_M: f32 = 0.003;

/// The colour of a tint as linear red, green, blue and alpha.
fn color_of(tint: ScreenTint) -> [f32; 4] {
    match tint {
        ScreenTint::Dark => [0.006, 0.008, 0.02, 1.0],
        ScreenTint::White => [0.9, 0.9, 0.85, 1.0],
        ScreenTint::Red => [0.9, 0.05, 0.04, 1.0],
        ScreenTint::Orange => [0.95, 0.32, 0.03, 1.0],
        ScreenTint::Yellow => [0.95, 0.75, 0.06, 1.0],
        ScreenTint::Green => [0.06, 0.7, 0.12, 1.0],
        ScreenTint::Cyan => [0.06, 0.65, 0.85, 1.0],
        ScreenTint::Blue => [0.08, 0.16, 0.9, 1.0],
    }
}

/// A screen that looks towards +Z about its middle, so wide and high in metres. The cells are
/// those of [`ow_session::Appearance::Screen`].
pub(crate) fn screen_mesh(cells: &[u8; SCREEN_BYTES], [wide, high]: [f32; 2]) -> MeshData {
    let mut mesh = MeshData::default();
    let mut flat = |x: f32, y: f32, z: f32, half: (f32, f32), color: [f32; 4]| {
        let at = |right: f32, up: f32| Vec3::new(x + right * half.0, y + up * half.1, z);
        push_face(
            &mut mesh,
            [at(-1.0, -1.0), at(1.0, -1.0), at(1.0, 1.0), at(-1.0, 1.0)],
            color,
        );
    };
    let dark = color_of(ScreenTint::Dark);
    flat(0.0, 0.0, 0.0, (wide * 0.5, high * 0.5), dark);
    let cell = (wide / SCREEN_WIDE as f32, high / SCREEN_HIGH as f32);
    for index in 0..SCREEN_WIDE * SCREEN_HIGH {
        let pair = cells.get(index / 2).copied().unwrap_or(0);
        let number = if index % 2 == 0 { pair & 15 } else { pair >> 4 };
        let tint = ScreenTint::ALL.get(usize::from(number)).copied();
        let Some(tint) = tint.filter(|tint| *tint != ScreenTint::Dark) else {
            continue;
        };
        let (across, down) = (index % SCREEN_WIDE, index / SCREEN_WIDE);
        let x = (across as f32 + 0.5) * cell.0 - wide * 0.5;
        let y = high * 0.5 - (down as f32 + 0.5) * cell.1;
        let half = (cell.0 * 0.5 * COVERS, cell.1 * 0.5 * COVERS);
        flat(x, y, BEFORE_M, half, color_of(tint));
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lit_cell_is_where_it_says_and_looks_ahead() {
        let mut cells = [0; SCREEN_BYTES];
        // The second cell of the first row, and the last of the last.
        cells[0] = (ScreenTint::Red as u8) << 4;
        cells[SCREEN_BYTES - 1] = (ScreenTint::Blue as u8) << 4;
        let mesh = screen_mesh(&cells, [0.4, 0.28]);
        assert_eq!(mesh.positions.len(), 3 * 4);
        let middle = |face: usize| {
            let corners = &mesh.positions[face * 4..face * 4 + 4];
            let sum = |axis: usize| corners.iter().map(|at| at[axis]).sum::<f32>() / 4.0;
            (sum(0), sum(1))
        };
        let (x, y) = middle(1);
        assert!(
            (x + 0.17).abs() < 1e-4 && (y - 0.13).abs() < 1e-4,
            "{x} {y}"
        );
        let (x, y) = middle(2);
        assert!(
            (x - 0.19).abs() < 1e-4 && (y + 0.13).abs() < 1e-4,
            "{x} {y}"
        );
        assert!(mesh.normals.iter().all(|normal| normal[2] > 0.99));
        assert_eq!(mesh.colors[4], color_of(ScreenTint::Red));
    }
}
