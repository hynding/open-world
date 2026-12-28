# 0276: Roofs over any outline, covered with shingles or clay

Date: 2026-12-28. Status: accepted.

## Context

A house whose outline was not a few square wings had a flat roof, whatever the map said of it,
and that is most of the large houses on the hills. Every roof was one plain colour.

## Decision

- An outline that cannot be cut into square wings gets a roof that slopes up from all its walls
  alike. Walls that shrink to nothing on the way up end there, so that a plain house gets its
  ridge. Where slopes from two sides would meet in the middle of a third, or the roof would be
  higher than the tile says, it is flat from there on. An outline that crosses itself stays flat.
- Pitched roofs are covered with shingles, or with clay tiles where the roof is red. Both are
  pictures under those of the walls, in the same texture, so no wall or roof needs a draw call
  or a material more. That texture grows by an eighth.
- A face is cut into strips 3.2 m high where the picture begins again. Tiles seen from far away
  keep plain roofs of the same brightness.

## Consequences

- Nothing changes in the tiles' format. The pipeline gives a pitched roof to houses of up to 64
  corners.
- Which roofs are of clay is ours, read from their colour.
