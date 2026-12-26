# 0073: Animals have bodies

Date: 2026-12-25. Status: accepted.

## Context

Birds, dolphins and the dog went through walls, vehicles went through them,
and nothing lived on the ground of the hills.

## Decision

- Deer and coyotes live on the hills. They graze, amble and stand about, and
  bolt from people on foot. Every animal shuns a fast vehicle.
- An animal within 120 m of a player feels ahead of itself with the physics
  port and goes along what is in its way; a bird also goes up. The dog keeps
  to the side of a wall it chose until the way is clear.
- Animals that walk or swim are solid boxes moved by hand. Birds are not, or
  a gull would stop an aeroplane dead; nor is the dog, which gives way to its
  owner.
- An animal a vehicle hits falls limb by limb as people do (0072), lies
  stunned for three seconds, gets up and runs. Dolphins dive under boats and
  are not hit. The driver is told, and not fined. `wildlife.harm` turns it
  off. Nothing dies, and nobody can strike an animal by hand.

## Consequences

- `check_animals` walks up to a coyote, drives into one, and leads the dog
  round a house.
- The dog goes round simple shapes; it has no way out of a courtyard.

## Since then

- 2026-12-26: raccoons go about the town at night, as small animals that keep to a patch
  do, and never start under a roof. In three of ten places where coyotes would be there is
  a bobcat instead, by a draw of its own, so that no other animal moved. Play messages are
  at version 50.
