# 0286: Flagpoles stand along the streets and fly two flags

Date: 2026-12-28. Status: accepted.

## Context

A flagpole stands in front of nearly every school, fire station, post office and hotel in the
region. The map has none of them, but it has those places. Flags already fly on landmarks.

## Decision

- A flagpole is one more kind of thing that stands along a street, so it is solid, can be
  knocked down and is mended as the others are. Built tiles are now of format 14.
- The pipeline puts them up: past the pavement, clear of walls and roads, at most one within
  90 m, for the places of the map that have one.
- The country's flag flies over the state's, each made of coloured pieces of cloth in the
  layer that draws the flags of landmarks. The bear and the stars are drawn only near by.

## Consequences

- Built tiles must be made again.
- The poles are where such places have one, not where theirs is.
- A flag goes when its pole falls. None is at half mast, and none is taken in at night.
