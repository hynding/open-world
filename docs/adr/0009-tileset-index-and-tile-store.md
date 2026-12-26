# 0009: The tileset index, the tile store and the Earth viewer

Status: accepted, 2026-12-18.

## Context

The streamer must know which tiles exist before it asks for any, or every
view at the edge of a built region costs a failed request per missing tile.
Tiles reach a client in different ways (a folder on disk, a web server, an
in-memory set in tests), but the layout of a tileset is the project's own and
should be written once.

## Decision

- **The geodata port serves a tileset's index.** `request_index` and
  `poll_indexes` join the port, with the same request-and-poll shape as tiles
  (decision 0005). The index is the text format owned by `ow-world`. The null
  adapter and the conformance checks cover it.
- **`ow-tile-store` is a geodata adapter over any storage port.** It lives in
  the adapter kit, uses only the standard library, and owns the layout
  `layer/state/level/x/y.owt` with `layer/state/index.txt`. A platform then
  only has to supply storage: files on a desktop, fetches in a browser. It
  refuses names that could escape the tileset's folder.
- **The Earth viewer lives in `ow-runtime::earth`.** It is a client module
  made of a fly camera, a terrain layer, a sky layer and an optional scripted
  tour. It talks only to ports, so it runs headless in tests.
- **Tiles are decoded and built on the frame thread for now**, a few per
  frame as the quality tier allows. Moving that work to the task port is
  planned with the phase 2 loading work, when there is more of it to move.
- **The viewer's clock is the host's frame time.** The sun follows a start
  moment plus elapsed frame time at a chosen rate. When the world clock is
  replicated from the server, the viewer will read that instead.
- **Terrain does not cast shadows yet.** Shadows over distances from metres
  to thousands of kilometres need cascades tuned per height; that belongs with
  the phase 3 lighting work.

## Consequences

A new source of tiles needs only a storage adapter. A source that is not a
folder of files (a paid tile service, for example) can still implement the
geodata port directly.
