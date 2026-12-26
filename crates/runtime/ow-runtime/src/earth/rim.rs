//! The air as it is seen from above it: a thin blue band along the edge of the
//! Earth, where the sun is up there, and red where it is setting.

use ow_geo::MEAN_RADIUS_M;
use ow_math::{DVec3, smoothstep};
use ow_port_render::MeshData;

/// How high over the ground each line of the band is, in metres, and how much it
/// covers of what is behind it. The first is out of sight behind the Earth, whose
/// edge is not a circle everywhere.
const LINES: [(f64, f32); 6] = [
    (-60_000.0, 0.85),
    (8_000.0, 0.85),
    (22_000.0, 0.5),
    (45_000.0, 0.2),
    (75_000.0, 0.05),
    (110_000.0, 0.0),
];
/// Into how many parts it is cut round the Earth.
const ROUND: usize = 96;
/// Its colour by day and where the sun is on the horizon, linear as on screen.
const BY_DAY: [f32; 3] = [0.30, 0.56, 1.0];
const AT_DUSK: [f32; 3] = [1.0, 0.42, 0.16];
/// Between which heights of the sun it lights up, and turns blue, as sines.
const LIGHTS_BETWEEN: (f64, f64) = (-0.18, 0.06);
const BLUE_BETWEEN: (f64, f64) = (-0.06, 0.16);
/// How far the eye or the sun turns, in radians, before it is drawn anew, and the
/// same for how wide the Earth is seen.
const TURNS_RAD: f64 = 0.002;
const WIDER_RAD: f64 = 0.000_1;

/// From where, and in what sun, the band is seen.
#[derive(Debug, Clone, Copy)]
pub(super) struct RimFor {
    /// What is overhead.
    up: DVec3,
    /// The direction of the sun.
    sun: DVec3,
    /// How far the eye is from the middle of the Earth, in metres.
    from_middle_m: f64,
    /// How much of the air is under the eye, from 0 to 1.
    above: f32,
}

impl RimFor {
    /// From an eye in Earth-centred metres, under a sun in a direction, with a
    /// share of the air still over the eye.
    pub(super) fn new(eye: DVec3, sun: DVec3, air: f64) -> Self {
        Self {
            up: eye.normalize_or(DVec3::Z),
            sun,
            from_middle_m: eye.length(),
            above: (1.0 - air) as f32,
        }
    }

    /// The angle from straight down to a line so high over the ground, in metres,
    /// where it is seen edge on.
    fn angle_rad(&self, height_m: f64) -> f64 {
        ((MEAN_RADIUS_M + height_m) / self.from_middle_m)
            .min(1.0)
            .asin()
    }

    /// Whether the band is as good as the same from both.
    pub(super) fn is_like(&self, other: &Self) -> bool {
        self.up.distance(other.up) < TURNS_RAD
            && self.sun.distance(other.sun) < TURNS_RAD
            && (self.angle_rad(0.0) - other.angle_rad(0.0)).abs() < WIDER_RAD
            && (self.above - other.above).abs() < 0.02
    }

    /// The band on a sphere of 1 m round the eye, or an empty mesh in the air.
    pub(super) fn mesh(&self) -> MeshData {
        let mut mesh = MeshData::default();
        if self.above <= 0.0 {
            return mesh;
        }
        let east = DVec3::Z.cross(self.up).try_normalize().unwrap_or(DVec3::X);
        let north = self.up.cross(east);
        for corner in 0..ROUND {
            let turn = corner as f64 / ROUND as f64 * std::f64::consts::TAU;
            let aside = east * turn.cos() + north * turn.sin();
            // Where on the Earth that part of its edge is, and how high the sun
            // is there.
            let edge = self.angle_rad(0.0);
            let there = self.up * edge.sin() + aside * edge.cos();
            let sun = there.dot(self.sun);
            let lit = smoothstep(LIGHTS_BETWEEN.0, LIGHTS_BETWEEN.1, sun) as f32;
            let blue = smoothstep(BLUE_BETWEEN.0, BLUE_BETWEEN.1, sun) as f32;
            let [r, g, b] = [0, 1, 2].map(|at| AT_DUSK[at] + (BY_DAY[at] - AT_DUSK[at]) * blue);
            for (height_m, covers) in LINES {
                let angle = self.angle_rad(height_m);
                let toward = (aside * angle.sin() - self.up * angle.cos()).as_vec3();
                mesh.positions.push([toward.x, toward.y, toward.z]);
                mesh.normals.push([toward.x, toward.y, toward.z]);
                mesh.colors.push([r, g, b, covers * lit * self.above]);
            }
        }
        let lines = LINES.len() as u32;
        for corner in 0..ROUND as u32 {
            let next = (corner + 1) % ROUND as u32;
            for line in 0..lines - 1 {
                let (here, there) = (corner * lines + line, next * lines + line);
                mesh.indices
                    .extend([here, there, there + 1, here, there + 1, here + 1]);
            }
        }
        mesh
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_edge_of_the_earth_is_blue_by_day_red_at_dusk_and_dark_by_night() {
        // From far over the equator, with the sun to one side.
        let seen = RimFor::new(DVec3::Y * 4.0 * MEAN_RADIUS_M, DVec3::X, 0.0);
        let mesh = seen.mesh();
        let brightest = |towards: DVec3| {
            let towards = towards.as_vec3();
            mesh.positions
                .iter()
                .zip(&mesh.colors)
                .filter(|(at, color)| {
                    let across = at[0] * towards.x + at[2] * towards.z;
                    let out = at[0].hypot(at[2]);
                    across > out * 0.998 && color[3] >= 0.0
                })
                .map(|(_, color)| *color)
                .max_by(|a, b| a[3].total_cmp(&b[3]))
                .unwrap()
        };
        let (day, night) = (brightest(DVec3::X), brightest(DVec3::X * -1.0));
        let dusk = brightest(DVec3::Z);
        assert!(day[3] > 0.8 && day[2] > day[0] * 2.0, "{day:?}");
        assert!(dusk[3] > 0.3 && dusk[0] > dusk[2], "{dusk:?}");
        assert!(night[3] < 0.01, "{night:?}");
        // It is a little wider than the Earth is.
        let widest = mesh
            .positions
            .iter()
            .map(|at| f64::from(at[0].hypot(at[2])))
            .fold(0.0, f64::max);
        assert!((widest / 0.25 - 1.0 - 110.0 / 6_371.0).abs() < 0.002);
        // On the ground there is none.
        let below = RimFor::new(DVec3::Y * MEAN_RADIUS_M, DVec3::X, 1.0);
        assert!(below.mesh().indices.is_empty());
    }
}
