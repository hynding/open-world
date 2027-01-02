# 1753: Car washes stand where a car can drive through

Date: 2027-01-01. Status: accepted.

## Context

The model of a car wash stood by the edge of some gas stations as an ornament, where no car got to
it, and was one thick post to run into. The map does not say which stations have one.

## Decision

- `yard_things` looks for room by each group of pumps: 7 m from every pump, 3 m from streets, a lane
  of 16 m through the arch with no house, tree, post, fence or thing in it, and a straight way from
  one end of the lane to a pump. The nearest such place gets the arch.
- It is the first thing that is placed, and nothing else goes into its lane. Whoever makes tiles
  checks that the ground is level, as for everything in yards.
- Two legs of it are solid, and cars go between them. Everything else along streets goes on being one
  post in its middle.

## Consequences

- Stations without room have none. In a dense town that is more than half of them.
- Built tiles must be made again. Their format is the same.
