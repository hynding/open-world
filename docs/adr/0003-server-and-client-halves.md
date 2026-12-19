# 0003 Server and client halves from the first commit

Status: accepted, 18 December 2026.

## Context

Multiplayer arrives in phase 6. Projects that add networking late usually have
to rework every system that assumed one process and one world.

## Decision

The runtime always runs a `Server` that owns the world and a `Client` that
presents it. They exchange bytes through the network port and share no memory.
In single player the adapter is `LoopbackNet`, an in-process queue.

The server sends a full `Snapshot` (identifier, transform and appearance of
every replicated entity) each tick, encoded with `ow-wire`.

## Consequences

- A dedicated server is the same code with no client half; a remote client is
  the same code with no server half.
- Everything the client draws must be expressible in a snapshot, which keeps
  render types out of the simulation.
- Full snapshots every tick do not scale to a city. Delta encoding and interest
  management replace them in phase 6 behind the same `Snapshot` type; the
  format version exists for that.
