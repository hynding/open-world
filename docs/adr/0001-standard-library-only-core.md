# 0001 The core uses the standard library only

Status: accepted, 18 December 2026. Decided by Steve; strict reading recorded in the decision log.

## Context

Steve's rule is that Bevy and every other third-party library is used only in
open-world-earth, each behind an adapter, with the interfaces in open-world.

## Options

1. Allow small "harmless" crates (maths, serialisation) in the core.
2. Allow nothing but the standard library in shipped code.

## Decision

Option 2. Shipped code in this repository depends on nothing outside it. The
core carries its own maths (`ow-math`), reads data through the codec port and
runs parallel work through the task port. Libraries used only by tests may be
proposed with a decision record.

## Consequences

- Some code a library would have given us is written here: vectors, a binary
  encoding, a JSON reader for headless runs.
- There is never an argument about which library is small enough.
- `tools/ow-ci` enforces the rule on every manifest and on `Cargo.lock`.
- Relaxing the rule later is easy; tightening it later would not be.
