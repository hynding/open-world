# 0239: The client works out where a throw lands

Date: 2026-12-27. Status: accepted.

## Context

Balls, nets and slingshots go where the player looks, but nothing showed where that is, and
gravity makes it lower than where they look. The plan for controls also asks for help with
aiming (UIX-02).

## Decision

- The status tells a player how fast what is in their hand would go off, how the air holds
  it back and how high up it leaves the hand, or that nothing would. That is play messages
  version 55.
- From that the client works out the same flight as the server, with `ow_flight::Shot`,
  among the ground, walls and figures it draws. A ring lies where it ends and changes colour
  over somebody.
- With the help on, a throw that would pass within about five degrees to a side of a person or an
  animal goes to them. The client sends the changed aim in the controls it sends anyway, so
  the server gives nobody anything that a steady hand could not do.
- The help is off at first. It is with the other two on a page of the settings of its own.

## Consequences

- The ring is where the flight ends for what the client sees now. Somebody who walks on may
  no longer be there.
- Loose things such as crates do not stop the ring, though they stop the ball.
