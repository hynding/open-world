# 0522: A saved game that does not read is kept and told of

Date: 2026-12-29. Status: accepted.

## Context

A save that was damaged, or made by a newer version of the game, was passed over in silence. The
player found themselves in a new game, which then saved itself over the old ones.

## Decision

- **Before a name is written over for the first time, what is there is looked at.** If it does not
  read it is stored under the same name with `.aside` after it.
- **What was put aside is looked at like any other save**, so the version that can read it carries
  on from it.
- **A damaged save does not take the place of another put aside before it; one from a newer version
  does**, because it is whole.
- **The player is told as the game opens**, in words that say which of the two it was.

## Consequences

- Nothing about the save format changed.
- A save put aside is never removed by the game.
