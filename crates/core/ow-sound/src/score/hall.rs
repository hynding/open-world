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
        let mut rest = out;
        while !rest.is_empty() {
            // As far as no way comes round to its beginning.
            let many = (self.ways.iter())
                .map(|way| way.kept.len() - way.at)
                .fold(rest.len(), usize::min);
            let (now, after) = rest.split_at_mut(many);
            self.go_on(now);
            rest = after;
        }
    }

    /// The same for as many samples as no way comes round in.
    fn go_on(&mut self, out: &mut [[f32; 2]]) {
        let many = out.len();
        let leaves = self.ways.each_ref().map(|way| way.leaves);
        let mut was = self.ways.each_ref().map(|way| way.was);
        let mut kept = self.ways.each_mut().map(|way| {
            let from = way.at;
            way.at = if from + many >= way.kept.len() {
                0
            } else {
                from + many
            };
            way.kept.get_mut(from..from + many).unwrap_or_default()
        });
        for (index, [left, right]) in out.iter_mut().enumerate() {
            let mut heard = [0.0; 8];
            for (((heard, was), kept), leaves) in
                heard.iter_mut().zip(&mut was).zip(&kept).zip(leaves)
            {
                let out = kept.get(index).copied().unwrap_or(0.0);
                *was = out + (*was - out) * DULLS;
                *heard = *was * leaves;
            }
            // Each gets what the others give, and a quarter less of all: as much goes round as
            // went in.
            let all: f32 = heard.iter().sum::<f32>() * 0.25;
            let played = [*left, *right, *left, *right, *left, *right, *left, *right];
            for ((kept, heard), played) in kept.iter_mut().zip(heard).zip(played) {
                if let Some(slot) = kept.get_mut(index) {
                    *slot = played + heard - all;
                }
            }
            let [a, b, c, d, e, f, g, h] = heard;
            *left += (a - c + e - g) * WET;
            *right += (b - d + f - h) * WET;
        }
        for (way, was) in self.ways.iter_mut().zip(was) {
            way.was = was;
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
