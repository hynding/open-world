//! The hall the score is played in.
//!
//! Eight ways of different lengths that lead into each other. What comes out of one goes round
//! again a little weaker and duller through all of them, so that no single echo stands out.

use super::SCORE_HZ;

/// How long each way is, in samples: no two have a length in common.
const WAYS: [usize; 8] = [743, 887, 1_049, 1_201, 1_373, 1_559, 1_747, 1_933];
/// How long it takes for what is played to be a thousandth as loud, in seconds.
const DIES_S: f32 = 2.6;
/// What of the sample before is left in each, which takes what is high first, 0 to 1.
const DULLS: f32 = 0.38;
/// How much of the hall is heard beside what is played.
const WET: f32 = 0.20;

pub(super) struct Hall {
    ways: [Way; 8],
}

struct Way {
    kept: Vec<f32>,
    at: usize,
    /// What is left of a sound after one time through.
    leaves: f32,
    was: f32,
}

impl Hall {
    pub(super) fn new() -> Self {
        Self {
            ways: WAYS.map(|long| Way {
                kept: vec![0.0; long],
                at: 0,
                leaves: 0.001_f32.powf(long as f32 / (DIES_S * SCORE_HZ as f32)),
                was: 0.0,
            }),
        }
    }

    /// Adds the hall to what is played, left and right.
    pub(super) fn fill(&mut self, out: &mut [[f32; 2]]) {
        for [left, right] in out {
            let heard = self.ways.each_mut().map(|way| {
                let out = way.kept.get(way.at).copied().unwrap_or(0.0);
                way.was = out + (way.was - out) * DULLS;
                way.was * way.leaves
            });
            // Each gets what the others give, and a quarter less of all: as much goes round as
            // went in.
            let all: f32 = heard.iter().sum::<f32>() * 0.25;
            for (index, (way, heard)) in self.ways.iter_mut().zip(heard).enumerate() {
                let played = if index % 2 == 0 { *left } else { *right };
                if let Some(slot) = way.kept.get_mut(way.at) {
                    *slot = played + heard - all;
                }
                way.at += 1;
                if way.at >= way.kept.len() {
                    way.at = 0;
                }
            }
            let [a, b, c, d, e, f, g, h] = heard;
            *left += (a - c + e - g) * WET;
            *right += (b - d + f - h) * WET;
        }
    }

    /// Lets everything in it die away at once.
    pub(super) fn hush(&mut self) {
        for way in &mut self.ways {
            way.kept.fill(0.0);
            way.was = 0.0;
        }
    }
}
