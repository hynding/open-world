# 1263: Platforms tell when a tram comes

Date: 2026-12-31. Status: accepted.

## Context

Bus stops told when the next bus comes. A tram platform told nothing, so a new player could not
tell a stop in use from an empty one, or which of two platforms to wait on.

## Decision

- **A platform tells the next tram,** in minutes, or that one is in, and whether that is at the
  other platform. The time is worked out from the trams on the track and those due, with what each
  stop on the way costs.
- **Only on the platform.** It is told within 60 m of a stop, on the platform's own height and within
  7 m of the track, so nobody reads it on the street below a raised one.
- Trams that a player drives are left out, as nobody knows where they will stop.

## Consequences

- The time is an estimate: a car on a crossing makes a tram later than it was told.
- Railway platforms do not tell this yet.
