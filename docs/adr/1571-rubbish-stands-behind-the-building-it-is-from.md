# 1571: Rubbish stands behind the building it is from

Date: 2027-01-01. Status: accepted. Adds to 1290.

## Context

Only houses had things behind them. The backs of shops, restaurants and blocks of flats were bare
walls on bare alleys.

## Decision

- `yard_things` also looks at every building with a place that sells or serves, and at every block of
  flats. One thing stands at each 4 m of the wall that looks away from the front, seven at most, each
  of its own kind, with its back to the wall.
- They keep off the alley and leave a way free for goods. They may be right beside the alley, where
  things in a garden keep 1.2 m from any road.
- Shops have bags, crates, kegs, grease bins, meters and vents; flats have bins and furniture that
  nobody wants.
- The lists of what stands where are data, in `yards/kinds.rs`, apart from how it is placed.
- Streets get a few things put out at the kerb: one or two in each hundred places a thing may stand.

## Consequences

- Whoever makes tiles gets these with the things of yards and needs to do nothing.
- Built tiles must be made again.
