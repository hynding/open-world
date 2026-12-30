# 0673: Saved games are chosen from in the menu

Status: accepted. Builds on 0640 and the way in and out of the world (0474).
Date: 2026-12-30

## Context

The game keeps the save a player asks for and three it makes by itself, and always went on with
the newest. Nobody could see the others, go back to one, or keep one from being written over.

## Decision

- "Saved games" in the menu lists them with the day and time in the world, the money and the
  part of town. A player can go on from any of them without starting the program again.
- Up to four can be kept apart. Nothing is written over those unless the player chooses one
  and says so. The game that goes on by itself at the next start is never one of them.
- Going back ends the server and makes another through the same `WorldMaker` that lets a
  player in from outside. `Entry::as_left` tells it to keep the save's own place and time.
  The game that is left is saved by itself first.
- The keeper looks through its store once and keeps the list from then on, as it writes.

## Consequences

- There is a list only where there is a door: in a game of one's own. A host with others in
  the world cannot go back, which would end it for them.
- A save on another state of the world is refused, as the ground already drawn is not its own.
