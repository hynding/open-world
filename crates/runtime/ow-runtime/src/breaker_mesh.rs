//! How a breaking wave is drawn: a long ridge of water with a gentle back, a
//! steep hollow face, foam along its crest and white water at its foot.

use ow_math::{SeededRng, Vec3};
use ow_port_render::MeshData;

/// How many lengths a ridge is made of from end to end.
const LENGTHS: usize = 160;
/// The colours of foam and of the thin water near the crest that light
/// shines through, as linear red, green, blue and alpha.
const FOAM: [f32; 4] = [0.95, 0.98, 0.99, 1.0];
const THIN: [f32; 4] = [0.1, 0.34, 0.33, 1.0];
/// How much of its length a ridge takes to rise at each end.
const RISES: f32 = 0.22;
/// How uneven the crest is, as a share of its height.
const UNEVEN: f32 = 0.16;
/// How uneven the foam is, as a share of it, and how much of the crest foams
/// before the wave has broken.
const PATCHY: f32 = 0.4;
const CAPPED: f32 = 0.9;
/// How bright the red of water is that has all turned white.
const WHITE_WATER_RED: f32 = 0.6;
/// The colour of the sea that shows between the foam of white water, as
/// linear red, green, blue and alpha.
const BETWEEN: [f32; 4] = [0.05, 0.16, 0.18, 1.0];
/// How far over a wave the light of its foam lies, as a share of its height.
const GLOW_OVER: f32 = 0.012;
/// How many rows there are from one place of the profile to the next.
const ROWS_BETWEEN: usize = 3;
/// The seed of the unevenness, which is the same for every wave.
const SEED: u64 = 0xB4EA;

/// How a place on the way over a ridge is made, from its back to its front:
/// how far along it is, how high, how much of it is thin water and how
/// much foam, each 0 to 1, and how far under the sea it lies, in heights of the
/// wave: both feet go down through the water, which hides them bit by bit, for an
/// edge that lay just under it was seen as a straight line. The front is at -0.5.
const PROFILE: [Place; 10] = [
    (0.5, 0.0, 0.0, 0.0, 1.9),
    (0.34, 0.1, 0.0, 0.0, 0.5),
    (0.16, 0.5, 0.0, 0.0, 0.0),
    (0.0, 0.9, 0.3, 0.25, 0.0),
    (-0.09, 1.0, 0.2, 1.0, 0.0),
    (-0.15, 0.9, 0.5, 0.9, 0.0),
    (-0.13, 0.62, 0.9, 0.05, 0.0),
    (-0.18, 0.3, 0.35, 0.0, 0.0),
    (-0.3, 0.1, 0.0, 0.75, 0.5),
    (-0.5, 0.0, 0.0, 1.0, 1.9),
];
/// Where the feet of a wave that has not broken are, at the front and at the back, and how far out
/// they go for each height of the wave they are under the sea. They fall nearly straight, for
/// where a foot comes to the floor its water ends in a line, which is to lie under the wave.
const FEET: [f32; 2] = [-0.18, 0.3];
const FEET_LEAN: f32 = 0.03;
/// What is under the sea is seen through its clear water, where a wall of blue would look like a
/// sheet that ends on the floor. So it turns to the colour of the floor, wet sand as linear red,
/// green, blue and alpha, and has done so this many heights of the wave under the sea.
const FLOOR: [f32; 4] = [0.27, 0.21, 0.135, 1.0];
const FLOOR_BY: f32 = 0.9;
/// How far under the sea all of a ridge goes at its two ends, in heights of the wave.
const ENDS_UNDER: f32 = 1.2;

/// One place of the profile.
type Place = (f32, f32, f32, f32, f32);

fn mix(from: [f32; 4], to: [f32; 4], share: f32) -> [f32; 4] {
    [0, 1, 2, 3].map(|channel: usize| from[channel] + (to[channel] - from[channel]) * share)
}

/// The profile with rows between its places.
fn finer() -> Vec<Place> {
    let mut rows = Vec::with_capacity(PROFILE.len() * ROWS_BETWEEN);
    for pair in PROFILE.windows(2) {
        let &[a, b] = pair else { continue };
        for step in 0..ROWS_BETWEEN {
            let share = step as f32 / ROWS_BETWEEN as f32;
            let part = |from: f32, to: f32| from + (to - from) * share;
            rows.push((
                part(a.0, b.0),
                part(a.1, b.1),
                part(a.2, b.2),
                part(a.3, b.3),
                part(a.4, b.4),
            ));
        }
    }
    rows.extend(PROFILE.last());
    rows
}

/// The foam of the same wave alone, as light of a colour over it: each place is
/// as opaque as it is white.
pub(crate) fn breaker_glow_mesh(water: [f32; 4], light: [f32; 3]) -> MeshData {
    let mut mesh = breaker_mesh(water);
    let [r, g, b] = light;
    for (color, position) in mesh.colors.iter_mut().zip(&mut mesh.positions) {
        let white = (color[0] / FOAM[0]).clamp(0.0, 1.0);
        let is_over = position[1] >= -0.5;
        *color = [r, g, b, if is_over { white * white } else { 0.0 }];
        // Just over the water it lies on.
        position[1] += GLOW_OVER;
    }
    mesh
}

/// A wave one metre long, high and thick round the origin that comes
/// toward -Z, its water of a colour.
pub(crate) fn breaker_mesh(water: [f32; 4]) -> MeshData {
    let mut rng = SeededRng::new(SEED);
    let mut mesh = MeshData::default();
    let profile = finer();
    let row = profile.len();
    let broken = (water[0] / WHITE_WATER_RED).clamp(0.0, 1.0);
    let foaming = CAPPED + (1.0 - CAPPED) * broken;
    let mut last = 0.0;
    let mut under_sea = Vec::new();
    for step in 0..=LENGTHS {
        let along = step as f32 / LENGTHS as f32;
        let end = (along.min(1.0 - along) / RISES).min(1.0);
        let rises = end * end * (3.0 - 2.0 * end);
        // Uneven, but no two places next to each other very different.
        last = last * 0.6 + rng.next_f64() as f32 * 0.4;
        let high = rises * (1.0 - UNEVEN * last);
        let foams = 0.55 + 0.9 * last;
        for &(out, up, thin, foam, under) in &profile {
            let foot = if out < 0.0 {
                FEET[0] - FEET_LEAN * under
            } else {
                FEET[1] + FEET_LEAN * under
            };
            // Broken water spreads over the sea before it.
            let out = if under > 0.0 {
                foot + (out - foot) * broken
            } else {
                out
            };
            // The front runs ahead where the wave is highest.
            let z = out * (0.55 + 0.45 * rises) + if up == 0.0 { 0.0 } else { 0.05 * (last - 0.5) };
            // Nothing is white at its foot until it has broken.
            let foaming = if up < 0.2 { broken } else { foaming };
            let patch = 1.0 - PATCHY * rng.next_f64() as f32;
            // White water is all lumps.
            let lump = up * (1.0 - 0.25 * broken * (1.0 - patch));
            // Broken water runs over the sea in front of it.
            let under = (under * (1.0 - broken)).max(ENDS_UNDER * (1.0 - rises));
            let up_from_sea = lump * high - under;
            let like_the_floor = (-up_from_sea / FLOOR_BY).clamp(0.0, 1.0) * (1.0 - broken);
            under_sea.push(like_the_floor);
            mesh.positions.push([along - 0.5, up_from_sea - 0.5, z]);
            // White water is foam with the sea between.
            let own = mix(water, BETWEEN, broken * rng.next_f64() as f32);
            let color = mix(own, THIN, thin * rises * (1.0 - broken));
            let color = mix(color, FOAM, (foam * foams * foaming * patch).min(1.0));
            mesh.colors.push(mix(color, FLOOR, like_the_floor));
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
        .zip(under_sea)
        .map(|(normal, like_the_floor)| {
            // The light lies on it as on the floor.
            let normal = normal.normalize_or(Vec3::Y);
            let normal = normal + (Vec3::Y - normal) * like_the_floor;
            normal.normalize_or(Vec3::Y).to_array()
        })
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
            let [along, up, out] = *at;
            assert!([along, out].iter().all(|way| (-0.53..=0.53).contains(way)));
            assert!((-2.5..=0.53).contains(&up), "{at:?}");
        }
        // What is under the sea lies under the wave, and not ahead of it.
        for [_, up, out] in &mesh.positions {
            assert!(*up > -1.0 || (-0.27..0.4).contains(out), "{up} {out}");
        }
        // Neither foot is an edge that lies on the water.
        for row in mesh.positions.chunks(finer().len()) {
            let feet = [row.first().unwrap(), row.last().unwrap()];
            assert!(feet.iter().all(|foot| foot[1] < -1.5), "{feet:?}");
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
            mesh.positions[..finer().len()]
                .iter()
                .all(|at| at[1] < -1.0)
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
