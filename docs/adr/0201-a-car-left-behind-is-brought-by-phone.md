# 0201: A car left behind is brought by phone

Date: 2026-12-26. Status: accepted.

## Context

A player who takes a cab, a tram or a flight leaves their car behind, and the map is
large. The phone (0194) already calls cabs.

## Decision

- The phone's fifth line has the car its owner drove last brought to them, for
  `cab.brings_dollars`, after `cab.brings_after_s` seconds. The drive is not shown.
- The car is the same one, with its paint, dents, fuel and parts. It is put on dry,
  level ground off the road, clear of people and other cars, within 60 m.
- One that somebody drives, tows or mends is not brought, nor one that stands close by.
- They pay when it is there. `cab.brings_cars = 0` turns it off.

## Consequences

- Which car it was is not saved, and is forgotten when its owner crosses to another
  server.
