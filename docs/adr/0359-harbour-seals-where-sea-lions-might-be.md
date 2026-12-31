# 0359. Harbour seals where sea lions might be

Date: 2026-12-31. Status: accepted.

## Context

The bay had sea lions and no harbour seals, which live there too.

## Decision

- A share of the groups of sea lions in the water and on the beaches are harbour seals instead
  (`wildlife.seal_share`, `haulout.seal_share`). They keep quiet, make for the water from farther off
  and go over the sand more slowly.
- They have a figure of their own (`StandIn::HarbourSeal`, play messages 107): short and spotted,
  with hind flippers held up behind. A body of the sea now says itself whether it has gills and
  whether it comes ashore.
- **The sea is warned of when it is high** (`Danger::HighSurf`, from waves of 1.4 metres on, within
  1.5 kilometres of the shore).
