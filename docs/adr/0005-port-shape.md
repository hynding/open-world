# 0005 The shape every port follows

Status: accepted, 18 December 2026.

## Context

Sixteen ports are defined in phase 0. They need a common shape so that
adapters, null adapters and conformance checks are written the same way, and
so that the same port works on a desktop, in a browser and on a server.

## Decision

1. **Handles and plain data.** The core passes descriptions (`MeshData`,
   `BodyDesc`) and receives small `Copy` handles. A handle is valid as soon as
   it is returned, even if the adapter applies the change later.
2. **Unknown handles are errors.** Never a panic, never silently ignored.
3. **Nothing blocks.** Work that can take time (storage, tiles, tasks,
   dialogue) is requested, then collected with `poll`. This is the only shape
   that works in a browser.
4. **Capabilities, not identities.** Each port reports what it can do. The core
   never asks which adapter is running.
5. **World positions are 64-bit.** Ports that work in 32 bits take a
   `set_origin` call and subtract it.
6. **The host owns the frame loop.** `HostPort::run` calls a `FrameHandler`
   once per frame with the elapsed time. This fits engines that own their loop
   and browsers that call back on animation frames.
7. **Trait objects.** Ports are `Box<dyn Port>` so adapters are chosen at
   start-up and two adapters of one port can sit in one binary.

## Consequences

- A queued adapter (one that applies commands on another thread or at the end
  of a frame) must track which handles are live so it can report errors at once.
- Dynamic dispatch costs a few nanoseconds per call. Ports are called per
  object per frame at most; bulk data crosses in one call.
- Ports gain methods over time. A new method gets a default where one makes
  sense, a null implementation, and conformance checks, in the same change.
