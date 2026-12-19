# 0007 Checks run from a local script, with no hosted workflows

Status: accepted, 18 December 2026. Decided by Steve.

## Context

The engineering standards call for CI on every change. Steve asked for checks
to run locally or on a cloud machine, not in GitHub.

## Decision

`ci/check.sh` is the whole of CI: format, dependency policy, lints with
warnings as errors, tests, documentation, and a WebAssembly build. There is no
`.github/workflows` directory.

## Consequences

- Whoever opens a pull request runs the script and states the result in it.
- The script must stay fast enough to run before every push.
- Nothing stops a hosted runner from calling the same script later.
