# 0474: Whoever looks at the world can step into it and out again

Status: accepted
Date: 2026-12-29

## Context

A session either showed the world or was played, chosen as it began. The plan has one move from the
globe to a character on the street.

## Decision

- A simulation of one player has a door. `Simulation::from_outside` starts with none in the world and
  no server; Enter in the viewer asks for a place, a heading, a time and a weather, and the
  composition's maker builds the server for them. Z steps out: the game is saved as at the end of a
  session, the server is let go and its ports are kept for the next.
- Who steps in again carries on with the game they left, at the new place. Their car waits where it
  was when that is within 400 m, and otherwise one stands beside them.
- They are put on the pavement of the nearest street within 150 m, facing along it. Outside a built
  area, or on water, the viewer says why not.
- On a server that others play on there is no door.

## Consequences

- While nobody is in the world it stands still. Traffic and people are made anew on each entry.
- A viewer that nobody steps in from costs no server.
