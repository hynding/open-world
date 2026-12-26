# 0006 Three null adapters do real work

Status: accepted, 18 December 2026.

## Context

A null adapter "does nothing". But a headless run still has to carry messages
between the two halves, keep blobs somewhere, and read configuration.

## Decision

In `ow-null`, three adapters are working implementations that use only the
standard library:

- `LoopbackNet`: an in-process, ordered, lossless connection.
- `MemoryStorage`: blobs in a map, answered at the next poll.
- `NullCodec`: a JSON reader and writer with depth and size limits.

The rest keep bookkeeping only. `NullPhysics` integrates velocities with no
collisions and no gravity; `NullNav` returns straight lines.

## Consequences

- The whole simulation runs in tests and on a server with no third-party code.
- Behaviour that needs contact (standing on ground) cannot be tested on the
  null physics adapter. Phase 3 decides whether the headless gate needs a
  small project-owned collision adapter.
- RON and images still need a real codec adapter.
