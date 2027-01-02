//! Drawing less while a battery runs down.

/// How many times coarser the detail is on a battery than what the tier asks for.
const ON_BATTERY: f64 = 1.6;
/// And once the battery is nearly empty.
const NEARLY_EMPTY: f64 = 2.4;
/// How full the battery is when detail begins to go from the one to the other, and when it
/// has got there.
const LOW_FROM: f64 = 0.30;
const LOW_TO: f64 = 0.10;
/// The share by which the detail changes in a second, so that nobody sees it happen.
const A_SECOND: f64 = 0.08;

/// Chooses how much coarser everything is drawn to spare a battery: not at all while the
/// device is plugged in, and more the emptier the battery is. The scale it gives is for the
/// allowed screen error, to be multiplied with what
/// [`Governor::frame`](crate::Governor::frame) gives.
#[derive(Debug, Clone, PartialEq)]
pub struct Saver {
    scale: f64,
}

impl Default for Saver {
    fn default() -> Self {
        Self { scale: 1.0 }
    }
}

impl Saver {
    /// The scale for the next frame, `elapsed_seconds` after the last. `charge` is how full
    /// the battery is that is being run down, 0 to 1, or `None` while none is, or the player
    /// wants everything drawn all the same.
    pub fn frame(&mut self, charge: Option<f32>, elapsed_seconds: f64) -> f64 {
        let wanted = charge.map_or(1.0, |charge| {
            let low = (LOW_FROM - f64::from(charge)) / (LOW_FROM - LOW_TO);
            ON_BATTERY + (NEARLY_EMPTY - ON_BATTERY) * low.clamp(0.0, 1.0)
        });
        if elapsed_seconds.is_finite() && elapsed_seconds > 0.0 {
            let step = (1.0 + A_SECOND).powf(elapsed_seconds.min(1.0));
            self.scale = if wanted > self.scale {
                (self.scale * step).min(wanted)
            } else {
                (self.scale / step).max(wanted)
            };
        }
        self.scale
    }

    /// The scale it gave last.
    pub fn scale(&self) -> f64 {
        self.scale
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(saver: &mut Saver, charge: Option<f32>, seconds: u32) -> f64 {
        for _ in 0..seconds * 60 {
            saver.frame(charge, 1.0 / 60.0);
        }
        saver.scale()
    }

    #[test]
    fn a_battery_costs_detail_little_by_little_and_the_mains_give_it_back() {
        let mut saver = Saver::default();
        assert_eq!(after(&mut saver, None, 5), 1.0);
        let begun = after(&mut saver, Some(0.8), 2);
        assert!(begun > 1.1 && begun < 1.3, "{begun}");
        assert_eq!(after(&mut saver, Some(0.8), 20), ON_BATTERY);
        assert_eq!(after(&mut saver, Some(0.05), 20), NEARLY_EMPTY);
        assert_eq!(after(&mut saver, None, 30), 1.0);
    }

    #[test]
    fn a_frame_of_no_length_changes_nothing() {
        let mut saver = Saver::default();
        for elapsed in [0.0, -1.0, f64::NAN] {
            assert_eq!(saver.frame(Some(0.5), elapsed), 1.0);
        }
    }
}
