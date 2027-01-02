# 0330: A metal detector finds what people lost

Date: 2026-12-29. Status: accepted.

## Context

Digging (dig rules) turned up something now and then by pure luck, so nobody had a reason to dig
in one place rather than another.

## Decision

- The ground is ruled into squares of 12 m, each of which holds one thing of metal or none:
  `buried_near` in `ow-destruction` works out from the session's number, the day and the square
  which, where in it and how deep. Nothing is stored but which squares have been dug out that day.
- Sand by the sea holds far more than other soft ground. Roads, floors and the sea bed hold none.
- A metal detector is gear, sold by sport and hardware shops and yard sales. Whoever carries it on
  foot is told how far and which way the nearest thing is, and it beeps faster the nearer it is, for
  others to hear too. It is bought: the gear a player starts with leaves it out.
- A spade brings the thing up once the hole is deep enough, whoever digs and whether they have a
  detector or not.

## Consequences

- The beep is a new noise, so play messages are at version 75.
- What was dug up is not saved: a session begun again on the same day has it back.
