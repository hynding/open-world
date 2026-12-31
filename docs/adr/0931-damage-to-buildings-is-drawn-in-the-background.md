# 0931: Damage to buildings is drawn in the background

Date: 2026-12-30. Status: accepted.

## Context

When a building lost a wall the client made all the buildings of its tile again within the
frame that brought the news. That was a hitch for one house, and a wing coming down is several
such changes in a few seconds, on streets with the largest tiles.

## Decision

- News of damage only notes what the tile is to look like. The tile is made again by the job
  that makes the look close by, a step at a time, broken tiles before others, and replaces
  the drawn one when it is ready.
- When a building or a wing has come down between the look that was drawn and the new one, what
  is gone is made apart as one mesh and sinks into its heap under its own weight, leaning a
  little to the open side (`earth/falling.rs`). At most eight at a time from a tile and sixteen
  in all; it is drawn only, and nothing runs into it.
- Dust rises where it falls, more and higher for a large building.
- Tiles far off, which have fewer details, show large buildings that are down as well, once the
  tile with all the details has been here to say which they are.

## Consequences

- A hole is seen a few frames after the news of it.
- Somebody who comes from far off sees a fallen large building standing until its tile with all
  the details is here.
- Street signs and house numbers near by are no longer lost when their tile is damaged.
