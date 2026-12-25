# 0154: Company goes where you go

Date: 2026-12-25. Status: accepted.

## Decision

- **Whoever is hired gets into whatever the player is in that has room**: a
  car, a boat, a submersible, an aeroplane, a helicopter, a bus, a tram or a train, and one
  behind the rider of a motorcycle. A bicycle, a jetpack, a wheel and a
  carousel have no room, and they wait.
- **The player pays each one's fare.** Someone they cannot pay for is left at
  the stop.
- **They are out of the world while they ride**, like people on buses, and
  step out behind the player once the player stands on their own feet.
- **They cross to a neighbouring server** if they are within 40 m, **and are
  kept in saved games**: who they are and how much longer they are paid for.
  Who someone is follows from their number, so nothing else is sent.
- Let go far from home, they walk on along the nearest road there. Someone
  already out on the street with the same number is that one.

Saved games are version 7 and read versions 1 to 6. Messages between servers
are version 7, so every server of a map has to be updated together.

## Consequences

- Nobody is drawn on the seat behind the rider or in the boat.
- A player who jumps from an aeroplane finds them standing by where they
  land.
- Heavy things carried over an edge with help are no longer left behind.
- What the player has done to someone is kept as before, under the same
  number.
