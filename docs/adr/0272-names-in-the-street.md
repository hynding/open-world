# 0272: The names of shops and streets are to be read in the street

Date: 2026-12-28. Status: accepted.

## Context

Shops and streets have names on the map, which only floated in the air as labels. A town has
them on awnings and on signs at its corners, and people find their way by those.

## Decision

- Letters are strokes on a grid, our own, made of flat quads: capitals, digits and the marks
  that names have. No font file is needed. A letter with an accent is drawn without it, and one
  we do not have is left as a gap.
- A shop's name is on the hanging edge of its awning, no wider than the awning allows.
- Built tiles have a list of crossings from format version 8: the middle, the height of the
  road, and the name and the way of each of two streets. Older tiles read as having none.
- The pipeline makes one where two streets with different names share a point of the map and
  turn by more than about 23 degrees. The two lines of a wide street are one crossing. Bridges,
  tunnels, motorways and service roads have none.
- Core puts one post on the nearest rounded corner (0273) with room between trees and lights, with a blue
  blade for each street, lettered on both sides. The last word is shortened as on real signs.
- Letters and signs are part of the look from near by, so nothing is drawn of them from afar.

## Consequences

- Built tiles must be made again to have the signs.
- The post is not solid, and which corner it is on is ours.
