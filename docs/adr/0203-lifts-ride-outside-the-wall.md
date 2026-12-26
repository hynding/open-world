# 0203: Lifts ride outside the wall

Date: 2026-12-26. Status: accepted.

## Context

The catalogue asks for working lifts (STR-04). Tall buildings have glass doors on the
street and a house over the stair on a flat roof, both drawn from the map's outlines,
and nothing inside. Their roofs are solid, and could only be reached by air or by rope.

## Decision

- `ow_built::lifts` pairs the street door of a building with the house on its roof,
  which now has a painted door. Buildings somebody trades in have none, for their door
  is the shop's.
- The use key at either door starts a ride (`PlayerActivity::OnLift`, play messages 44).
  It goes up the outside of the wall, seen from the cabin, and takes at most
  `lift.longest_s` seconds.
- Without power no ride begins. One under way goes on.
- `lift.enabled = 0` turns them off.

## Consequences

- Roofs become places to look out from, and to jump from with a wingsuit or parachute.
- There is no cabin to be seen by others, and no way to stop at a floor between.
