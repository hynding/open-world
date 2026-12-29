# 0420: Houses have an upstairs

Status: accepted. Changes 0159 and 0170.

## Context

A house a player owned was one room, however high it was. Its windows were a picture on the outside
wall, and at the back of a deep house its one lamp gave hardly any light.

## Decision

- **A house that stands open has a room on each of its storeys**, up to four. The storeys are where
  the rows of windows are, so a floor never crosses a window.
- **One straight flight of stairs goes up along a wall**, with steps at most 19 cm high, room to
  stand at both ends, headroom, and a rail round the gap above. A house with no wall long enough for
  one keeps its single storey, rather than having rooms nobody can get to.
- **The windows of those rooms are real holes in the wall**, seen through from both sides. They are
  solid until they are broken ([0421](0421-windows-of-houses-and-offices-break.md)).
- **Each room has as many lamps as it needs**, at most 6.5 m apart. Up to four of them are lights at
  one time, those of the storey the eye is on first.
- **Whoever saves the game upstairs is upstairs when it is carried on.** They wait up to 90 ticks
  for the floor, which is there only once the door has been opened.
- Sleeping things are upstairs, and the kitchen is down.

The rooms are worked out by `ow_built::home_rooms` from the building alone, the same for everybody.
Map tiles are as they were.

## Consequences

- Of the open houses at least 7 m high in the region, about three in four have stairs. The others
  are too narrow for a flight.
- Rooms still go only 8 m in from the front door. What is behind that is closed off.
- Lamps shine through floors, because none of these lights casts a shadow.
- Only houses that somebody owns are open.
