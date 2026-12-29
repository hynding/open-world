# 0411: A ghost and a replay are drawn by the client alone

Date: 2026-12-29. Status: accepted. Builds on 0410.

## Context

With runs kept, a player wants to race their own best, and to see how it went.

## Decision

- **The ghost is where the run was as long after its start as the player is
  after theirs.** It waits at the start line until the clock starts. It is
  drawn pale and see-through, casts no shadow, and is not drawn within a metre
  of the player, where it would stand in them.
- **The server never hears of it.** A ghost cannot be bumped into, touch
  anything or be seen by anybody else, and needs no message.
- **After each step the player is told how far ahead or behind they are**, and
  at the end how the run compares with their best.
- **One key opens a list** of what there is: whom to race (the best run, the
  last or nobody, which is a setting) and which run to watch. Gamepads and
  touch screens reach it through the settings or a button that is there in a
  challenge.
- **A run is watched over the world as it is now.** The camera follows it like
  a player and turns freely; it can be stopped and gone back and ahead in. The
  player's own figure is left out meanwhile and takes no controls. The world
  goes on, so traffic and the time of day are today's and not the run's.
- **Nobody watches in the middle of an attempt**, whose clock goes on.

## Consequences

- Watching shows nobody else who was there and makes no engine sound of its
  own. The recording of a session (0014) still has everything, for the tools.
- Somebody who races on foot sees their ghost take the same strides, as its
  limbs are worked out from how it moves.
