# 0341: Police on patrol mind how players drive

Date: 2026-12-30. Status: accepted. Amends 0710.

## Context

The police came only after harm was done. A player could drive through a town at
150 km/h and over every red light, and nothing followed, though the lights and
the speeds of the roads are what everybody else in traffic goes by.

## Decision

- **Some of the cars in traffic are police cars** (`law.patrol_share`, 2 %). They
  drive as everybody else does. Which ones follows from the car's own number, so a
  place has the same traffic as before.
- **They mind two things**: driving faster than `law.too_fast_times` (1.4) the
  usual speed of the road for a second and a half, and going over the line of a
  light that has been red for a moment at 5 m/s or more. Slower than that is a turn
  to the right, which is allowed there.
- **Only what they see counts**: a car within 90 m with nothing solid between.
- **The car that saw it is the one that comes**, with its siren on, and tells the
  player to pull over. Whoever does pays for that and drives on; whoever does not is
  treated as before.
- **Whoever plays a challenge is let be**: its clock asks for speed.

## Consequences

- The police car ahead is a reason to slow down, and the mirror is worth a look.
- The lanes near a player who drives are looked through ten times a second. Lanes
  that are too far off are ruled out by their ends.
- Only cars are minded so far.

## Left out

Riders of motorcycles, driving on the wrong side, stop signs, warnings instead of a
penalty, and speed limits shown on signs.
