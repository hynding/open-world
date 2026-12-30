# 0810: The sun throws a net of light on the shallow sea floor

Date: 2026-12-30. Status: accepted.

## Context

The floor of the sea was sand in even light. Under clear shallow water the waves gather the
sun into bright lines that wander, and a diver knows shallow water by them.

## Decision

- The grain of a ground material may carry `Shallows`: which way is up, how high the foot of
  the tile is, how many metres a unit of its picture is, and where in a pattern that comes
  again every 32 m the tile begins. The client sets it on tiles that have water on them.
- The renderer adds the net to the sun's light. It has the clock and the height of the sea
  already, so no material changes from frame to frame.
- `SeaDesc.dapples` says how much of the sunlight makes a net: all with a high sun in a clear
  sky, none under cloud or at night. It goes in 16 steps, since each change touches every
  tile of ground.

## Consequences

- Only ground made of terrain tiles shows it. Swimmers, plants and the piles of the pier do
  not.
- A renderer that ignores `shallows` still draws a right picture.
