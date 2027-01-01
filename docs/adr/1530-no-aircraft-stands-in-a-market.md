# 1530: No aircraft is parked where a market is held

Date: 2027-01-01. Status: accepted.

## Context

An aeroplane and a helicopter are parked near where a game starts, wherever there is room. A street
for people on foot has no cars and few things in it, so it looked like room. On market days stalls
are put out there: the aeroplane stood with its wings over them, and whoever pressed E at a booth
to throw rings flew away instead. Where markets are held is known only some time after the streets
are, and by then the aircraft are parked.

## Decision

- **Where stalls have their places, held today or not, is no room for an aircraft**
  (`off_markets` in `play/server/craft.rs`).
- **When a market is found under an aircraft that nobody has used, the aircraft is taken away**
  (`take_aircraft_off_markets`). One that somebody has flown or sits in stays where they left it.
- **A booth with a game counts as something at hand**, and comes before an aircraft as trees and
  tents do ([1301](1301-what-is-at-hand-comes-before-an-aircraft.md)).

## Consequences

- A game that starts in such a street has no aeroplane, and sometimes no helicopter, beside it.
- An aircraft may be seen for the first seconds of such a game and then be gone.
- A new sort of place that is set up only now and then needs the same two questions: when an
  aircraft is parked, and when the place becomes known.
