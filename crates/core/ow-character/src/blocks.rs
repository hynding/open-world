//! Blocks on level ground to try movement on: a town as simple as can be.

use crate::motor::{Blocked, Ground, Surroundings};
use ow_math::{DVec3, Vec3};

const RADIUS_M: f64 = 0.3;
const STEP_M: f64 = 0.4;
const TALL_M: f64 = 1.8;

/// A solid block with upright sides, in metres.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Block {
    /// Where it begins and ends to the east and to the south.
    east: (f64, f64),
    south: (f64, f64),
    /// How high its underside and its top are.
    high: (f64, f64),
}

impl Block {
    pub(crate) fn on_the_ground(east: (f64, f64), south: (f64, f64), top_m: f64) -> Self {
        Self {
            east,
            south,
            high: (0.0, top_m),
        }
    }

    /// The same block with nothing under `from_m`, in metres.
    pub(crate) fn from(mut self, from_m: f64) -> Self {
        self.high.0 = from_m;
        self
    }

    /// The way from a place to the nearest of the block, level.
    fn way_to(&self, at: DVec3) -> DVec3 {
        let near = |at: f64, (from, to): (f64, f64)| at.clamp(from, to) - at;
        DVec3::new(near(at.x, self.east), 0.0, near(at.z, self.south))
    }
}

/// Level ground at 0 with blocks on it.
pub(crate) struct Blocks(pub(crate) Vec<Block>);

impl Surroundings for Blocks {
    fn ground(&self, east_m: f64, south_m: f64, below_m: f64) -> Option<Ground> {
        let at = DVec3::new(east_m, 0.0, south_m);
        let height_m = self
            .0
            .iter()
            .filter(|block| block.way_to(at).length() <= 0.0 && block.high.0 < below_m)
            .map(|block| block.high.1.min(below_m))
            .fold(0.0, f64::max);
        Some(Ground {
            height_m,
            normal: Vec3::Y,
        })
    }

    fn water_m(&self, _: f64, _: f64) -> Option<f64> {
        None
    }

    fn sweep(&self, feet: DVec3, motion: DVec3) -> Option<Blocked> {
        self.sweep_low(feet, motion, TALL_M)
    }

    fn sweep_low(&self, feet: DVec3, motion: DVec3, height_m: f64) -> Option<Blocked> {
        let far_m = motion.length();
        let way = motion.try_normalize()?;
        let meets =
            |block: &&Block| feet.y + STEP_M < block.high.1 && feet.y + height_m > block.high.0;
        let hit = |block: &Block| {
            let mut gone_m = 0.0;
            for _ in 0..200 {
                let to = block.way_to(feet + way * gone_m);
                let gap_m = to.length() - RADIUS_M;
                if gap_m < 1e-6 {
                    let normal = to.try_normalize()? * -1.0;
                    return (normal.dot(way) < -1e-6).then(|| Blocked {
                        distance_m: gone_m,
                        normal: normal.as_vec3(),
                    });
                }
                gone_m += gap_m;
                if gone_m > far_m {
                    return None;
                }
            }
            None
        };
        self.0
            .iter()
            .filter(meets)
            .filter_map(hit)
            .min_by(|a, b| a.distance_m.total_cmp(&b.distance_m))
    }
}
