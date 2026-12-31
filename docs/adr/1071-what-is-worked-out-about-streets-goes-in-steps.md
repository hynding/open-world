# 1071: What is worked out about streets, doors and shops goes in small steps

Status: accepted.

## Context

Four searches were still made in one go, in a frame or in a tick: which paths lead from houses to
the street before their doors, which tile holds the ways cars take to a door, how a car gets to and
from the pumps of a gas station, and what stands on the shelves of all shops near by. Each took 10
to 25 ms on the desktop now and then, and three times that in a browser.

## Decision

- **Front paths are paved 48 buildings at a time** (`Frontages`), in a job, and a building with no
  street within reach is passed over before its door is looked for.
- **The ways to doors are found by a job** and are there a moment later.
- **A gas station looks at one lane for one place in a tick**, also for the ways out. It is counted
  and not timed, so every machine does the same in the same tick.
- **The goods of one building are made in a step.** A model that stands on a shelf several times is
  made once and put down several times.
- **`Step::then`** joins jobs that are written in steps already.

## Consequences

- The first car turns in to a gas station a few seconds later after a player arrives in a
  neighbourhood. Which ways there are does not change.
- Goods, paths and buildings look the same as before, triangle for triangle.
- No message, save, recording or tile changed.
