# 0043: Street lights are worked out from the roads

Date: 2026-12-25. Status: accepted.

## Context

The streets were black after sunset but for traffic lights and the big
wheel, and a power cut had little to turn off. The map source has few of the
region's street lights, and none say how high they are.

## Decision

- `ow_built::street_lights` puts lights along main roads, collector roads
  and residential streets: in turn on either side, set back from the edge,
  leaving out any that would stand in another road, against a tree or in a
  building. It is worked out from the tile, not stored in it, so the format
  and the tiles stay as they are.
- Everyone who holds a tile works out the same lights with the same numbers.
  A light that is left out keeps its number, so damage recorded against
  `ObjectKind::Prop` and that number means the same light to all.
- Only tiles of the finest level have them.
- Each tile draws its posts, and after dark its lit lamps and the ground
  they light. The six lamps nearest the eye also have a real light, so that
  people, cars and walls near them are lit.
- They are on when the sun is about to set and the power is on; the
  player's status now says whether it is.
- A post is a body near players and cars. A car at town speed shears it off
  at the foot: it takes less than a tree of the same height.

## Consequences

- The lights are where a street would have them, not where they are. Real
  positions can replace the rule where a source has them.
- Tiles take a few per cent more memory, so a crowded view may be drawn with
  slightly less detail than before.
- Beyond about four kilometres, where coarser tiles take over, the streets
  are dark.
- Cars in traffic do not strike posts.
