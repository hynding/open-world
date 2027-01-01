# 1281: The tide runs along the coast

Date: 2026-12-31. Status: accepted.

## Context

The sea rose and fell with the tide but never moved with it. Whatever floats off a real
beach is carried along it, one way for some hours and then the other.

## Decision

- `ow_ocean::StreamRules` has the sea run up the coast, toward the north-west here, while the
  tide rises, and down the coast while it falls: 0.25 m/s for each metre an hour that it
  rises, so about a tenth of a metre a second at the middle of a great tide.
- Moorings of the United States Geological Survey in Santa Monica Bay found 2 to 5 cm/s for
  the largest part of the tide alone, along the shore where it is shallow
  (<https://pubs.usgs.gov/of/2004/1019/chap7.html>). The rule gives somewhat more, so that a
  swimmer notices within some minutes.
- That it turns at high and low water is a simplification. In a tide wave that only
  travels up the coast, the water would run fastest up the coast at high water.
- Near the beach it follows the shore, and it is slower where the sea is shallower than 4 m.
  There is none in pools, ponds and harbours: it runs only where there is open water to
  seaward.
- It is added to the currents of the waves and of a surge, so it carries swimmers, boats with
  someone in them, loose floating things and people adrift.
- The phone's page on the sky says which way the sea runs and how strong the rips are.

## Consequences

- `check_rip` covers the flood and the ebb on every physics engine.
- No water is seen to flow in and out of the mouth of a harbour. In the marina here that
  would be about a tenth of a metre a second.
- Empty boats lie to their anchors and stay.
