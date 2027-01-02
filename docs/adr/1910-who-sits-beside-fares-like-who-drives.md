# 1910: Who sits beside fares like who drives

Date: 2027-01-02. Status: accepted.

## Context

Cars burn, bridges fall, crews close streets and sewers are cleared, and each of these was first
thought of for one player. With a friend along, whoever drove was told that the car burns and the
friend was not. A friend in a car on a falling bridge was hurt as if they had stood on it. When a
motorcycle went into the sea or a wall, the friend behind stayed on it unhurt. Whoever struck the
last blow in a sewer had all the pay.

## Decision

- **Who is in the open** is asked in one place (`Player::is_in_the_open`): nobody who steers, rides
  along, is on a bus, in a train or on a line, or is under the street. Only they are harmed by what
  burns or falls beside them.
- **What happens to a vehicle happens to all aboard.** They are told the same, lose the same health
  and come off together, each to their own side.
- **What is said to keep people away** is said to each player by their own time, and not once for
  all.
- **Pay for work that several did** is shared by how much each did.
- **Whoever gets out** of a car steps down to ground that is near, and falls from where the car is
  when the ground is further below: under balloons, or on a floor of a garage. How fast the car goes
  up does not keep them in it.

## Consequences

- No save, message or recording changes its version.
- A blocked sewer is not in a save: after a restart it runs again, and nobody is paid for what they
  had broken away.
