# 0030: What a second physics adapter found

Status: accepted, 2026-12-19.

## Context

Phase 7 puts a second physics engine (Avian) behind the physics port, to
show the core leans on neither. The new adapter passed the port's
conformance checks, and 21 of the 23 play checks, as first written. The
other two failures were in the core, not the adapter, and one of them
failed on the first adapter as well once it was run at this revision.

1. **A start indoors ended on the roof, or did not, by luck.** A player's
   first footing was "whatever is highest here". Starting inside the shop
   only worked because the first adapter does not show a ray a collider
   until the step after it is added, so the roof was not there yet. The
   second adapter shows it at once, and the player was put on the roof.
   The port never said which was right.
2. **A player brought up short by a crate was drawn a metre ahead.** The
   client's lead of its own player (decision 0029) ran over open ground
   only. Since joiners stand in rows (decision 0028), some walk into the
   crates by the start. With solid things the shared-session check
   measured 1.02 m from where the server had the player, over its 1.0 m
   limit, on both adapters. With the null adapter nothing is solid, so
   the core's own run never saw it.

## Decision

- **The port says what a query may see.** Rays and sweeps see the world as
  it was after the last step. Whether they also see a collider added, or
  a body moved, since then is left to the adapter, and the core must come
  out the same either way. No method or type of the port changed.
- **First footing stays under a roof.** A player is first stood on the
  highest thing at their place, unless there is a roof or a ceiling with
  room under it over the floor there: then on the floor. The floor is the
  highest surface within one metre above the terrain. Inside something
  solid, where a ray upward starts in it, the top is still used.
- **The lead stops at what the client is shown and can size.** For each
  set of controls the client gathers the boxes and people in its snapshot
  within 12 m of its own player and the lead's motor is swept against
  them: boxes as boxes widened by the walker's radius, people as discs,
  and only those tall enough to stop a body from above a step, as on the
  server. The limit in the check stays at 1.0 m.

## Consequences

- With the crates in the way the check now measures 0.73 m on Avian and
  0.80 m on Rapier, against 1.02 m before. The rest is a walker sliding
  round a crate's corner a little differently from the lead.
- The lead still cannot see walls, trees or vehicles drawn from models;
  there the server's answer brings it back within the round trip, as
  before. Giving models a size the client can read would close that.
- A start under a bridge or a pier is put under it, not on it. A start
  that means the deck must say its height; none does yet.
- Corners of boxes are squared off by the widening, so the lead may stop
  a few centimetres early at a corner.
