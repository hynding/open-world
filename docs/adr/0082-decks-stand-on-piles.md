# 0082: A deck is open underneath and stands on piles

Date: 2026-12-25. Status: accepted.

## Context

A pier was a flat building as deep as the sea floor. Its sides showed rows of
windows, and nobody could walk or swim under it.

## Decision

- Roofs gain a kind, `Roof::Deck`, in version 6 of the built tile format.
  Older tiles still read. The walls of such a building are the deck's edge,
  and `roof_height_m` says how far its piles go down.
- `buildings_mesh` draws the underside and the piles, about 6 m apart in rows
  along the longest side, and further apart on a deck that would need more
  than 1,200. The solid shape comes from the same mesh, so piles stop people,
  cars and boats.

## Consequences

- People walk and swim under a pier, between its piles.
- Built tiles must be made again with `--only built` for piers to change.
- Piles do not break, and a deck's edge is too thin to lose wall sections.
