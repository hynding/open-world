# 0831: The garage of a house a player owns is a room with a door that opens

Status: accepted. Builds on 0420, 0750 and 0720.

## Context

Garages were painted on the walls of houses. A player who owned one left their car in the street.

## Decision

- **The garage becomes a room once somebody owns the house**, as the front door comes to stand open.
  Four bits of the building's record say so: one that it is a room, and three how much higher its
  floor lies than the painted door, in steps of 0.1 m. The record goes to clients, saves and other
  servers as before. The tiles stay as they are.
- **The server tries the ground first** (`home_parts`): the ground must lie under the whole floor and
  the ramp before the door must come down to it. A house with no room for a car, or whose stairs
  would be lost, keeps the painted door.
- **The rooms of the house are cut back** to one side of the garage, and there is a door between the
  two where they share a wall and their floors are near one height.
- **The door is no part of the mesh.** It is a replicated model with a body of its own while it is
  shut, since a changed record remakes the walls of a whole tile.
- **It opens by itself** for its owner's car within 11 m and shuts when the owner is 15 m away. It
  does not come down on a car or a person. On foot it opens with E, from the street for the owner
  only.
- **Drivers squeeze out** beside the car between two walls, or climb out behind it.

## Consequences

- Of 7,174 sampled houses 4,635 have a painted garage and 3,721 of these become rooms.
- Cars and people that stand where a garage appears are lifted onto its floor.
- Garages of houses nobody owns, and those on alleys, stay painted.
