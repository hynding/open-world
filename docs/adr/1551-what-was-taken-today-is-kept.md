# 1551: What was taken today is kept with the world

Status: accepted
Date: 2027-01-01

## Context

A plant has so many flowers in reach in a day, a tree so many oranges, a drawer in somebody's home is
looked through once a day, and a purse lies in a storm drain until somebody picks it up. Each was
noted in a place of its own and forgotten when the server was started again or a game was loaded. All
of it was there once more, and with a saved game a drawer gave money as often as one liked.

## Decision

- `Takings` notes all of them: the place (what it is, what it is in and its number there), the last day
  something was taken, and how many that day.
- A save holds those of the day and the day before, at most 16,384, the newest first. The format of a
  save goes up by one version; older saves are read and know of nothing taken.

## Consequences

- Something new that is there again each day is a new `TakenFrom`, and needs no list of its own.
- The number of a tree or a plant is that in its tile. After the tiles are made anew it can stand for
  another one, which then lacks a flower for a day.
- It is not handed over between servers that share a world: each keeps what is taken on its own side.
