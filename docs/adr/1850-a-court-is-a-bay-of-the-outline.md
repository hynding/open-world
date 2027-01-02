# 1850: A court is a bay of a building's outline

Status: accepted
Date: 2027-01-02

## Context

A building in a tile has one outline. The holes that the map has in some were thrown away, so
every courtyard was full of building. Rooms, windows, walls that break, falling, roofs, the
camera, rain, plants and townspeople all ask that one outline what is inside and where walls are.

## Decision

- A court is a bay of the outline: it goes in along a cut, round the court and out again along the
  other side. Whoever asks for the floor or for what is inside has it right without knowing.
- A `Court` of the building names the two walls of its cut and how high the way in is open. With a
  height the cut is a passage, and the building goes on over it. With none it is a seam 3 cm wide
  that is not drawn and that nobody meets.
- Nothing looks out of the walls of a cut, none of their sections can be knocked in, and no door or
  shop is in a wall that does not look out (`Building::looks_out`).
- What goes along the walls or the roof goes by rings (`rings_of`, `covered`), one for the outside
  and one for each court. Ridged roofs go round a court where the walls are square to each other.
  Other roofs over a court are flat.
- `stand_round` makes the outline and keeps the first corner, which a building is known by.
- Slabs lie in courts as a paved area of the kind `Courtyard`.
- The camera keeps under the ceiling of a passage.

## Consequences

- Built tiles have a new version and must be made again. Older ones are still read.
- Houses that are torn down and built anew, and sites of new blocks, leave out buildings with a
  court. A building with a court that is picked up keeps the court and loses the passage's ceiling.
