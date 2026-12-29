# 0430: Lengths, doors and boats' ways are worked out once, and cheaply

Status: accepted
Date: 2026-12-29

## Context

While a neighbourhood loaded, a page in a browser hung for up to 1.4 s at a time. Much of that was
the same few sums:

- `f64::hypot` has no instruction in WebAssembly. The one that is built in works with a fused
  multiply that is done in software there, some fifty times slower than on a desktop.
- The front doors of a tile's houses were searched for again by each thing that goes by them: house
  numbers, bins at the kerb, mail. For each door every other building was measured in full.
- The ways of boats and airliners were worked out from the start for each of them.
- The traffic looked for bus stops and bins in the tick a tile arrived in, though the same search had
  just been done beside the tick.

## Decision

- `ow_math::hypot` is used in place of the method in what runs for each tile or each tick. Outside
  WebAssembly it is the method. In WebAssembly it is the same sum without a fused multiply; both are
  right to within one unit in the last place.
- What is found once is passed on: `kerb_bins_before(tile, doors)`, and the things along the streets,
  the bus stops and the bins in what is worked out of a built tile for the simulation.
- A thing that cannot be near is ruled out by a squared distance before it is measured.
- What is worked out of a tile for the simulation is a list of steps, as what is drawn of it is.

## Consequences

- Tiles look as they did: the meshes, doors, bins, lights and signs of all 3,069 tiles of Santa
  Monica and the Palisades were compared with those made before, and are the same to the bit.
- Somebody who adds a search over the whole of a tile should ask first whether it has been made.
