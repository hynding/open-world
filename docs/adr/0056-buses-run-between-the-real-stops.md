# 0056: Buses run between the real stops

Date: 2026-12-25. Status: accepted. Adds to 0035, 0051 and 0055.

## Context

The map has 821 bus stops in Santa Monica and Pacific Palisades (0055), and
nothing came to them. The map has no bus routes and no timetable: those are in
the operators' own feeds, which are a separate data source with its own licence.

## Decision

- **A bus is a car in traffic that is long.** It keeps to its lane, minds the
  lights and gives way by the same code (0035, 0051). Every car in traffic now
  has its own width and length, which the gaps, the stop lines, passing and
  collisions go by. A bus weighs eight cars, so whoever runs into one loses
  nearly all of their speed and it loses little.
- **Stops belong to lanes.** When a tile arrives, each bus stop and shelter is
  put on the lane by the edge of the nearest main or secondary road, on the
  side it stands on. Stops within 40 m of each other on one lane are one stop:
  several signs often stand for one. A stop over a junction's line is moved
  back to it.
- **Buses wander, and keep to roads with stops.** There is one bus to every
  `traffic.stops_per_bus` stops. At a junction it takes a road that has stops
  if there is one, and goes straight on before it turns. It never moves over to
  pass. This is not a route. Real routes would replace `keep_to_route` and
  nothing else.
- **A bus stands at each stop for `traffic.bus_stands_s`.** Cars behind wait or
  go round it as they do any vehicle that stands.
- **Players can ride.** The use key at the front door pays
  `traffic.bus_fare` and gets them on. The same key asks for the next stop,
  where they are put down on the pavement by the door. Someone on a bus is not
  in the way of traffic, cannot be struck, and is let off if the bus is
  wrecked, taken away or leaves the server's area. The next server then takes
  them over on foot.
- **Townspeople ride too.** One in three of those who walk past a stop waits
  there, for up to five minutes. When a bus stands with its door near, they walk
  to it, get on and are out of the world until it has stood one to three more
  times. Then they step off and walk on along the nearest road. Someone who is
  frightened or struck forgets about the bus.
- **The bus has invented colours** and no operator's name, as with every
  vehicle and shop.

## Consequences

- Play messages are version 19: there is a new activity, riding a bus, and a new
  figure.
- `check_bus` waits at a stop, rides to the next and gets off, and then watches
  until townspeople have got on and off. Every physics adapter runs it.
- The inside of a bus is not drawn: the camera follows from behind.
