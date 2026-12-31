# 1190: Fire stations are halls with two bays

Date: 2026-12-31. Status: accepted.

## Context

Fire engines and ambulances stood before their stations in the open (0349), and the stations
themselves were houses that nobody could walk into. The plans ask for stations with doors and
engines inside (EVT-04, PPL-10).

## Decision

- **A station is a kind of hall**, `Hall::FireStation`, so a map tile stores it as it stores a
  clinic: a building, a wall with a door and how large the rooms are. No format changes, but tiles
  have to be built again to have any. Its number is the seed of its name: "Fire Station 5".
- **The bays follow from the wall.** Where the wall with the door has 5.8 m on each side of it, is
  high enough and the rooms are 12 m deep, `ow-built` leaves out a way through it on both sides of
  the door for people, 3.8 m wide and 3.6 m high, with a ramp down to the ground. Each bay is kept
  free for 11.8 m: an engine is 9.2 m long. A station whose wall is too short has no bays and works
  as before.
- **The doors are things of their own**, hung by the server like those of garages, for the walls of
  a building are not made again while a door moves.
- By day (`emergency.doors_open_from_h` to `doors_open_until_h`, 9 to 17 h) the doors stand open, so
  that whoever walks by sees the engines. By night they go up for who drives through. A player who
  works a door keeps it so for a minute. None comes down on a person or a vehicle.
- Somebody keeps the watch at a desk day and night and says who is out on a call.

## Consequences

- Whoever reads tiles sees two more ways through a wall: physics, light, rain and officers of the
  police needed nothing new.
- A station keeps its engine when its wall is knocked in, and loses both when it falls.

## Considered

Bays as buildings of their own beside the station: the map has no room for them. One wide door for
both: no engine would stand beside the door for people, and a door 8 m wide has to lie under a
ceiling 8 m deep.
