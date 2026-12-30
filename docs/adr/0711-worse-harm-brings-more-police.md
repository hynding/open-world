# 0711: Worse harm brings more police, and a penalty is for what was done

Date: 2026-12-30. Status: accepted. Follows 0710. Amends 0017.

## Context

One officer came whatever a player had done, for the same $250 each time.

## Decision

- **Up to three officers come**: one from 3 units of attention, two from 6 and
  three from 9, by car after the first. From 9 a police helicopter comes as well. It
  comes from 900 m off, circles 65 m up over where the player was seen last and
  tells the officers what it sees. Roofs hide a player from it.
- **Driving on for nine seconds in front of a police car that says to stop** is an
  offence of its own, and again each 25 s.
- **The penalty is a sum of what was done**: $100 for being stopped, and $50 for
  each push, $75 for a blow or a car run into, $100 for something broken, $150 for
  somebody knocked down or for driving on and $300 for a car taken. The player is
  told the worst of it. The fine on the spot for a knock stays as it was.
- **Whoever three officers were after is taken to the nearest police station** and
  let go outside it. Nobody is locked up, and nothing is taken but the penalty.

## Consequences

- All of it is in the `law` rules; `law.helicopter 0` leaves the helicopter out.
- A world gives its police stations in `PlayConfig::police_stations`. With none, a
  player is let go where they were stopped.

## Left out

Road blocks, spike strips laid by the police, arrests for driving too fast, and
time passing while a player is held.
