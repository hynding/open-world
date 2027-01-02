# 1644: A car carrier holds a car by its four wheels

Date: 2027-01-01. Status: accepted. Builds on the hitches of trailers and tow trucks.

## Context

A car on the flat bed of a truck has to stay there in bends and under the brakes, come along in a
saved game and go alike on every physics adapter. Left to its own tyres it slides off: they are
worked out against the road, and not against something that moves.

## Decision

- **`CarKind::CarCarrier`** is a kind of car like the others, known by its paint and its size.
- **`ow_vehicles::Aboard`** says where each wheel of a car stands on the bed, and where it is while
  so many metres of cable are out: behind the bed it comes up from the road over a slope. The same
  forces as in a hitch hold the four wheels there, and the weight of the car is held up by the same
  amount. Its own tyres do nothing meanwhile. No joint is asked of the physics port.
- The carrier bears what stands on its bed; on the slope the road bears its share.
- It stands still while its winch turns, unless its driver drives on.
- A saved game says where both stood. A car whose end is over its place on a bed is put back there.

## Consequences

- The slope is not drawn: wheels are seen to rise behind the bed.
- One car at a time, no larger than a van, and with nobody at its wheel.
- `check_hitch` winches a car up, drives with it, carries on from a save and lets it roll off.
