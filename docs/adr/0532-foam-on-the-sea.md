# 0532: The sea has whitecaps in a wind and foam in the shallows

Date: 2026-12-29. Status: accepted.

## Context

A gale made the sea steeper and no whiter. Between one breaker and the next the shallows
were as clear as a pool.

## Decision

- `SeaDesc::white` is the share of the open sea that is white with breaking crests, by
  Monahan and O'Muircheartaigh (1980): next to none in a breeze, 1% at 10 m/s, a tenth in a
  gale. `MaterialDesc::foam` says a surface has the sea's foam on it: the sea does,
  and pools, ponds and creeks do not.
- The Bevy adapter whitens the sea where the crests of its trains of ripples come together,
  so whitecaps go with the waves and join over the edges of tiles. Where they are too small
  to be made out the sea takes the share.
- In water up to some three metres deep a net of foam drifts about, more of it the higher
  the swell.
- The shallower the sea, the more of its bed is seen through it. `SeaDesc::tide_m` is how far
  the tide has the sea over its level between the tides, so that a renderer that is told the
  depth there knows the depth now.
- Waves stand no higher over the still sea than half that depth. The room for them that the
  mesh gives is for the level between the tides, and at low tide their troughs bared the bed.

## Consequences

- Renderers that cannot do it leave the sea as it was; the thin renderer does.
- No message, save or tile changes: the depth goes in the red of the water's vertex colours,
  which were white.
