//! How long to wait before something that did not work is tried again.
//!
//! A connection that drops for a moment must not leave a hole in the world for
//! as long as the game runs, and a file that is damaged for good must not be
//! read all day. So each try waits about twice as long as the one before it,
//! up to a limit.

/// The wait after the first try that failed, in seconds.
const FIRST_WAIT_S: f64 = 1.0;
/// The longest wait between two tries, in seconds.
const LONGEST_WAIT_S: f64 = 20.0;

/// How long to wait after `failures` tries have failed, in seconds.
pub(crate) fn wait_s(failures: u32) -> f64 {
    let doubled = failures.saturating_sub(1).min(16);
    (FIRST_WAIT_S * f64::from(1_u32 << doubled)).min(LONGEST_WAIT_S)
}

/// Something that has failed and is to be tried again.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Again {
    failures: u32,
    left_s: f64,
}

impl Again {
    /// Notes another failure, after which the wait begins anew.
    pub(crate) fn failed(&mut self) {
        self.failures = self.failures.saturating_add(1);
        self.left_s = wait_s(self.failures);
    }

    /// How many tries have failed.
    pub(crate) fn failures(&self) -> u32 {
        self.failures
    }

    /// Lets `elapsed_s` seconds pass. True when it is time to try again, once
    /// for each failure.
    pub(crate) fn is_due(&mut self, elapsed_s: f64) -> bool {
        if self.left_s <= 0.0 {
            return false;
        }
        self.left_s -= elapsed_s.max(0.0);
        self.left_s <= 0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_wait_is_longer_than_the_last_up_to_a_limit() {
        let waits: Vec<f64> = (1..=7).map(wait_s).collect();
        assert_eq!(waits, [1.0, 2.0, 4.0, 8.0, 16.0, 20.0, 20.0]);
        assert_eq!(wait_s(u32::MAX), LONGEST_WAIT_S);
    }

    #[test]
    fn it_is_due_once_for_each_failure() {
        let mut again = Again::default();
        assert!(!again.is_due(100.0), "nothing has failed");
        again.failed();
        assert!(!again.is_due(0.5));
        assert!(again.is_due(0.6));
        assert!(!again.is_due(100.0));
        again.failed();
        assert!(!again.is_due(1.5));
        assert!(again.is_due(0.5));
        assert_eq!(again.failures(), 2);
    }
}
