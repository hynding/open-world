# 0090: Buildings differ in front, door and roof

Date: 2026-12-25. Status: accepted. Changes part of 0049.

## Context

Every wall had the same stucco with the same windows, only houses with four
corners had a pitched roof, and only shops had a door. A street of houses, a
street of flats and a street of offices looked alike. The map gives outlines,
heights, a few colours, and little else.

## Decision

- There are four kinds of front: boards, stucco, glass and brick. A low
  building on little ground is a house of boards or of stucco. A tower is of glass or
  stucco. A low building on much ground is more often of brick. The rest are
  mostly stucco. The choice comes from the building's size and place, so
  everybody who holds the tile sees the same, and nothing is added to it.
- The four pictures lie side by side in one texture of 1,024 pixels a side, so
  all buildings of a tile are still one mesh with one material. A picture can
  then not repeat over a wall by itself: a wall longer or higher than eight
  bays or storeys is cut where the picture begins again. The part of the
  picture a wall begins in is chosen so that it is cut the fewest times.
- A building without a shop has a door in the longest of the walls nearest a
  street that they look on. A house has a garage behind it if an alley is
  near, else beside its door if the wall is long enough. The door is as high
  as the street before it, since the tile does not have the ground.
- Doors are drawn only (`buildings_look_as`). Nobody can go in by them, and
  they stand 5 cm out, so they are not part of what is solid.
- The outline of a house with square corners is cut into the largest
  rectangles that fit in it. Each gets a roof of its own of the same slope,
  with eaves. Where wings meet the higher roof shows, which makes the valley.
- Flat roofs from 260 square metres on have machines, and a stair house where
  the building is high. These are solid.

## Consequences

- A house's mesh is about twice as large as it was.
- A building of many corners that are not square still has a flat roof.
- Real materials, where the map comes to have them, can replace the choice of
  front without a change to the pictures.
