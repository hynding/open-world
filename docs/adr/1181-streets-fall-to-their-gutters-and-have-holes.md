# 1181: Streets fall to their gutters and have holes

Date: 2026-12-31. Status: accepted.

## Context

Streets were flat from kerb to kerb, and their asphalt was patched but never broken (STR-06).

## Decision

- **A road has a crown**: `Road.crowns` in a built tile (version 20) says for each point how much it
  falls from its middle to both edges, in metres down for each metre. It takes one byte a point.
- **Holes are not in the tile.** `potholes(tile)` works them out from the road's first point, so
  everybody has the same ones and a tile does not grow. They are 3.5 to 8.5 cm deep, where wheels
  run, most in alleys and none on freeways, bridges, junctions or roundabouts. After rain water
  stands in them.
- **The ground that is collided with stays as it is.** What a wheel stands on is put right by the
  crown and the hole under it (`underfoot.rs`), against the crown under the middle of the car. So no
  physics adapter has to know, and tiles need no finer collision shapes. A wheel that drops into a
  hole is heard.
- **Traffic leans and swerves.** Drivers see a hole ahead and steer round it within their lane. One
  in six does not see it; one who cannot go round slows down to 4 m/s.
- The rule `traffic.potholes` says how deep they are felt: 1 as drawn, 0 not at all.

## Left out

Damage and flat tyres from holes, holes felt by bicycles, skateboards and people on foot, and holes
that come with the years or are mended.
