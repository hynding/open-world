# 1552: Two players at one tent, purse, question, load or chase

Status: accepted
Date: 2027-01-01

## Context

Played by two, things made for one went wrong. Two slept in the same spot of a tent, and its owner
could pack it up over a friend. Two who went down different covers of the storm drains found the same
purse twice. Of two who answered at once at a guessing booth, the second paid for an answer to a
question they had never read. Two helicopters hooked up one car. And only whoever steered was paid
for stopping a driver the police were after. A friend who joined while the host's ground was still
loading stood in the host's own place: each then rose by a step onto the other every tick, until both
fell 15 m and woke in a hospital. Whoever climbed out of a drain threw whoever stood on its cover in
the air in the same way.

## Decision

- A tent has room for two, side by side. A third is told that it is full. It is not packed up while
  somebody else sleeps in it; if its owner leaves the game or sells it, they wake and are told.
- A purse that is picked up is gone from all drains that reach the chamber.
- An answer given within 1.5 s after somebody else's costs nothing and asks to look again.
- What hangs on a line cannot be hooked up by another helicopter.
- Nor does anything hang on the line while a friend goes up or down on it, nor the other way round.
- Two people in one place do not rise through each other, and whoever comes into the world where
  somebody stands is put on the ground there, not on their head.
- A cover of the storm drains is not lifted while another player stands on it; both are told. Two do
  not use the rungs under one cover at the same time.
- Whoever rides along with a player who stops a runaway is given the same reward, as friends who bring
  a lost walker home are.

## Consequences

- `check_finds_together` holds the tent, the purse, the booth and what was taken before a restart, and two
  who come back to one place. `check_passengers` holds who has the line. Two helicopters at one car
  and the chase need a solid engine and luck, and have none.
