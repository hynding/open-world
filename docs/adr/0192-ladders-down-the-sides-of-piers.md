# 0192: Ladders down the sides of piers

Date: 2026-12-26. Status: accepted.

## Context

The catalogue owes ladders (CHR-02). Someone who falls from the pier had to swim to
the beach. The map has the outline of the pier's deck and nothing of its ladders.

## Decision

- `ow_built::ladders` works out where they are from a tile: one in the middle of
  every edge of 9 m or more of a deck whose piles go into the sea, and one every
  45 m along longer ones, but none where another deck goes on. The mesh and the
  server ask the same function, so what is drawn is what can be climbed, and the
  tiles need no new format.
- A ladder is not solid. `ow_character` asks its surroundings for the nearest one
  (`Surroundings::ladder`), as it asks for the ground.
- It takes no control of its own. Walking or swimming at a ladder takes it, and so
  does walking out over its top. Forward goes toward the deck and up, back goes
  down, and the jump control lets go.
- Someone on a ladder is drawn as `StandIn::OnLadder`: play messages 40.

## Consequences

- The ladders are where a pier would have them, not where Santa Monica's are.
- Walking off a pier exactly where a ladder is takes it, not a fall.
- Only the player uses them.
- `check_ladder` runs on both physics engines.
