//! How many of the screen's dots a scene is drawn with.

/// The share of its dots along each side that a picture keeps when the device cannot keep up at
/// all.
const LEAST_SHARE: f64 = 0.6;
/// How many times coarser than the tier's own the detail is when the share begins to fall, and
/// when it is at its least: after far things have lost some of their detail and before the
/// shadows go.
const FALLS_FROM_SCALE: f64 = 1.4;
const FALLS_TO_SCALE: f64 = 2.8;
/// How many steps a whole share has, so that pictures are not made anew all the time.
const STEPS: f64 = 10.0;
/// How much of a step past the next one it takes to go there, so that it does not go back and
/// forth between two.
const HOLDS_FOR: f64 = 0.75;

/// Chooses the share of a screen's dots along each side that a scene is drawn with: all of them
/// if the device can, fewer on a screen with more than its tier is meant for, and fewer still
/// while it cannot keep up.
#[derive(Debug, Clone, PartialEq)]
pub struct Resolution {
    /// The share there is for want of time, from [`LEAST_SHARE`] to 1.
    for_time: f64,
}

impl Default for Resolution {
    fn default() -> Self {
        Self { for_time: 1.0 }
    }
}

impl Resolution {
    /// The share for a screen of so many dots across and down, where the tier draws `most_px` of
    /// them at most, when `error_scale` is what [`Governor::frame`](crate::Governor::frame) gave.
    pub fn share(&mut self, [wide_px, high_px]: [u32; 2], most_px: f64, error_scale: f64) -> f64 {
        let behind = (error_scale - FALLS_FROM_SCALE) / (FALLS_TO_SCALE - FALLS_FROM_SCALE);
        let wanted = 1.0 - (1.0 - LEAST_SHARE) * behind.clamp(0.0, 1.0);
        let is_end = wanted >= 1.0 || wanted <= LEAST_SHARE;
        if is_end || (wanted - self.for_time).abs() * STEPS > HOLDS_FOR {
            self.for_time = ((wanted * STEPS).round() / STEPS).clamp(LEAST_SHARE, 1.0);
        }
        let dots = f64::from(wide_px) * f64::from(high_px);
        let fits = (most_px / dots.max(1.0)).sqrt().min(1.0);
        fits * self.for_time
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HD: [u32; 2] = [1920, 1080];
    const PLENTY: f64 = 1e8;

    #[test]
    fn a_device_that_keeps_up_draws_every_dot_its_tier_allows() {
        let mut resolution = Resolution::default();
        assert_eq!(resolution.share(HD, PLENTY, 1.0), 1.0);
        assert_eq!(resolution.share(HD, PLENTY, 1.3), 1.0);
        let share = resolution.share([3840, 2160], 1920.0 * 1080.0, 1.0);
        assert!((share - 0.5).abs() < 1e-9, "{share}");
        assert_eq!(resolution.share([0, 0], 1.0, 1.0), 1.0);
    }

    #[test]
    fn it_falls_in_steps_while_the_device_is_behind_and_comes_back() {
        let mut resolution = Resolution::default();
        let mut shares = Vec::new();
        for step in 0..=300 {
            let share = resolution.share(HD, PLENTY, 1.0 + f64::from(step) * 0.01);
            if shares.last() != Some(&share) {
                shares.push(share);
            }
        }
        assert!(
            shares.windows(2).all(|pair| pair[1] < pair[0]),
            "{shares:?}"
        );
        assert!((3..=6).contains(&shares.len()), "{shares:?}");
        assert_eq!(shares.last(), Some(&LEAST_SHARE));
        assert_eq!(resolution.share(HD, PLENTY, 1.0), 1.0);
    }

    #[test]
    fn it_does_not_go_back_and_forth_when_the_scale_does() {
        let mut resolution = Resolution::default();
        let first = resolution.share(HD, PLENTY, 2.0);
        for scale in [2.1, 1.95, 2.08, 1.93] {
            assert_eq!(resolution.share(HD, PLENTY, scale), first);
        }
    }
}
