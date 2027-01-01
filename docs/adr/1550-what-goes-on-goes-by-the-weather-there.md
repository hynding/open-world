# 1550: What goes on at a place goes by the weather there

Status: accepted
Date: 2027-01-01

## Context

Fronts, low cloud and height give places a few kilometres apart different weather. The server had
one weather for what goes on in the world: that of the first player. Markets, festivals, concerts,
parades, courts, golf, builders, window cleaners, wild animals, fires and the grip of cars nobody is
in went by it. Where the first player stood in the rain, a festival in the sun closed before the eyes
of somebody else, and where the first player flew high over the sea, it was cold in every street.

## Decision

- Each player has the weather they are in and the weather on the ground below them. They differ
  more than 20 m up.
- Whatever goes on at a place goes by the weather on the ground at whichever player is nearest to it.
  `PlayServer::weather_near` answers for one place, `skies` for many in a tick.
- What the town does by the hour is worked out as one `Turn` for each player, and each market, stage,
  race or street asks `StreetTurns::at` for that of where it stands.
- What there is one of in the world counts by the share of the players it is near: lightning that cuts
  the power, and gusts that take the masts down. A storm does not darken the world more often for
  there being more players.
- Fireworks and the air show are told to each player by the weather below them.

## Consequences

- Two players side by side have weather that differs by nothing one can notice, so they see the same.
- A street halfway between two players far apart follows the nearer one. Nobody is there to see it.
- `PlayServer::weather` is still that of the first player. It is for the log and for what has no place.
