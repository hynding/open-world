# 1941: Checks of play are listed once for every physics engine

Status: accepted
Date: 2027-01-02

## Context

The checks of play (`ow_runtime::play::check`) run on whatever engine is behind the physics port.
Each of the three adapters in open-world-earth named all 246 of them in tests of its own: 1,800
lines, three times over, with a line for imports that every branch rewrote. A new check had to be
added in three places, and could be forgotten in one.

## Decision

`ow_runtime::play_checks!` takes an expression that makes an engine and writes one test for each
check. An adapter's tests are that one line and the port's own conformance check. The list is in
`play/check/on_engines.rs`, in the order of the checks' names, so that two branches seldom add in
the same place.

A check that asks for something not every engine has reads the engine's capabilities.

## Consequences

- A new check is added in one place and runs on every engine, those of other repositories too.
- The names of the tests are the same for all engines, so that a failure on one is easily tried on
  another.
- An adapter cannot leave a check out. Where an engine behaves otherwise, that is said in its
  capabilities or mended.
