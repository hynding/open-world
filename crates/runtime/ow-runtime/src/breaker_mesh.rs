//! How a breaking wave is drawn: a long ridge of water with a gentle back, a
//! steep hollow face, foam along its crest and white water at its foot.

use ow_math::{SeededRng, Vec3};
use ow_port_render::MeshData;

/// How many lengths a ridge is made of from end to end.
const LENGTHS: usize = 56;
/// The colours of foam and of the thin water near the crest that light
/// shines through, as linear red, green, blue and alpha.
const FOAM: [f32; 4] = [0.82, 0.88, 0.9, 1.0];
const THIN: [f32; 4] = [0.1, 0.34, 0.33, 1.0];
/// How much of its length a ridge takes to rise at each end.
const RISES: f32 = 0.22;
/// How uneven the crest is, as a share of its height.
const UNEVEN: f32 = 0.16;
/// The seed of the unevenness, which is the same for every wave.
const SEED: u64 = 0xB4EA;

/// How a place on the way over a ridge is made, from its back to its front:
/// how far along it is, how high, and how much of it is thin water and how
/// much foam, each 0 to 1. The front is at -0.5.
const PROFILE: [(f32, f32, f32, f32); 10] = [
    (0.5, 0.0, 0.0, 0.0),
    (0.3, 0.2, 0.0, 0.0),
    (0.12, 0.58, 0.0, 0.0),
    (0.0, 0.9, 0.3, 0.25),
    (-0.09, 1.0, 0.2, 1.0),
    (-0.15, 0.9, 0.5, 0.9),
    (-0.13, 0.62, 0.9, 0.05),
    (-0.18, 0.3, 0.35, 0.0),
    (-0.3, 0.1, 0.0, 0.75),
    (-0.5, 0.0, 0.0, 1.0),
];

fn mix(from: [f32; 4], to: [f32; 4], share: f32) -> [f32; 4] {
    [0, 1, 2, 3].map(|channel: usize| from[channel] + (to[channel] - from[channel]) * share)
}

/// A wave one metre long, high and thick round the origin that comes
/// toward -Z, its water of a colour.
pub(crate) fn breaker_mesh(water: [f32; 4]) -> MeshData {
    let mut rng = SeededRng::new(SEED);
    let mut mesh = MeshData::default();
    let row = PROFILE.len();
    let mut last = 0.0;
    for step in 0..=LENGTHS {
        let along = step as f32 / LENGTHS as f32;
        let end = (along.min(1.0 - along) / RISES).min(1.0);
        let rises = end * end * (3.0 - 2.0 * end);
        // Uneven, but no two places next to each other very different.
        last = last * 0.6 + rng.next_f64() as f32 * 0.4;
        let high = rises * (1.0 - UNEVEN * last);
        let foams = 0.55 + 0.9 * last;
        for (out, up, thin, foam) in PROFILE {
            // The front runs ahead where the wave is highest.
            let z = out * (0.55 + 0.45 * rises) + if up == 0.0 { 0.0 } else { 0.05 * (last - 0.5) };
            mesh.positions.push([along - 0.5, up * high - 0.5, z]);
            let color = mix(water, THIN, thin * rises);
            mesh.colors.push(mix(color, FOAM, (foam * foams).min(1.0)));
        }
    }
    for step in 0..LENGTHS {
        for place in 0..row - 1 {
            let at = |along: usize, over: usize| ((step + along) * row + place + over) as u32;
            mesh.indices
                .extend([at(0, 0), at(1, 0), at(1, 1), at(0, 0), at(1, 1), at(0, 1)]);
        }
    }
    let mut normals = vec![Vec3::ZERO; mesh.positions.len()];
    for triangle in mesh.indices.chunks(3) {
        let [a, b, c] = [0, 1, 2].map(|i| Vec3::from_array(mesh.positions[triangle[i] as usize]));
        let across = (b - a).cross(c - a);
        for corner in triangle {
            normals[*corner as usize] += across;
        }
    }
    mesh.normals = normals
        .into_iter()
        .map(|normal| normal.normalize_or(Vec3::Y).to_array())
        .collect();
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_breaker_fills_its_box_with_its_steep_side_ahead() {
        let mesh = breaker_mesh([0.02, 0.09, 0.11, 1.0]);
        mesh.validate().unwrap();
        for at in &mesh.positions {
            assert!(at.iter().all(|way| (-0.53..=0.53).contains(way)), "{at:?}");
        }
        let highest = mesh
            .positions
            .iter()
            .copied()
            .max_by(|a, b| a[1].total_cmp(&b[1]))
            .unwrap();
        assert!(highest[1] > 0.3 && highest[2] < 0.0, "{highest:?}");
        // The ends run out into the sea.
        assert!(
            mesh.positions[..PROFILE.len()]
                .iter()
                .all(|at| at[1] == -0.5)
        );
        // It is seen from above, from behind and from ahead.
        let faces = |way: Vec3| {
            let normals = mesh.normals.iter();
            normals
                .filter(|normal| Vec3::from_array(**normal).dot(way) > 0.5)
                .count()
        };
        assert!(faces(Vec3::Y) > 100 && faces(-Vec3::Z) > 50 && faces(Vec3::Z) > 50);
    }
}
