# 1420: Storm drains, tents, fireworks, docks, squares and building sites have sounds

Date: 2027-01-01. Status: accepted.

## Context

Features of the last days were silent: covers of manholes and the drains under them, tents, hands
on bars, what stands at docks, beaches and squares, the food of festivals, and houses that are
taken down and built but for the blows of a hammer. Fireworks only burst. A car that braked hard
before somebody on the wrong side of the road made no noise of it.

## Decision

Nineteen sounds are added to `ow-sound`, each made from arithmetic and measured by its tests like
the others.

Everything is worked out on the client from what it is shown already, so no message changes:

- **Covers and tents** are heard as the open manhole or the tent comes into what the server shows,
  or goes out of it, near the ear. An ear that was put somewhere else a moment ago hears nothing
  of it, because what is new to it was there before. The server says nothing of covers any more.
- **Steps in a drain** come from how fast the player goes there. The water on its floor follows
  the wetness of the ground and the roar follows the rain, with the rain that closes the drains as
  its full strength.
- **Hands** are heard for each reach along bars, up a dome, and on the rungs of a shaft. Whoever
  swings on rings goes faster than hands do and is left out.
- **Fireworks** follow from the shells that are drawn: the pipe as one is let off, a whistle from
  one in five, and the crackle of those that glitter. Where four people or more stand, they marvel
  now and then, and cheer at the end.
- **What stands outdoors** is heard if `squares::heard_of` names it: on power, while it is open,
  or as much as the wind moves it. A new model that should be heard is added there and nowhere
  else.
- **Docks** give the ear places along what floats and the masts of the sailing boats, `floats` and
  `moored_masts` in `ow-built`, which follow from the map.
- **Houses** sound like the stage they are in, only while one of the crew stands at its place, so
  that hours, days off and rain are the server's alone.

## Consequences

- At most four things, three masts, two docks, two stalls and two houses are heard at once, each
  the nearest of its kind.
- Somebody else who climbs a dome is not heard, because their figure is that of anybody who
  climbs.
- A cover that is dragged is heard 45 m away and a tent 25 m, as far as they are sent at all.
