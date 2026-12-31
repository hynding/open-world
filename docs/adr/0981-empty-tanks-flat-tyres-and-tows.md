# 0981: Empty tanks, flat tyres and tows

Status: accepted
Date: 2026-12-31

## Context

A broken-down car always had a hose off its engine, and anybody could put it right with bare
hands.

## Decision

- **A car stands because of its engine, an empty tank or battery, or a flat tyre**, by shares
  that are rules (`breakdown.empty_share`, `breakdown.tyre_share`).
- **Each fault takes what it would take.** A can of petrol for a tank; a car jack for a wheel,
  and a spare wheel unless the driver has one along. The prompt says what is missing. The jack
  is kept and the rest is used up.
- **The driver pays for the work and one and a half times what was used up**, so help is never
  given at a loss.
- **A tow truck lifts any of them** and takes it to a gas station or a charging post, where the
  driver pays by the distance. That is the only help for an empty battery.
- **Two new items**, `car-jack` and `spare-wheel`, are sold at hardware stores and gas stations. They also change a
  wheel on a player's own car.
- **Breakdowns stay rare**: one in 15 minutes on average near the players, never two at once. A
  car that runs dry sooner than 5 minutes after the last one gets by on fumes.

## Consequences

- Two new models are sent as things that are shown, so the version of the play messages rises.
- A towed car's driver rides along unseen.
- Petrol poured in or a wheel put on by a player is forgotten when the car drives out of sight.
