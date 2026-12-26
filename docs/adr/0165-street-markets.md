# 0165: Markets are held in streets without cars

Date: 2026-12-26. Status: accepted.

## Context

The Third Street Promenade was an empty footpath between rows of shops. The
map says neither that it is a street nor where markets are held.

## Decision

- A market is held where a footpath has room beside it for at least 8 stalls:
  level ground, at least 20 metres from the middle of any road for cars, clear
  of houses, doors, trees and other footpaths, and with at least 5 shops along
  it. The part with the most shops is used, with 18 stalls at most, and two
  markets are at least 800 metres apart.
- A place is judged only once the tiles it lies in have arrived, and again when
  more arrive, because the shops beside a path may be in the next tile.
- Markets are held from 8 to 14 on two days a week, Saturday and Wednesday, in
  fair weather. More days follow in a fixed order. All of it is in the `street`
  rules.
- A stall is a shop whose keeper stands in the open. Buying, selling, prices
  and stock are those of shops. Two in three sell groceries, the rest what
  cafes sell.
- People who walk by stop at stalls as they stop for music, up to three at
  each. Some are there when it opens. Nobody is seen setting up or packing.

## Consequences

- A stall is a new figure, so play messages go to version 32.
- A stall costs three entities, and its visitors one each.
- The table, posts and cloth are solid. The people who stand there are as
  solid as anyone on the street.
- Which market is found first can depend on where a player comes from, when two
  good streets are less than 800 metres apart.
