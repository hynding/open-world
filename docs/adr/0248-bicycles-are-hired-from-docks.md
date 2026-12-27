# 0248: Bicycles are hired from docks

Date: 2026-12-27. Status: accepted.

## Context

Bike share is on the feature list (STR-09), and only scooters waited at the bicycle stands of
the map.

## Decision

- Four in five of the bicycle stands without scooters are docks, where up to four bicycles
  wait. Which stands is worked out from where they are, as with scooters.
- A ride costs 1.75 dollars for each half hour begun, paid as it begins. Whoever gets off
  within 8 metres of a dock has given it back. To get off elsewhere costs 2 dollars more, or
  what they have left. What getting off would do is said while the bicycle is slow enough.
- All of it is in the `dock` rules, and `dock.present` 0 leaves the bicycles out.
- They ride as any bicycle does, have a colour of their own, and are collected as scooters
  are. The 24 that are out at once are counted together with scooters.

## Consequences

- A server hands a ridden one over to its neighbour as a new kind of ride, so messages between
  servers go to version 10. The next half hour begins there.
- Saves do not keep them, because they belong to nobody.
- `check_dock` holds an engine to all of this.
