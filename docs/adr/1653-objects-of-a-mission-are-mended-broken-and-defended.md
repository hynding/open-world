# 1653: Objects of a mission are mended, broken and defended

Status: accepted
Date: 2027-01-01

## Context

A mission had things to pick up, and nothing that stays where it is and can be broken or whole.

## Decision

- **An `object`** is a model of the library that a mission puts up while somebody is on it, and takes
  down after. How whole it is runs from broken to whole.
- **Mending** is staying at it after Use, with the tool it asks for. Several at once are faster.
- **`do raid`** sends somebody to break it. They give up once they are knocked down.
- Things of the map itself are not touched: those mend by the town's own rules.

## Consequences

- A mission leaves nothing behind in the world that it broke.
