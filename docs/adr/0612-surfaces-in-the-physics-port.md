# 0612: The physics port can be told how well things grip and bounce

Date: 2026-12-30. Status: accepted.

## Context

Friction and bounce are given with each body, by the code that makes it. A world of ice, or one
where all things bounce, needs them changed for bodies that are already there.

## Decision

- **`PhysicsPort::set_surfaces` takes a share of the usual friction and a step towards a perfect
  bounce.** An engine keeps what each body was made with and works out the rest, so going back
  to the real world gives exactly the first values.
- **The default does nothing**, as in the null adapter, which has no contacts.
- **A conformance check** slides a box and drops a ball before and after, on each engine that has
  collisions.

## Consequences

- The Rapier and Avian adapters in open-world-earth do it. Another engine that does not fails
  the check instead of playing differently in silence.
