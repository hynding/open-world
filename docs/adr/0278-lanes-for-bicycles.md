# 0278: Wide streets have lanes for bicycles

Date: 2026-12-28. Status: accepted.

## Context

The map says how wide a street is and whether it goes one way, and not whether bicycles have a
lane there. People on bicycles in traffic already keep 0.9 m from the edge, on bare asphalt.

## Decision

- A street that collects traffic, goes both ways and is at least 10 m wide has a lane 1.6 m wide
  on each side. The map's secondary roads are the ones that wide.
- It is painted with the other lines of a street, by whoever draws it: a white line, a bicycle and
  an arrow every 65 m, and green for 14 m before the line where cars stop.
- Nothing else changes: cars keep to the middle of their half, which leaves the lane clear, and
  bicycles ride where they did, which is now in it.

## Consequences

- No tile is made again and nothing more is sent.
- A street that has such lanes in the world but is mapped as a smaller road has none here.
