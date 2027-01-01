# 1402: Nobody swims up through what floats over them

Date: 2027-01-01. Status: accepted. Adds to 0283 and 0336.

## Context

A swimmer who came up under a floating dock went through it, and stood in its planks with the head
over the deck. The camera was over the deck as well and showed planks and nobody.

## Decision

- A swimmer rises only as far as their head has room (`Surroundings::has_room`). Under a dock or a
  moored boat they stay under water, and their breath runs down as in any dive.
- The client asks whether a dock is over the player (`ow_built::is_under_dock`), and then keeps the
  camera half a metre lower and level, in the water with them.
- Parasols over cafe tables stop the camera, as awnings do.

## Consequences

- Somebody who surfaces under a dock has to swim out from under it, and can drown there.
- A player in an old saved game who was inside a dock can still dive or swim out of it: only rising is
  held back.
