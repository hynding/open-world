# 0247: Houses have drives, paths, porches and chimneys

Date: 2026-12-27. Status: accepted.

## Context

Garages and front doors opened on grass, with nothing between them and the street, and most
houses were a box with a roof.

## Decision

- `ow_built::paved_ways` says where a drive leads from each garage and a path from each front
  door, straight ahead as far as the outer edge of the road's pavement. There is none where
  the road is more than 26 m off, or rises or falls more than 0.14 m for each metre.
- The client lays them along the ground it draws, in patches of 76 m within 130 m of the
  camera. A built tile does not know the ground, and a flat sheet from door to road was
  under the lawn wherever that bulges.
- `ow_built::add_porches` puts a small roof on two posts over 45 in 100 front
  doors, and a chimney against the longest wall without a door on 35 in 100 houses whose roof
  slopes.
- A building somebody trades in has none of these. One whose walls are broken keeps only its
  drive and its path.
- They are drawn from near only and are not solid.

## Consequences

- Tiles are unchanged. A house has fewer than 120 triangles more while it is near.
- A path does not go round anything: where a tree stands before a door, it stands in the path.
