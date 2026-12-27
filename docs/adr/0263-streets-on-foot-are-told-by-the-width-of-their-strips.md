# 0263: Streets on foot are told by the width of their strips

Date: 2026-12-27. Status: accepted.

## Context

A road is flat across. A street for people on foot can be 24 m wide, and over that the ground
is not flat, so one wide footpath let the ground show through. Laid as several footpaths side
by side, each was walked, kept market stalls away and was a way to be led along.

## Options

- **A new kind of road, or a flag**, changes the format of the built tiles, and every tile of
  every region has to be made again.
- **The height of the ground across a road** in the tile does the same and costs more.
- **A width that no other footpath has** needs nothing.

## Decision

- The strip in the middle is a footpath from 3.15 to 4 m wide (`is_street_on_foot`). It is the
  street: people walk on it, one every 8 m and not every 30 m, and markets are held along it.
- Those beside it are 2.75 to 2.85 m wide (`is_paving_beside`). They are drawn, and are
  otherwise only ground.
- Footpaths between 2.05 and 4 m wide are laid of slabs.
- Boats rise over breakers now, so the check of the tide judges by where a boat mostly rests,
  with the slack it had.

## Consequences

- A source of data that gives a footpath one of these widths by chance has it taken for such a
  strip. Whoever makes tiles rounds other widths away from them.
- When the format of built tiles changes for another reason, this becomes a flag.
