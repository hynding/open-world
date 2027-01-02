# 0326: Birds rest on posts by the water

Date: 2026-12-29. Status: accepted.

## Context

The plan for animals names cormorants, herons and gulls about the harbour and the pier. Gulls and
pelicans flew over the sea as groups the server moves, and none of them ever sat down. The docks of
the marina had hundreds of piles with nothing on them.

## Decision

- `ow_wildlife::percher` says how a bird on a post is at a moment: it looks about, preens, and now
  and then goes for a flight over the open and comes back to its post. A cormorant holds its wings
  out to dry for two thirds of the time, and a heron hardly moves.
- Each client draws them alone, as it does pigeons (0296) and sanderlings (0322). A post has a bird
  by a lot of its own, drawn from where it stands and not from its height, so that the bird stays
  as the docks rise with the tide.
- The posts are the piles of docks (`ow_built::dock_piles`) and the arms of street lights with
  the sea within 450 m, where there are only gulls.
- They fly off from whoever comes near, a heron from the farthest away. Someone under a street
  light is too far down to trouble the gull on it.
- The shapes are that of a pigeon with a `Coat` that may have longer legs and neck and lean back.

## Consequences

- The pier has none on its lamps yet: they are part of its model, not street lights.
- They make no sound of their own.
