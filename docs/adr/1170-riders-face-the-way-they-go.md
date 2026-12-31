# 1170: Riders face the way they go

Date: 2026-12-31. Status: accepted. Goes on from 0990 and 1090.

## Context

The newest features were played in a browser. Whoever drove a train looked east while it went
north, and backwards once they had gone to its other end. The view keeps behind what a player
sits in by the way their body faces, and for whoever is on a bus, a cab, a tram or a train the
server turned the body to where they looked. So the view followed itself.

At the end of a track the driver read "Limit 0 km/h", which sounds like a fault. The line in which
a player types what they say stayed in English for those who play in Spanish or Arabic, though
its words are in both phrase books.

## Decision

- A `Carrier` says which way it goes (`heading_rad`), and whoever is on it faces that way. Whoever
  drives a tram or a train faces the way of its front, which in a bend is not that of its middle.
- What they look at still says by which side they get off, since that is the heading of their
  input and not of their body.
- A driver whose train stands where the track goes no farther reads "The track ends here".
- `Hud::talk_widgets` is given what puts words in the player's language, and uses it for its own
  words only. What people type and say stays as it is.

## Consequences

- The view turns with a bus, a cab, a tram and a train, and leaves whoever looks about to
  themselves, as in a car.
- Something new that carries people must say which way it goes.
- Friends see a passenger sit facing ahead.
