# 0520: Tiles that could not be had are asked for again

Date: 2026-12-29. Status: accepted.

## Context

A tile whose request failed was never asked for again. A connection that dropped for a
second left a hole in the world until the game was started again, and whoever was over the
hole waited for the ground for good.

## Decision

- **A failure of the source is not the absence of a tile.** `NoSuchTile` is believed at once.
  Anything else is tried again, after 1, 2, 4, 8, 16 and then every 20 seconds.
- **The index is tried six times**, for one that cannot be had is mostly a wrong address, and
  whoever waits is to be told.
- **The view and the ground underfoot keep the same rule** (`again.rs`), each for its own tiles.
- **The player is told after three seconds** without the source, and not of a single tile.

## Consequences

- A damaged tile is fetched again and again, at most three times a minute.
- An adapter has to tell the two apart. A store on the web that hides what is not there behind
  403 is the adapter's to know.
