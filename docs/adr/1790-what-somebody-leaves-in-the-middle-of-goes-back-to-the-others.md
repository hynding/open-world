# 1790: What somebody leaves in the middle of goes back to the others

Date: 2027-01-01. Status: accepted.

## Context

Players share machines that stand on the map, boxes for shops and the tasks of a mission. Any of
them may leave at any moment, or the server may be started again, while one of these is in their
hands. Kept with the player, it is lost to everybody else; kept nowhere, it is gone from the world.

## Decision

- **What a machine has taken from the map** is marked as gone from there while a server runs. In a
  save it is not: the machine and its load stand where the map has them. Neither is written down.
- **Whoever works a machine** is kept as standing beside it, where they would get off.
- **A box for a shop** goes back to those that stand before it when whoever has it leaves. It is
  never among what is kept of a player or handed to a neighbouring server.
- **Who is on a mission** is remembered by who they are. When somebody comes or goes, each goes on
  with the task they were told, whatever their number among the others has become.
- **Goods come by the weather before each shop**, and not by that of whoever joined first.

## Consequences

- No save, message or recording changes its version.
- After a restart a load that a crane had carried off stands where it was fetched from.
- The side of whoever leads a team mission is not in the save: after a restart they are on the first.
