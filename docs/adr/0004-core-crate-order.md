# 0004 Fixed core crate order, and the added `ow-wire` crate

Status: accepted, 18 December 2026.

## Context

The plan lists the core crates but not a crate for the project's compact
binary encoding, which snapshots need now and saves and replays need later.
The standards also require core crates to depend only on core crates "lower in
a fixed order", without stating the order.

## Decision

- Add `ow-wire`: a byte writer and a reader that checks every length against
  the input before allocating. It sits just above `ow-math`.
- The order lives in `ci/layers.txt` and is enforced by `ow-ci deps`. It starts
  as `ow-math`, `ow-wire`, `ow-entity`, `ow-time`, `ow-session`.

## Consequences

- `ow-save` (phase 5) builds on `ow-wire` and does not own the encoding.
- Each new core crate is inserted into `ci/layers.txt` in the same change that
  adds it.
