# 0002 The core owns its entity store

Status: accepted, 18 December 2026.

## Context

Simulation code needs entities with components. Bevy's ECS is the obvious
choice in Rust, but it is a third-party library and would tie every core crate
to one engine.

## Decision

`ow-entity` provides `World`, `Entity` and sparse-set component storage. It is
deliberately small: spawn, despawn, insert, get, remove, joins over two and
three component types, and world resources. It contains no `unsafe`.

Iteration order depends only on the order of operations, never on hashing or
addresses, so a replay visits entities in the same order.

## Consequences

- Engine adapters mirror what they draw into their own storage; they never see
  the core's `World`.
- Joins that change two component types at once are not offered yet. They are
  added, with tests, when a system needs them.
- If profiling later shows the store is a bottleneck, it can be replaced behind
  the same API, or archetypes added, without touching callers.
