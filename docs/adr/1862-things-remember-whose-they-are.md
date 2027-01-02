# 1862: Things remember whose they are, and the police look for them

Status: accepted
Date: 2027-01-02

## Context

Officers stopped players but never searched them, and cars held nothing. What was taken from a home
was at once like what was bought.

## Decision

- **An inventory counts how many of an item are not its owner's.** The count goes along when things
  change hands, into a boot, to a friend or to another server. What is used up is the owner's first.
- **Cars have a boot**, as large as their kind has room for (`boot.*`). Whoever stands by a car turns
  their open bag on to it. What lies there is kept with the car.
- **An officer who stops somebody looks through their bag and the car they drive or drove last and
  that is near.** They take back only what is not theirs, and each thing adds to the penalty
  (`law.searches`, `law.found_dollars`).

## Consequences

- Saves are version 44 and messages of the lobby 40, until they are joined with others.
- What is bought, found or earned is never taken. There is nothing that is forbidden to own.
- The boot of a car that is wrecked beyond use goes with it.
