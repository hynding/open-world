# 0010: The built layer, regional tilesets and world states

Status: accepted, 2026-12-18.

## Context

Phase 2 puts buildings, roads, trees and place names on the terrain. A city
has far too many of them to send as finished meshes, they exist only where a
region has been built, and the Palisades must be showable both as it stood
before January 2025 and, on request, afterwards, without two copies of
everything that did not change.

## Decision

- **A new core crate, `ow-built`, owns the built tile.** It sits after
  `ow-terrain` in `ci/layers.txt` and depends on `ow-math`, `ow-geo` and
  `ow-wire` only. A built tile (`OWBT`, version 1) holds what is there, not
  how it looks: building outlines with base, height, roof shape and colours;
  road centre lines with width and kind; trees; and names. Positions are
  steps of a ten-millionth of a degree from the tile's corner and heights are
  centimetres, both as varints. The same crate turns a tile into flat-shaded
  meshes with colour on the vertices, so the client and any tool agree on
  the shapes.
- **Heights are baked in.** Every base and road point carries its height
  above the ellipsoid, set by the pipeline from the finest terrain. The
  client never has to wait for terrain to place a building.
- **A tileset may cover only a region.** `TilesetIndex::roots` gives the
  tiles of the coarsest level present, and the streamer starts from those.
  A regional root that is too small on screen to matter, or out of view, is
  not asked for at all, so the built layer costs nothing from orbit.
- **Detail is a chain of levels, as for terrain.** The pipeline writes each
  coarser level with fewer, simpler things. The index's `samples` value says
  how coarse a tile is for its size, which decides the distance at which the
  next level replaces it.
- **One streaming layer, many kinds of content.** `ow-runtime::earth` has a
  single tile layer that reads the index, asks, builds, shows and evicts.
  Terrain and the built layer are two kinds of content for it. All layers
  share one inbox of geodata answers per frame, because the port hands each
  answer out once.
- **World states fall back to `base`.** A layer is asked for in the chosen
  state first and in `base` when the tileset has no such layer. A state
  therefore holds only the layers that differ. Falling back tile by tile
  inside a layer is left for when a state needs it.
- **Materials can ask for a depth bias.** `MaterialDesc::depth_bias_fraction`
  treats a surface as nearer by a fraction of its distance. Roads use it to
  stay on top of ground that is drawn with less detail than the heights they
  were laid on. The null adapter accepts it and conformance checks it.
- **Names go through the interface port.** The viewer projects the names of
  the tiles being drawn, keeps the most important that do not overlap, and
  submits them as text widgets with the data credit. No new port call was
  needed.
- **Open water is terrain with a smoother surface for now.** A terrain tile
  lying wholly at sea level is drawn with low roughness so it shines under
  the sun. Waves, shore foam and depth colour belong to the water work in a
  later phase.

## Consequences

- The built layer is optional: a tileset without one draws bare terrain and
  logs a note, not a warning.
- Flat shading with vertex colours means three materials serve a whole city,
  but there are no textures on walls yet. The model library replaces
  important buildings later; the tile format has a version number for that.
- The built layer has its own memory share (half the tier's tile budget) on
  top of the terrain's.
- A coast tile that holds both land and sea is not shiny; the seam is
  visible in strong sun glint. Accepted until water has its own surface.
