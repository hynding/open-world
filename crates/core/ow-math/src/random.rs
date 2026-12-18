//! Seeded random numbers.
//!
//! The simulation never reads randomness from the system, so that the same seed
//! replays the same world on every machine.

/// A small, fast, seedable generator (xoshiro256**), seeded through SplitMix64.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeededRng {
    state: [u64; 4],
}

impl SeededRng {
    /// Builds a generator from a seed. Equal seeds give equal sequences.
    pub fn new(seed: u64) -> Self {
        let mut mix = seed;
        let mut next = || {
            mix = mix.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = mix;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^ (z >> 31)
        };
        Self {
            state: [next(), next(), next(), next()],
        }
    }

    /// Derives an independent generator for a named sub-stream, such as one cell
    /// or one entity, without disturbing this one.
    pub fn fork(&self, stream: u64) -> Self {
        Self::new(
            self.state[0]
                ^ stream.wrapping_mul(0xD6E8_FEB8_6659_FD93)
                ^ self.state[3].rotate_left(17),
        )
    }

    /// The next 64 random bits.
    pub fn next_u64(&mut self) -> u64 {
        let result = self.state[1].wrapping_mul(5).rotate_left(7).wrapping_mul(9);
        let t = self.state[1] << 17;
        self.state[2] ^= self.state[0];
        self.state[3] ^= self.state[1];
        self.state[1] ^= self.state[2];
        self.state[0] ^= self.state[3];
        self.state[2] ^= t;
        self.state[3] = self.state[3].rotate_left(45);
        result
    }

    /// A uniform value in `0.0..1.0`.
    pub fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
    }

    /// A uniform value in `min..max`. Returns `min` when the range is empty.
    pub fn range(&mut self, min: f64, max: f64) -> f64 {
        if max > min {
            min + (max - min) * self.next_f64()
        } else {
            min
        }
    }

    /// A uniform index in `0..count`. Returns 0 when `count` is 0.
    pub fn index(&mut self, count: usize) -> usize {
        if count == 0 {
            0
        } else {
            (self.next_u64() % count as u64) as usize
        }
    }

    /// True with the given probability (0 to 1).
    pub fn chance(&mut self, probability: f64) -> bool {
        self.next_f64() < probability
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_same_sequence() {
        let mut a = SeededRng::new(42);
        let mut b = SeededRng::new(42);
        for _ in 0..100 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
        assert_ne!(SeededRng::new(1).next_u64(), SeededRng::new(2).next_u64());
    }

    #[test]
    fn floats_stay_in_range_and_cover_it() {
        let mut rng = SeededRng::new(9);
        let (mut low, mut high) = (1.0f64, 0.0f64);
        for _ in 0..10_000 {
            let v = rng.next_f64();
            assert!((0.0..1.0).contains(&v));
            low = low.min(v);
            high = high.max(v);
        }
        assert!(low < 0.01 && high > 0.99);
    }

    #[test]
    fn forks_differ_by_stream_and_leave_parent_untouched() {
        let parent = SeededRng::new(5);
        let before = parent.clone();
        assert_ne!(parent.fork(1).next_u64(), parent.fork(2).next_u64());
        assert_eq!(parent.fork(1).next_u64(), parent.fork(1).next_u64());
        assert_eq!(parent, before);
    }

    #[test]
    fn empty_ranges_are_safe() {
        let mut rng = SeededRng::new(3);
        assert_eq!(rng.range(2.0, 2.0), 2.0);
        assert_eq!(rng.index(0), 0);
        assert!(rng.index(7) < 7);
    }
}
