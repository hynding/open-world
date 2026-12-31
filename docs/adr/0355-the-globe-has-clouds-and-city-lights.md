# 0355. The globe has clouds and city lights

Date: 2026-12-31. Status: accepted. Goes on from 0470 to 0474.

## Context

The world viewer opens on the whole globe, and that was the plainest picture in the game: no
clouds, no lights at night, and blurred on slower devices, whose tiers allow an error of two or
three pixels at any distance.

## Decision

- **Clouds round the globe** (`earth/globe_clouds.rs`) are a made-up day of weather: noise laid on
  the sphere, so that it has no seam and no pinch at the poles, thicker by the equator and in the
  middle latitudes, thin over the desert belts, and wound up by 22 storms, against the clock in the
  north and with it in the south. The picture of 1024 by 512 is made 6 rows a frame the first time
  an eye is over 90 km up. The clouds go round in 16 days. They fade out on the way down, before the
  clouds of the weather over the ground come in, and are hidden on the drawn maps and while clear
  weather is asked for.
- **City lights** (`earth/city_lights.rs`) lie on every town of the atlas where the sun is down, as
  wide as the square root of how many live there, with small ones round the great cities. None lies
  in the sea.
- **The atlas says how many people live in a place** (`AtlasPlace::people`): format version 2.
  Version 1 is still read, and has no lights.
- **From space every tier allows at most an error of 1.5 pixels** (`ERROR_FROM_SPACE_PX`). The whole
  globe is a few dozen tiles.

## Consequences

- The clouds of the globe say nothing of the weather in the world: that is only where the game is.
- An atlas made before has to be made anew for the lights: `earth-pipeline build --only atlas`.
