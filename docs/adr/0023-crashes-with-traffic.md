# 0023: Crashes with cars in traffic

Status: accepted, 2026-12-19.

## Context

Cars in traffic follow their lanes on rails. A player's car that met
one was stopped by its body where the physics adapter has bodies, and
went through it where it has none; either way the car in traffic took
no notice.

## Decision

- **A player's car that closes on a car in traffic faster than
  `traffic.crash_from_m_s` has run into it.** Touching is worked out
  here, the same on every physics adapter: the car in traffic is two
  discs, one at each end, against the player's car as a box.
- **The two are taken to be of one mass and to stick**: each loses half
  the closing speed. The player's car is slowed by that, and its damage
  and its driver's harm follow from the loss of speed as in any crash.
- **The car in traffic is not shoved**, being on rails. It loses
  strength by the same rule as the player's car, is painted darker for
  it, and stops where it is for `traffic.stopped_after_crash_s`. The
  cars behind queue.
- **With less than `traffic.wreck_below` of its strength left it is a
  wreck**: it stands in the road until it is towed away after
  `traffic.wreck_cleared_s`.
- **Someone calls the police**: `law.collision_heat` of attention, so
  one crash earns a warning and more send an officer.
- A `TrafficWatch` resource tells checks and tools how the traffic has
  fared.

## Consequences

- Where the physics adapter has bodies, the body of the car in traffic
  takes the rest of the player's speed: running into traffic is harder
  on a player's car there than the half this rule takes.
- Drivers in traffic do not run into each other or into a player's
  parked car: they stop for what is in their lane.
- A stopped car and a wreck are not kept in a saved game.

## Not yet done

- Cars in traffic that are shoved, spun or pushed off the road.
- Drivers who get out, exchange details, or drive off in a panic.
- Parts that come off, glass, and fire from a crash.
- The aeroplane, boat and motorcycle running into traffic.
