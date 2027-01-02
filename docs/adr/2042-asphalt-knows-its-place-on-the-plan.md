# 2042: Asphalt knows its place on the plan

Date: 2027-01-02. Status: accepted.

## Context

Pavements have texture coordinates and so slabs. Asphalt had none: to somebody standing on it a street was one
plain grey.

## Decision

- In `streets_mesh` what has no coordinates of its own gets its place east and north of the tile's middle, the
  first less `ASPHALT_TO_U` and so always below 0. The meshes have room for them already.
- `Slabs` says what a renderer may draw there: stones, cracks, tar over older cracks, stains of oil and worn
  paint; on slabs, hairline cracks and spots.

## Consequences

The built tiles are as they were. Marks do not go on from one tile to the next.
