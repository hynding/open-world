# 1353: Files of other programs come in through the import port, and only into the tools

Status: accepted
Date: 2027-01-01

## Context

The plan asks for CityGML, 3D Tiles, PMTiles, LAS and OpenUSD. None of these is a format for a game:
a city is gigabytes, lies on the globe in one of hundreds of coordinate systems, and is spread over
many files.

## Decision

- **A new port, `ow-port-import`.** It is asked for what is in a file, or for the part of it round a
  place, and gives a plain `ModelData` with the place on the Earth of its origin, if the file says
  so, and with whom to credit.
- **An adapter reads no file by itself.** It asks `SourceFiles` for bytes by name, and whoever calls
  it decides what is there. A file that speaks of `../../secrets` or of an address on the web gets
  nothing.
- **No client and no server has such an adapter.** The tools do, and what they make is an
  ordinary mod. The game keeps one format for models.
- Coordinate systems are worked out in `ow-geo`: UTM on the usual bodies, web Mercator, degrees, and
  the two southern zones of California in metres and feet. For any other, the is left open and whoever imports says where to put it.
- `ow-null` has an adapter for the port, and `ow-conformance` spoils every file of a good example
  1,500 times.

## Consequences

- A new format is one more adapter, and the game does not grow by it.
- Most of the national grids in Lambert's projection are not known, and need a place by hand.
