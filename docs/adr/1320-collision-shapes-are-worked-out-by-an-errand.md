# 1320: Collision shapes are worked out by an errand

Status: accepted
Date: 2027-01-01

## Context

While a street loaded in a page, working out what there is to run into took 0.7 s of its one thread,
in pieces of up to a quarter of a second. Nobody can stand in a street before that is done. A page's
helpers (record 0431) share no memory with it, and a `ReadyShape` is a value of the physics library.

## Decision

- `PhysicsPort::shape_packer` says how a ready shape is turned into bytes and back. An adapter that
  can not leaves it out, and its shapes are worked out where they are needed, as before.
- The errands "solid ground" and "solid town" read a tile, take out what a landmark or a player has
  taken out, and bring the shape. They go before all other errands.
- The page makes the rest of the tile once the shape is there. If the errand comes back empty the
  page works the shape out itself.

## Consequences

- The bytes are no format: both ends are always the same build, so there is no version number.
- A new thing that changes a tile before its shape is made has to be written into the errand's input
  as well: `Preparing` in `play/ground.rs` holds both sides together, and a test compares them.
