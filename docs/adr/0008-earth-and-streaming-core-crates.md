# 0008: Core crates for the Earth, terrain, streaming and sky

Status: accepted, 2026-12-18.

## Context

Phase 1 streams real terrain from a globe view down to street level. The
rules for that (where things are on the Earth, what a terrain tile is, which
tiles to draw and load, where the sun is) must be the same for every renderer
and data source, so they belong in the core and use only the standard library.

## Decision

Four crates join the core, in this order after `ow-math`:

| Crate | Holds | May use |
| --- | --- | --- |
| `ow-geo` | WGS 84 ellipsoid, Earth-centred and local frames, transverse Mercator, quadtree tile addresses | `ow-math` |
| `ow-terrain` | The terrain tile file format and the mesh built from a tile | `ow-math`, `ow-geo`, `ow-wire` |
| `ow-world` | Tile selection by screen error, the request queue, the memory budget, quality tiers, the frame governor, the tileset index | `ow-math`, `ow-geo`, `ow-terrain` |
| `ow-sky` | The calendar, the sun's position, the colour and brightness of sun and sky | `ow-math`, `ow-geo` |

Choices made inside them:

- **World positions are Earth-centred, Earth-fixed metres.** A local frame
  has +X east, +Y up and -Z north, matching the rule that things face -Z.
- **The tile quadtree is geographic.** Level 0 is two hemispheres; a tile at
  level n is 180 / 2^n degrees square. Rows count north from the south pole.
- **Heights are above the ellipsoid, and source heights above sea level are
  used as they are.** The difference between the two (about 35 m near Los
  Angeles) shifts the whole world vertically by the same amount and is
  invisible. A geoid model can be added to the pipeline without changing the
  tile format.
- **A terrain tile carries a one-sample ring from its neighbours**, so that
  both sides of a tile edge are lit identically. Edges share exact heights,
  and skirts hide the step between levels of detail.
- **Streaming is a state machine with no input or output.** `TileStreamer`
  is told when tiles arrive and answers with what to draw, request, cancel
  and free. A tile is replaced by its children only when every child in view
  has loaded, so the ground never shows a hole.
- **The sky colours are a fit, not an atmosphere simulation.** The sun's
  position is real. The weather work in phase 4 replaces the colour model
  behind the same interface.

## Consequences

`ci/layers.txt` lists the new crates. The runtime turns streaming decisions
into port calls; adapters and the data pipeline in open-world-earth read and
write the tile format defined here.
