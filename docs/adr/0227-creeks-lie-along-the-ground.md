# 0227: Creeks lie along the ground, and run with the rain

Date: 2026-12-26. Status: accepted.

## Context

The map has some 260 lines of creeks and drains in the first region, most of them dry for
much of the year. The ground is a grid of heights nine metres apart, so a bed two metres
wide is not in it, and one cut out of it as ADR 0226 has it for ponds would need a floor
that follows a slope.

## Decision

- A terrain tile holds the middle line, the width and the habit of each creek in or near
  it (`ow_terrain::Stream`): all year, or after rain. The file format is version 3; a tile
  without creeks is written as before.
- The bed is drawn over the ground, clipped to each of its triangles, so it lies on them
  everywhere. Stones are strewn on it in the nearest tiles.
- The water has three stages, each wider than the last, made with the tile. Which one is
  drawn follows from how wet the land is: the water in the topsoil, which the server tells
  every client, or the rain on the ground.
- The water's pattern goes along the creek, and so runs downhill.
- Nothing wild grows in a bed, nor in a pool or a pond, on the server and the client alike.
- What one hears follows from the same tile: a creek near by, and steps in its water.

## Consequences

- Nothing new is sent, and every player sees the same water.
- A creek is ankle deep: it does not slow anyone, and nothing floats in it.
- Creeks do not flood their banks. Flash floods stay a scenario of their own.
