//! Looking closer: the whole picture made larger for as long as somebody wants, for eyes that do
//! not see what is small or far.

/// How many times larger the picture gets.
const TIMES: f64 = 3.0;
/// How long it takes to get there and back, in seconds.
const TAKES_S: f64 = 0.18;

/// Whether the player looks closer, and how far the picture has come to that.
#[derive(Debug, Default)]
pub(super) struct Closer {
    is_on: bool,
    /// From 0, as usual, to 1.
    share: f64,
}

impl Closer {
    /// Turns it on, or off again.
    pub(super) fn turn(&mut self) {
        self.is_on = !self.is_on;
    }

    /// Back to the usual picture at once.
    pub(super) fn leave(&mut self) {
        *self = Self::default();
    }

    /// Goes on by so many seconds.
    pub(super) fn step(&mut self, seconds: f64) {
        let by = (seconds / TAKES_S).clamp(0.0, 1.0);
        self.share = if self.is_on {
            (self.share + by).min(1.0)
        } else {
            (self.share - by).max(0.0)
        };
    }

    /// How many times larger than usual things are now.
    fn times(&self) -> f64 {
        TIMES.powf(self.share)
    }

    /// How much faster or slower the view turns, as a share of the usual.
    pub(super) fn turns(&self) -> f64 {
        1.0 / self.times()
    }

    /// How much is seen from top to bottom, in radians, where `usual_rad` is without it, or
    /// nothing where it changes nothing.
    pub(super) fn lens_rad(&self, usual_rad: f64) -> Option<f64> {
        (self.share > 0.0).then(|| 2.0 * ((usual_rad * 0.5).tan() / self.times()).atan())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_picture_grows_and_goes_back() {
        let mut closer = Closer::default();
        assert_eq!(closer.lens_rad(0.96), None);
        closer.turn();
        closer.step(TAKES_S * 0.5);
        let half_way = closer.lens_rad(0.96).unwrap();
        closer.step(1.0);
        let there = closer.lens_rad(0.96).unwrap();
        assert!(there < half_way && half_way < 0.96);
        let larger = (0.48_f64).tan() / (there * 0.5).tan();
        assert!((larger - TIMES).abs() < 1e-9 && (closer.turns() * TIMES - 1.0).abs() < 1e-9);
        closer.turn();
        closer.step(1.0);
        assert_eq!((closer.lens_rad(0.96), closer.turns()), (None, 1.0));
    }
}
