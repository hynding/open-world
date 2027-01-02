# 0218: Electric cars charge at street lights

Date: 2026-12-26. Status: accepted.

## Context

The plan asks for fuel and charging. Every car had an engine. The map release used here says
nothing about charging points, but Los Angeles has several hundred on its street lights, and
the street lights are placed by a rule that every player and server shares.

## Decision

- About one car in eight is electric: a kind of car with its own shape, told like the other
  kinds from the paint it was made in. A car painted since stays what it was, because the
  paint it was made in is kept.
- An electric car has one gear, pulls hardest from a stand, and gives something back to its
  battery when it brakes. The model says so with an engine that turns 0 times a minute, so
  the client's own lead, the sounds and the words on the screen need nothing new sent.
- One street light in five has a box on its post. A car within the cable's reach of one is
  charged there, by whoever plugs it in and for money, as the electricity flows. It ends
  when the battery is full, someone gets in, the money or the mains run out, or the light
  is knocked down.
- A battery lasts about as long as a tank, and both run down `fuel.burns` times faster than
  in life. Charging is `electric.quickens` times faster: about two minutes for all of it.
- Petrol poured by hand is refused. A driver who stops with little charge is told how far
  the nearest post is and which way.

## Consequences

- Nothing is added to play messages or to saves.
- A charge that is under way is of the session: it is not carried over to a neighbouring
  server or into a save. What has flowed is.
- Traffic uses no petrol and no charge, as before.
- The cable is not drawn.
- `check_charging` plays it on every physics engine.
