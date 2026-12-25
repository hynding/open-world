# 0094: The sun casts shadows where the device can draw them

Date: 2026-12-25. Status: accepted.

## Context

The renderer could draw shadows from the start, and nothing asked it to:
streets looked flat, and cars and people seemed to float.

## Decision

- A light says how far from the camera its shadows are drawn
  (`LightDesc::shadows_to_m`, in place of a yes or no). Zero draws none.
- Each quality tier has its own reach: none on low, 120 metres on medium, 250
  on high and 500 on ultra. Software rendering is always low.
- When detail has been cut to a third to hold the frame rate, the shadows go
  too, and come back once the device has kept up in full detail for a minute.
- None are drawn by moonlight or from more than 1,500 metres up.
- Buildings, walls, trees, posts, people and vehicles cast them. Terrain,
  roads, clouds and rain do not.

## Consequences

- Cloud softens the picture by dimming the sun, not by blurring the edges.
- Hills do not shade the valleys behind them.
- What shadows cost on a real graphics card is not yet measured.
