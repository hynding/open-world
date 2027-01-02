# 0264: Car parks, aprons and runways are areas of a built tile

Date: 2026-12-27. Status: accepted.

## Context

The map has 840 car parks in Santa Monica and the Palisades, two square kilometres of them,
and the outline of an airport's aprons, runway and taxiways. None were drawn: between the
buildings of whole blocks, and at Santa Monica Airport, there was bare earth with cars nowhere.

## Decision

- A built tile has areas: an outline with the height of the ground at each corner, and what
  it is (car park, apron, a part of a runway, its end, a part of a taxiway). The format is
  version 7. Older versions still read and have none.
- Bays are not in the tile. `ow-built` lays them out, and everybody who holds the tile comes to
  the same ones: along the lanes that run through a car park, with rows to both sides of each,
  and along its longest side if it has no lanes. A bay with a road, a tree or a building on it
  is left out.
- A bay is a place to park like one at a kerb, numbered after those. The server fills them
  with parked cars by the rule that fills the kerbs.
- The client lays the paving and the paint along the ground it draws, as it does drives: car
  parks within 420 m, runways within 2.5 km, for they are looked for from the air. Coarser tiles
  have runways and taxiways for that.
- What is laid on the ground now follows the triangles that are drawn and not the curved surface
  between the samples (`TerrainTile::mesh_height_m`), and is lifted where the ground bulges between
  two of its corners. Without that the ground showed through in patches.
- Nothing wild grows in an area, nor within 60 m of a runway or a taxiway, where it is mown.

## Consequences

- The paving is a picture: people and cars stand on the ground 2 to 7 cm under it.
- Built tiles have to be made again to have car parks.
- A car park that crosses into another tile knows only the lanes of its own.
