# 1800: What lies below the ground follows from a geologic map and from how the ground lies

Status: accepted
Date: 2027-01-01

## Context

The plan asks for soil and rock that differ from place to place. The ground was earth all the way
down, and sand near the sea. Free reshaping of terrain is left out by the plan, and stays so.

## Decision

- A terrain tile may carry one of fourteen formations for each of a grid of equal squares: what a
  geologic map has there, such as an old fan, a landslide, sandstone or slate. Nothing else is stored.
- `Below` is worked out from that wherever it is asked for: two soils and how deep the upper one is,
  the rock and how deep under the surface it begins. Soil over rock is thinner the steeper the ground
  is and deeper in hollows, and varies over about 14 m by numbers that come from the place alone. So
  the server and every client have the same ground without a message.
- The edges between formations wander by up to half a square, so that the squares are not seen.
- A place of which a map says nothing is earth all the way down, as before. By the sea it is sand,
  whatever a map says.

## Consequences

- Terrain tiles have a new version and must be made again. Tiles without formations are written as
  the version before, to the byte.
- A source maps its own names onto the fourteen formations; see open-world-earth 1600.
- Soil depth is our estimate. No map of it is used, and nothing here is fit for building on.
