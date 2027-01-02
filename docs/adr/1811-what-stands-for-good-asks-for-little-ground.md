# 1811: What stands for good asks for little ground

Date: 2027-01-02. Status: accepted.

## Context

The server holds the solid ground and houses round each player, car and craft: the tile it is in and
the eight round that. A tower crane over a building site became a craft of its own, and one that
stood in the tile beside a player's had a whole further row of town held for it. In a browser, where
server and client share one memory, a busy street took 461 MB in place of 380.

## Decision

- **`GroundTiles::stand_at`** is told of what never leaves its place: cranes on their feet. For these
  the tiles are held that are within 60 m, which is as far as an arm and its load reach.
- **All else asks as before.** A parked car may be driven off at any moment.
- **A shape read from another copy of the program is kept in no more room than it needs.** What is
  read grows by doubling, and took up to twice as much.

## Consequences

- The same street takes 400 to 420 MB. Nothing falls through anything: checks of play with cranes hold on
  every engine.
- Whatever is added that stands in one place for good belongs in `Craft::is_rooted`.
