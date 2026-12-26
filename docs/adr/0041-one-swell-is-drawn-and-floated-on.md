# 0041: One swell is drawn and floated on

Status: accepted, 2026-12-25. Goes on from 0038.

## Context

The sea glittered but had no height: the server kept it calm because the
renderer could not move a surface, and a boat bobbing on a flat sheet
looks worse than one that lies still. Storms did not roughen it.

## Decision

- **Four trains of swell**, 120 to 48 m from crest to crest, made once from
  a fixed seed (`ow_ocean::swell`). A whole number of waves crosses a tile
  of level 15, as with the ripples. `ow_runtime::sea` holds the one copy
  that the server's `Ocean` and the drawn tiles are both made from, on a
  flat map in which a tile is the same size everywhere.
- **Only their height changes.** `SeaRules` ("sea") adds the wind's own sea
  to a swell of 0.6 m from far away, by energies, and the sea takes a
  minute to answer. Lengths and periods stay, so nothing jumps.
- **The server tells the height** in the player's status, and the client
  draws the waves at the server's own time. A material of the render port
  gains `swell`, and `set_sea` gives the moment, the height and how steep
  the ripples are, once a frame.
- **Shallow water holds waves down** to half its depth on either side. The
  drawn mesh carries the depth in the alpha of its vertex colours.
- **A boat lies on the slope** of the water under it, a little flatter.

## Consequences

- Water tiles of levels 14 and 15 have a vertex for every sample of the
  terrain, 16 times as many as before; the coarser ones stay flat, and the
  swell fades out between 700 and 1,400 m from the eye.
- The checks from before hold the sea level with the rule `sea.waves 0`, so
  that they measure to the centimetre; `check_waves` turns it on.
- The breakers that are surfed stay their own thing and are not drawn as
  part of the swell. Nor do waves break, run up the sand, push a hull
  along, or reach the submersible.
- The thin renderer draws the sea flat.
- A session whose clock runs faster or slower than real time (the time
  scale of the simulation, not the hour of day) would draw the waves at
  the wrong moment. Nothing uses that yet.
