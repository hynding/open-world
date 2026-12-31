# 1120: Officers feel their way inside buildings

Date: 2026-12-31. Status: accepted.

## Context

An officer on foot ran straight at a player and round what was in the way. In front of a building
that somebody was in they went along its wall, and after twelve seconds through it. Upstairs they
came to stand under the player. Since every storey of a building of flats has a hall (1060), a
player was safe from the police on any floor but the lowest.

## Decision

- **An officer goes in by a way a person can take.** `ow_agents::RoomSearch` lays a lattice of
  0.3 m steps over the floor, along the walls of the building, and tries each step with rays: is
  there a floor within a step up or down, and no wall before either shoulder. That works in flats,
  houses, shops, halls, caves, buildings with a wall knocked in, and what players build, none of
  which has to say where its rooms are.
- **A search stays inside.** It begins at the end that is in the building, and what is outside on
  the ground ends it. From the street the way is looked for from the player to the nearest way
  out, and the officer goes there over the ground: by a second, coarser search (1 m steps) round
  what stands between, and by running straight as before when that finds nothing.
- **It is counted, not timed.** All officers of a server together try 14 places a tick (about 180
  rays; a place outside counts a quarter), so it costs the same on a slow machine, and every
  machine finds the same way. A search gives up after 12,000 places.
- **What moves is no wall.** Doors between rooms are opened as an officer comes to them. The doors
  of a lift are walls while they are shut.
- Everything is in the `law` rules: `goes_in`, `indoors_m_s`, `searches_m_s`, `hears_m`.

## Consequences

- On an engine with nothing solid officers stay on the ground, as before.
- A home stands open as long as an officer is in it, so that nobody is walled in. One who is all the
  same comes back from a street near by.
- No message, save, recording or tile changes.

## Considered

Ways given by each kind of building, as townspeople have them (`way_out`): exact and cheap, but
nothing for shops, broken walls or places that players build. Following the player's own footsteps:
cheapest, but the officer would know more than they saw.
