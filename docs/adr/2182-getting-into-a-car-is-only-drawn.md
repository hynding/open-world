# 2182: Getting into a car is only drawn

Status: accepted, 2027-01-02

## Context

Whoever got into a closed car was gone at once, and stood beside it at once when they got out.
The doors of cars only ever came off.

## Options

1. Make it a state of the play, with its own time: it would slow every getaway down, change
   recordings and messages, and every rule that asks who is in a car would have to know of it.
2. Draw it, while the play goes on as before.

## Decision

The second. `presentation/boarding.rs` sees somebody go out of sight beside a front seat. It
draws them for most of a second more: the door opens, they sit down, it shuts. Getting out goes
the other way round. The car is drawn without that door meanwhile, and the door by itself, with
the same meshes as a door that has come off. If the car drives off, they and the door go with it.

## Consequences

- Nothing waits: the car can be driven from the first moment.
- Whoever gets in from a few steps away is drawn hurrying to the door first, for up to half a
  second. By whichever front door they come, whoever gets into an empty car drives it.
- Whoever is out of reach of any front seat is gone at once, as before.
- Buses, trains and aircraft are as before.
