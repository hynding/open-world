# 1130: The games of a pier know only themselves

Date: 2026-12-31. Status: accepted.

## Context

A pier has stalls where things are thrown for prizes, and an arcade. The plan names both for the
first region, and nothing of them was there but a sound.

## Decision

- **`ow_games::PierGame` is the whole of a game**: milk bottles to knock down, rings to toss on
  bottles, darts and balloons, a ball to roll up a lane, a claw crane, gophers to strike, a wall
  of bricks and a hungry worm. Each takes the hands of whoever plays (push, look, press, pick) and
  a span of time, and gives where its parts are, what is on its screen, what was heard and what
  was won. It knows nothing of the world, players or money, so all eight are tried in moments.
- **They are games of skill.** What is thrown flies as things fall, and bottles topple by where
  they are hit. A hand is not quite steady (`pier.hand_off_rad`), and the claw holds the better
  the nearer the middle it takes a toy. There is no chance that is not told: nothing is rigged.
- **One set of controls for all**: the way one looks, the walking controls as the hands, one
  button, and digits for whoever would rather pick a hole than steer to it.
- **Somebody of the town plays by the same hands** (`PierRegular`), and errs.
- **What is won** is a prize from the shelf at a stall, tickets at a machine, and the toy itself
  from the claw. Tickets are an item that is carried, so saved games need nothing new.

## Consequences

- Prices, hours, how hard it is and what prizes cost are rules under `pier.`.
- A new game is a new case in `PierGameKind` and has to answer the same questions.
