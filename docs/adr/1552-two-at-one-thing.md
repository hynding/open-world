# 1552: Two players at one tent, purse, question, load or chase

Status: accepted
Date: 2027-01-01

## Context

Played by two, things made for one went wrong. Two slept in the same spot of a tent, and its owner
could pack it up over a friend. Two who went down different covers of the storm drains found the same
purse twice. Of two who answered at once at a guessing booth, the second paid for an answer to a
question they had never read. Two helicopters hooked up one car. And only whoever steered was paid
for stopping a driver the police were after.

## Decision

- A tent has room for two, side by side. A third is told that it is full. It is not packed up while
  somebody else sleeps in it; if its owner leaves the game or sells it, they wake and are told.
- A purse that is picked up is gone from all drains that reach the chamber.
- An answer given within 1.5 s after somebody else's costs nothing and asks to look again.
- What hangs on a line cannot be hooked up by another helicopter.
- Whoever rides along with a player who stops a runaway is given the same reward, as friends who bring
  a lost walker home are.

## Consequences

- `check_finds_together` holds the tent, the purse, the booth and what was taken before a restart. The
  helicopters and the chase need a solid engine and luck, and have none.
