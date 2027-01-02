# 0241: Blocks have cornices, bands and balconies

Date: 2026-12-27. Status: accepted.

## Context

Walls had pictures of windows and nothing that stood out from them, so blocks looked like
boxes. The map knows only the outline and the height of a building.

## Decision

- A flat-roofed building that is no house has a cornice with a lip round its roof, and one
  of two storeys or more that is not of glass has a band over the ground floor. How far they
  stand out follows what the front is made of. They are drawn close by only, as doors are,
  and nobody runs into them.
- Half of the blocks of flats with stucco fronts have balconies, before every bay or every
  second one, from the first floor up. None is where another building stands within 2.5 m,
  or where the wall is knocked out, or on a block with no street within 60 m.
- Balconies are part of what can be stood on, on the server and on every client alike. They
  are drawn close by only, so that they take no room from the detail of what is far. Like
  the windows they are drawn from the building's place, so tiles do not change.

## Consequences

- A block of flats is up to some hundreds of triangles more, for drawing and for physics.
- A neighbour in the next tile is not seen, and a balcony may reach into it.
