# 0322: Sanderlings run after the waves

Date: 2026-12-29. Status: accepted.

## Context

The plan names sandpipers that follow the tide line among the birds of the shore. The beach had
gulls and pelicans over it, and nothing alive at the edge of the water.

## Decision

- `ow_wildlife::sanderling` says where each bird of a flock of 7 to 16 is at a moment: they run
  up the sand before a wave, down after it, and pick at it in between, while the flock wanders
  along the shore. Frightened, the flock goes out over the water in a loop and comes back.
- Each client draws them alone, as it does pigeons. A square of the shore of 45 m has a flock by
  a lot of its own. The client looks for the edge of the still water in it, goes down or up the
  slope to it, and leaves out what is too steep or too uneven. So the flock goes with the tide.
- They stay by whoever stands still, fly from whoever walks up, and from farther off for
  whoever runs. They are gone in June and the first half of July, when they nest in the north.
- Their shape is that of a pigeon at 0.6 of the size in a `Coat` of its own.

## Consequences

- The waves they run from are their own. The sea as it is drawn hardly moves at its edge, for
  shallow water holds waves down.
- They make no sound.
