# 1410: Stunts come from how a thing rides, and are measured beside it

Status: accepted
Date: 2027-01-01

## Context

The vehicle plan has wheelies, stoppies, flips and long jumps, the character plan base jumps and
flights close to the ground. Bikes followed the ground like a train its rails: they could neither
leave it nor stand on one wheel, so nothing of this could happen, however well somebody rode.

## Decision

- How a bike goes up on a wheel, leaves the ground, turns over and lands is `ow_vehicles::Flight`,
  a small state beside the bike's own. It is stepped in the core, so that server and client reckon
  it alike and the client can lead. Its figures are in the `stunt` rules.
- A bike leaves the ground where that falls away faster than its springs follow. How fast that is
  and how hard it may land belongs to the bike: a dirt bike lands harder than a scooter.
- What counts as a stunt is `ow_games::StuntTally`, which is told how a player moves and nothing
  else. It knows no vehicle, so that a new one needs no change there. Its figures are in `stunts`.
- Only what ends well counts. The best of each kind is kept with the player.
- The controls that lean a rider are those that are there: crouch leans back, sprint forward.

## Consequences

- No new message: the client reckons how a bike is tilted from its own lead, and everybody else
  sees it turned.
- Saves keep the best stunts, and a player who changes servers takes them along: both formats have
  a new version.
- A challenge can ask for one: `step stunt wheelie 40 | ...`.
- Cars do not go up on two wheels, and they turn over only as the physics engine has them.
