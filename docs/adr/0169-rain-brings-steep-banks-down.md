# 0169: Rain brings steep banks down on the roads

Date: 2026-12-26. Status: accepted.

## Context

The bluffs and canyon roads of the Pacific Palisades are known for landslides
in wet winters. The ground of this world is a fixed surface of heights, and a
slope that moved would have to be cut into tiles that every player shares.

## Decision

- The ground does not change. What comes down is put on it: a heap of earth
  that wells up over the edge of the road, and stones that the physics rolls.
- A bank comes down where the terrain beside a road for cars climbs at least
  0.45 metres for each metre over 12 metres, its verge included, with no building or bridge there.
  It is 35 to 130 metres from a player, so that it is seen and buries nobody.
- The rain of today and the two days before decides. Under 40 millimetres
  nothing happens; at 80 there is about one an hour near a player, and at most
  four. Dry weather held by a rule or a script never brings one.
- Drivers treat the heap and the larger stones as something left standing in
  the road: they wait, and go round when they can. A stone on its way down
  strikes whoever is under it as a car would.
- It is cleared after half an hour, once everybody is 160 metres away.
- A script's `landslide()` and a tool's `Slip` bring one down at once. All of it
  is in the `slide` rules.

## Consequences

- The scar in the bank is not drawn, and digging a slide away is not possible.
- Stones and heaps are new figures, so play messages go to version 34.
- A physics adapter without collisions has the stones put where they would lie.
- Nothing here has to do with fire. Burnt slopes, which slide more easily, are
  part of the fire scenario and are not built.
