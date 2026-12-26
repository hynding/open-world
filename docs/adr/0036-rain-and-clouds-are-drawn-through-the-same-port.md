# 0036: Rain and clouds are drawn through the same port

Status: accepted, 2026-12-25.

## Context

Weather greyed the light and the sky, wetted the road and filled the
status line, but no rain fell and no cloud was to be seen (decision
0014). The renderer port offers meshes, textures and surfaces, not
particles or a sky.

## Decision

- **No new port.** Both are ordinary meshes that the viewer makes and
  moves (`RainLayer`, `CloudLayer`), so every renderer draws them alike.
- **Rain is blocks of streaks.** A block 14 m across holds 260 streaks.
  Eighteen copies fill the air round the camera, fall at 8.5 m/s, drift and
  lean with the wind, and come in at the top as they leave at the bottom.
  Moderate and heavy rain add a second and a third set.
- **Clouds are one layer** 1,500 m up: noise cut at the level that makes
  as much of it cloud as the weather says, on a disc 120 km across that
  bends with the Earth and fades toward the horizon. It repeats every 9 km
  and moves with the wind. Its colour follows the light.

## Consequences

- Heavy rain is 54 copies of a block of 1,040 triangles. That has not been
  measured on a real graphics card.
- Rain also falls under roofs and bridges and makes no splashes.
- Clouds are flat. They cast no shadow on the ground, and an aeroplane
  goes through the layer as through paper. Above 25 km they are not drawn.
- Nothing is drawn while the player is under the water.
