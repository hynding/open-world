# 0143: Trunks are solid and scrub slows people

Date: 2026-12-25. Status: accepted.

## Decision

- **The server gives wild trees near a player a trunk**, a fixed body within
  45 m that is taken away beyond 60 m. It works the trees out from its own
  tiles, one cell in a look and a look every third of a second. No trunk
  appears where a car stands.
- **Scrub above 0.6 m slows whoever is on foot in it**, by up to 55 per cent
  for scrub of 2.4 m and more. The client hears of it as it does of an
  injury, so that it leads by the same pace.
- `check_thicket` walks at a tree and through scrub on any physics adapter,
  and again with wild plants off.

## Consequences

- Wild trees do not fall or break. Trees of the map do.
- Vehicles pass through scrub unhindered.
- Clients of a server see every tree that stops them only while both have the
  same tiles.
