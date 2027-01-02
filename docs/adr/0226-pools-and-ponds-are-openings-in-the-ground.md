# 0226: Pools and ponds are openings in the ground

Date: 2026-12-26. Status: accepted.

## Context

The map knows swimming pools, fountains, ponds and reservoirs, and none was in the world.
The ground is a grid of heights nine metres apart, too coarse to have a pool pressed into
it. ADR 0217 leaves the ground whole when a player digs.

## Decision

- A terrain tile holds the outline, the level and the depth of each water that reaches
  into it (`ow_terrain::Basin`), with the height of the ground at each corner. The file
  format is version 2; a tile without any is written as version 1, byte for byte as
  before.
- The mesh of the ground is cut along the outline. What is left of a triangle lies as the
  triangle did. A floor, sides, and a rim of stone or a bank of earth close the opening.
  They are drawn and collided with from the same mesh.
- `GroundTiles::height_m` gives the floor there, and `Surroundings::water_m` the still
  water over it, so swimming, diving and climbing out work as they do in the sea.
- The tile that has an outline's first corner draws it; the others only cut their ground.
- The polygon functions of `ow-built` move to `ow_math::polygon`, for `ow-terrain` to use.

## Consequences

- Server and client have the same pools from the same tile, and nothing new is sent.
- Water in a pool has no waves and no current, and does not rise with rain.
- Ground a player digs is still left whole.
