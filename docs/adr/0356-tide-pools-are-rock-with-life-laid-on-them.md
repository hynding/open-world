# 0356. Tide pools are rock, with life laid on them

Date: 2026-12-31. Status: accepted.

## Context

The feature list has tide pools with their animals (LIF-07), and the shore had none.

## Decision

- **A pool is a third kind of stone** of the terrain tile (`Stone::TidePool`), a low rock with a
  hollow. Files keep their format, and those made before are still read. Everything that asks for
  the ground there gets the hollow, so people climb in.
- **What lives there is drawn by the client alone** (`earth/tide_pools.rs`) and follows from the
  rock: mussels and barnacles between the tides, anemones, urchins, stars and lobsters under water.
  Anemones shut when they are dry or somebody is near. Nothing of it is sent or moves anybody.
- **A pool keeps its water** when the sea falls below its rim, and is under the sea when it does not.

## Consequences

- Terrain tiles have to be made anew for the pools. Where they lie is said in the region file.
