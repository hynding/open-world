# 0991: Ordinary mishaps do not end an outing

Date: 2026-12-31. Status: accepted.

## Context

Played one after another, several features ended a new player's outing for something ordinary. A
jetpack that touched a wall at its usual speed killed at once. The hospital took all the money a
new player has. The aeroplane on the beach stood facing the sea, broke up on the first drop of
the sand and killed its pilot at 70 km/h. The game offered F to shut off a jetpack 50 m up.

## Decision

- Meeting a wall in the air has its own rule, `character.wall_damage_per_m_s` (3.5, arcade 1.5),
  beside the harder one for falls.
- A hospital asks at most `emergency.hospital_share` (0.5) of what a player has.
- An aeroplane breaks up from 1.6 times the sink its wheels bear. Below that it is strained or
  loses parts, and rolls on. Its pilot feels the speed that is lost at once, not all of it.
- Aircraft go on over light loose things: what came off them, and balls.
- An aeroplane parked where the way ahead runs into the sea is turned along the flattest dry
  strip of 300 m with nothing built on it. Elsewhere it stands as before.
- A jetpack's F is offered no higher than 3 m. It works at any height, as before.
- The first call to the police brings nobody, so the player is told that the next one will.

## Consequences

- Hard crashes still kill: a car or an aeroplane into a building, a fall from a roof.
- A place with an aeroplane by the sea may have it facing another way than before.
