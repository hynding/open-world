# 0328: Drivers keep going round a car that somebody has just got into

Date: 2026-12-29. Status: accepted.

## Context

A driver who was going round a parked car steered back into it as soon as a player got in: a car
somebody drives was taken to be narrow, since it moves as it likes. The gate step `play-crash`
found it.

## Decision

- A car that stands is gone round at its full width, whoever sits in it.
- A driver does not move across the road into line with something they are about to go past, for
  two seconds ahead at their speed.

## Consequences

- Drivers stay out a little longer beside a car that pulls away with them.
