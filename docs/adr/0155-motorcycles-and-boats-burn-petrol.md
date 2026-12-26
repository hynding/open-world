# 0155: Motorcycles and boats burn petrol

Date: 2026-12-25. Status: accepted.

## Decision

- **They burn by the same rules as cars** (`fuel.*`), from tanks of 16 and 90
  litres (`fuel.bike_tank_l`, `fuel.boat_tank_l`), and the line at the bottom
  of the screen says how full the tank is.
- **An empty motorcycle rolls to a halt. An empty boat is paddled**, at a
  walking pace, so that nobody is stranded at sea.
- **A can of petrol fills either**, from beside it or while riding it. Filling
  stations and hardware shops sell cans.
- The tank goes with whoever crosses to a neighbouring server.
- The player's own screen leads them the same way, so an empty tank is felt
  at once over a slow link.

## Consequences

- Motorcycles were filled only from cans, aircraft burned nothing, and saved
  games held neither, until
  [0157](0157-aircraft-burn-fuel-and-rides-are-kept.md).
- Submersibles have no gauge and never run dry. Nor does traffic.
