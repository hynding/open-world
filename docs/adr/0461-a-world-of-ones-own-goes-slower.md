# 0461: A world of a player's own can go slower

Date: 2026-12-29. Status: accepted.

## Context

Driving, aiming and the timed challenges ask for quick hands. Somebody who needs longer had
help with steering and aiming, but not more time.

## Decision

- **A setting has the world go at 50 to 100 percent of the usual speed**, only where one
  player has a world to themselves. A shared world goes as fast for everybody.
- **Ticks are as long as ever; there are fewer of them in a second.** The simulation, saves
  and recordings do not know of it, and a challenge takes as many seconds of the world.
- **What belongs to the player's own time goes by real seconds**: how fast the view turns
  with a stick, how long a key is held, lists, speech, the reading voice, a gamepad's shaking
  and the measuring of frames. `ClientContext` has both: `elapsed_seconds` of the world, and
  `real_seconds`.

## Consequences

- New code that times a person and not the world has to use `real_seconds`.
- A best run made at half speed counts as any other: runs are kept by the player alone
  (0410).
- Sounds keep their usual pitch, so an engine sounds as it does at full speed.
