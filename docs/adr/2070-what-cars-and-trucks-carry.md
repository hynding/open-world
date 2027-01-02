# 2070: What cars and trucks carry, and how full the library is

Date: 2027-01-02. Status: accepted. Adds to 1980.

## Context

The plan asks for some 3,460 models and the library of things, `ow-props`, had 2,341 of them. That reads as
1,120 missing. It is not so: the 3,460 are spread over twelve kinds, and the library serves six of them.

| Kind | Planned | Where it is made |
| --- | --- | --- |
| Street furniture, natural objects, interior furniture, handheld items, props, machines | 1,800 | `ow-props`: 2,341 |
| Building kit, landmarks, plants, vehicles, people parts, animals | 1,660 | by the building rules, the landmark crate, the plant, vehicle, body and beast meshes |

The library is past its share by more than five hundred. Another 1,120 things would be made for the number, and
each costs the download and somebody's eye in the lists of the place editor. What a player still saw too
little of were people who differ, cars that are more than paint, and buildings known from afar.

## Decision

- No more sets are made to reach the number. A model is added when a place or a feature wants it.
- The eleventh set is 28 loads for vehicles here, 44 things people wear (2071), and the landmarks that whoever
  makes a world gives it.
- A load is a model like any other, so the place editor and mods have it too. Where it is on a vehicle, which
  kinds carry it and on how many of a hundred is a table in `car_loads.rs`.
- The open tent is for the place editor alone: nobody drives with it open.
- Which vehicle carries what is worked out from its number by whoever draws it. Nothing is sent or kept, and
  everybody sees the same.
- A vehicle first seen within 25 m carries nothing for as long as it is remembered. Otherwise the car a player has just
  bought, or fetched from a garage, would come with a kayak.
- Sports cars, tow trucks, police cars, golf carts and trailers carry nothing. A car that is crushed on any side
  has lost its load.

## Consequences

- The library has 2,373 models: 2,369 of the plan's list and four of a substation.
- Loads are seen and not felt: they weigh nothing, nobody can take them off, and a player who climbs into a
  loaded bed stands in the hay. They go wherever the car fits, also under a low roof.
- Two players who meet a car at different distances can see it with and without its load.
