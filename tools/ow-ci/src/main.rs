//! Local checks for the open-world workspace.
//!
//! `cargo run -p ow-ci -- deps` enforces the two rules a compiler cannot:
//! shipped code depends on nothing outside this workspace, and dependencies
//! between crates point inward (runtime to adapter kit to ports to core, with
//! the core crates in the fixed order of `ci/layers.txt`).

mod manifest;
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
    match policy::check_workspace(&root) {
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
