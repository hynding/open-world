# 1942: Tests are optimised a little

Status: accepted
Date: 2027-01-02

## Context

The checks of play in `ow-runtime`, 1,563 of them, play the world for minutes at a time. Built
without any optimisation they took over half an hour on four cores, and that was most of
`ci/check.sh`. Every branch runs it, and so does whoever joins them.

Measured on four cores, a clean build of those tests and a part of them that stands for the rest:

| `opt-level` | Build | The part | Processor time |
|---|---|---|---|
| 0 | 162 s | 113 s | 403 s |
| 1 | 276 s | 20 s | 71 s |
| 2 | 280 s | 20 s | 70 s |

## Decision

The development profile has `opt-level = 1` and line tables for its debug information. Checks of
overflow and debug assertions stay on, as they are by default.

`ci/check.sh` says how long each step took, and goes on to the other tests after one has failed.
Its WebAssembly build, which nobody runs, is not optimised.

## Consequences

- All 1,563 take about six and a half minutes instead of over thirty.
- The whole check, begun with an empty `target` and with another build on the same four cores,
  took 28 minutes, and `target` then held 10 GB. Of those 6 GB are what makes the next build
  quicker; where room is short, `CARGO_INCREMENTAL=0` leaves them out.
- A build from nothing takes two minutes longer, and so does one after a change in a crate that
  all others need. To see whether code compiles, `cargo check` is as quick as before.
- Results do not depend on it: a recording of play made by either build is the same to the byte.
- A debugger shows less of a function that was put inside another. Whoever needs more sets
  `CARGO_PROFILE_DEV_OPT_LEVEL=0` and `CARGO_PROFILE_DEV_DEBUG=true`.
