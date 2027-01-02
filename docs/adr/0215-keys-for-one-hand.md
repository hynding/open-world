# 0215: Keys for one hand

Date: 2026-12-26. Status: accepted.

## Context

The controls plan promises layouts for one hand, and hold or toggle for every action that
is held. Keys could be moved one by one, running could go on after one press, and
looking about needed a mouse or the arrow keys.

## Decision

- The settings have a line that sets the keys for both hands, for the left alone or for
  the right alone. The right hand's keys lie round I, J, K and L. The left hand keeps the
  usual keys, which are under it already.
- One hand has no mouse. For it, the keys for left and right turn someone who walks or
  swims instead of taking them sideways. In vehicles they steer, as before.
- Crouching, guarding and speaking can go on until their key is pressed again, as running
  could. A key that goes on is stopped by its key whatever the player does by then.
- Each of these is also a line of its own, so that they can be mixed, and all are kept.

## Consequences

- Lists are chosen from by number, so clients take the number block for the digits, which
  the right hand needs.
- The handbrake, the brake and the throttle are still held down.
- Nothing in the interface was found to be told by colour alone, so no palette was added:
  marks on the map have a rim and a place, measures have words, and names differ in
  lightness.
