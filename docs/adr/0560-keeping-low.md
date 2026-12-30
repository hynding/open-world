# 0560: Keeping low

Date: 2026-12-30. Status: accepted.

## Context

The plan has the player crouch from phase 3. The control for it was there, and
on foot it did nothing but change what use and strike do.

## Decision

- The control that swims down keeps low on foot. Held, it crouches; pressed at a
  sprint, it slides; held on the way down, it turns a hard landing into a roll.
- `ow-character` holds how someone keeps low as a stance beside the way they
  move, so that every physics adapter plays it alike. A sweep can be asked for a
  lower body, and the world can be asked if there is room to stand up; both have
  answers by default for worlds that know nothing of it.
- Whoever is low reaches 1.15 metres up. They go under what would stop them, stay
  low until there is room, and cannot jump there. The body that others and shots
  meet is as low.
- A slide loses speed to the ground and gains it down a slope. It steers a little
  and is never faster than its rule allows.
- A roll takes 2.5 metres per second out of what a landing hurts and knocks down
  with. It needs some way over the ground.
- Animals run from someone crouched at 0.45 of the usual distance.
- The numbers are in the `character` and `wildlife` rules.

## Consequences

- There are figures for crouching, sliding and rolling, in play messages 78.
- A recording made before that holds the control on foot plays out differently.
- Who carries something or guards is drawn upright while low.
- Townspeople do not keep low, nor do they notice less of who does.
