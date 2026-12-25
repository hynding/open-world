# 0162: Boats leave wakes and breakers look like waves

Date: 2026-12-25. Status: accepted.

## Context

A breaking wave was a pale box 70 m long, which from a boat looked like a
harbour wall. Boats crossed the sea without leaving a mark on it.

## Decision

- The server shows a breaker as a figure of its own, with the size it has over
  the depth there and the colour of its water. The client gives it a gentle
  back, a hollow face and foam, and stretches one mesh to its size. Past where
  it breaks its water whitens, all of it by half that depth.
- A wake is the client's own. Every boat, dinghy and jet ski under way within
  350 m of the eye throws up flecks of foam, from its stern and from each side
  of its bow. A flat fleck lies on the swell the sea is drawn with, spreads,
  and shrinks to nothing within six seconds.
- Flecks are drawn whole and not see-through. The sea is see-through and drawn
  tile by tile, and what is see-through on it could be drawn before it.

## Consequences

- Nothing of a wake is sent, and nobody can be hidden or found by one.
- Up to eight boats leave wakes at a time, of at most 1,600 flecks each.
- A wake does not rock other boats.
