# 1655: A mission may have teams that score

Status: accepted
Date: 2027-01-01

## Context

Races are won by a player. Nothing was won by several together.

## Decision

- **`team` lines** name up to four sides. Players are shared out evenly as they come, and can go over to
  another on the phone.
- **`do score`** gives points to the team of whoever did it. **`leads`** and **`score`** are goals, so a
  mission's ending can follow from them like from anything else.

## Consequences

- Who is on a team is part of the mission and is over with it.
- One player alone can play either side.
