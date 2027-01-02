# 0319: Paragliders are flown along a way through the air, as airliners are

Status: accepted
Date: 2026-12-29

## Context

Airliners and an airship take ways through the air that the map names (0302), and where each is
follows from the time everybody shares. The hills over the Palisades had nobody in the air.

## Decision

- `AirSort::Paraglider` is a third sort that takes such a way: somebody who hangs under a bent wing
  of cloth, in one of five looks.
- A paraglider leans into its turns by as much as the turn at its speed asks for.
- They fly from 10:00 to 18:30, and nobody goes up in gusts of 9 m/s or more. They are drawn within
  6 km and make no sound.

## Consequences

- Nothing is sent, and no message changes.
- A map names their way itself, so that it climbs in circles and lands somewhere sensible.
- One is there from where it takes off to where it lands and not before or after. Nobody can meet
  or board one.
