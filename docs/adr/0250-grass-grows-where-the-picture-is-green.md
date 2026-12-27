# 0250: Grass grows where the picture of the ground is green

Date: 2026-12-27. Status: accepted.

## Context

Lawns and parks were a smooth picture. Wild plants (0140s) keep out of towns on purpose, and no
source says where a lawn is to the metre.

## Decision

- Near the camera, tufts of three short blades stand wherever the picture of the ground is
  green, in the colour of the picture under them. They keep off buildings, roads and what is
  paved beside those, drives, paths, pools and creeks.
- They reach 13, 21 or 30 metres at the medium, high and ultra tiers; the low tier has none.
  They are gone when the camera is more than 12 metres up.
- Two patches of 9 metres are made in a frame, on the client alone. Nothing about them is in a
  tile or on the wire, and they cast no shadows.
- `ow_built::paved_ways` and `Road::reaches_m` say what is paved.

## Consequences

- Where the picture turns brown in a dry summer the grass thins out by itself, and it is made
  anew when the season has changed by enough to see.
- The picture has a pixel for each 2.4 metres, so a small bed of flowers in a lawn has grass.
