//! Collecting the outcome of each check.

use std::fmt::Debug;
use std::time::Duration;

/// The outcome of one check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckResult {
    /// What the check verifies.
    pub name: &'static str,
    /// `Ok` when the adapter kept the promise, otherwise what went wrong.
    pub outcome: Result<(), String>,
}

/// The outcome of every check run against one adapter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    /// The port the adapter was checked against.
    pub port: &'static str,
    /// One entry per check, in the order they ran.
    pub results: Vec<CheckResult>,
}

impl Report {
    pub(crate) fn new(port: &'static str) -> Self {
        Self {
            port,
            results: Vec::new(),
        }
    }

    /// Runs one check and records its outcome.
    pub(crate) fn check(&mut self, name: &'static str, body: impl FnOnce() -> Result<(), String>) {
        self.results.push(CheckResult {
            name,
            outcome: body(),
        });
    }

    /// The checks that failed.
    pub fn failures(&self) -> Vec<&CheckResult> {
        self.results
            .iter()
            .filter(|result| result.outcome.is_err())
            .collect()
    }

    /// The number of checks that ran.
    pub fn check_count(&self) -> usize {
        self.results.len()
    }

    /// `Ok` when every check passed, otherwise a message listing each failure.
    pub fn into_result(self) -> Result<(), String> {
        let failures: Vec<String> = self
            .results
            .iter()
            .filter_map(|result| {
                result
                    .outcome
                    .as_ref()
                    .err()
                    .map(|why| format!("  {}: {why}", result.name))
            })
            .collect();
        if failures.is_empty() {
            Ok(())
        } else {
            Err(format!(
                "{} port conformance failed:\n{}",
                self.port,
                failures.join("\n")
            ))
        }
    }
}

/// Fails a check with a message unless the condition holds.
pub(crate) fn ensure(condition: bool, message: impl FnOnce() -> String) -> Result<(), String> {
    if condition { Ok(()) } else { Err(message()) }
}

/// Fails a check unless the two values are equal.
pub(crate) fn ensure_eq<T: PartialEq + Debug>(
    actual: T,
    expected: T,
    what: &str,
) -> Result<(), String> {
    ensure(actual == expected, || {
        format!("{what}: expected {expected:?}, got {actual:?}")
    })
}

/// Fails a check unless the result is an error.
pub(crate) fn ensure_err<T: Debug, E>(result: Result<T, E>, what: &str) -> Result<(), String> {
    match result {
        Ok(value) => Err(format!("{what}: expected an error, got {value:?}")),
        Err(_) => Ok(()),
    }
}

/// Turns any error into a check failure that says what was being attempted.
pub(crate) fn must<T, E: Debug>(result: Result<T, E>, what: &str) -> Result<T, String> {
    result.map_err(|error| format!("{what} failed: {error:?}"))
}

/// Polls an adapter that answers later until `want` answers have arrived or
/// about five seconds have passed. Adapters that answer at the next poll
/// return on the first pass.
pub(crate) fn poll_until<T>(mut poll: impl FnMut() -> Vec<T>, want: usize) -> Vec<T> {
    let mut collected = Vec::new();
    for attempt in 0..5_000 {
        collected.extend(poll());
        if collected.len() >= want {
            break;
        }
        if attempt > 0 {
            std::thread::sleep(Duration::from_millis(1));
        }
    }
    collected
}

/// Polls a few times over about twenty milliseconds and returns whatever
/// arrived. Used where the right outcome may be that nothing arrives.
pub(crate) fn poll_briefly<T>(mut poll: impl FnMut() -> Vec<T>) -> Vec<T> {
    let mut collected = Vec::new();
    for _ in 0..20 {
        collected.extend(poll());
        std::thread::sleep(Duration::from_millis(1));
    }
    collected
}
