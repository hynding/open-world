//! Local checks for the open-world workspace.
//!
//! `cargo run -p ow-ci -- deps` enforces the three rules a compiler cannot:
//! shipped code depends on nothing outside this workspace; dependencies
//! between crates point inward (runtime to adapter kit to ports to core, with
//! the core crates in the fixed order of `ci/layers.txt`); and no code names a
//! place on the real Earth (those in `ci/places.txt`).

mod manifest;
mod places;
mod policy;

use std::path::PathBuf;
use std::process::ExitCode;

#[allow(clippy::print_stdout)]
fn main() -> ExitCode {
    let mut arguments = std::env::args().skip(1);
    let command = arguments.next().unwrap_or_default();
    let root = arguments
        .next()
        .map_or_else(|| PathBuf::from("."), PathBuf::from);
    if command != "deps" {
        eprintln!("usage: ow-ci deps [workspace-root]");
        return ExitCode::from(2);
    }
    let checked = policy::check_workspace(&root).and_then(|mut summary| {
        summary.violations.extend(places::check_places(&root)?);
        Ok(summary)
    });
    match checked {
        Ok(summary) if summary.violations.is_empty() => {
            println!(
                "dependency policy: {} crates checked, no violations",
                summary.crates_checked
            );
            ExitCode::SUCCESS
        }
        Ok(summary) => {
            for violation in &summary.violations {
                eprintln!("dependency policy: {violation}");
            }
            eprintln!(
                "dependency policy: {} violation(s)",
                summary.violations.len()
            );
            ExitCode::FAILURE
        }
        Err(error) => {
            eprintln!("dependency policy: could not run: {error}");
            ExitCode::from(2)
        }
    }
}
