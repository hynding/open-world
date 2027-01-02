# 2012: Mods bring missions

Status: accepted
Date: 2027-01-02

## Context

Players could make missions in the game and share them one by one. A mod could bring places, people
and scripts, but no mission, so nobody could pass on a story with its places.

## Decision

- **`mission NAME`** to `end mission` in a mod holds the lines of a mission file. It is held to the
  limits of a mission that a player shares: no script and no rules of its own.
- **Permissions cover it.** One that pays or hands things over needs `may players`, one that changes
  the weather or the hour `may weather`, and one that has something happen `may disasters`.
- **Names are shared with the world.** A mission of a mod can follow from one that ships, and one with
  the same name stands in its place.

## Consequences

- `ow-mods` depends on `ow-scenario`, which is before it in `ci/layers.txt`.
- The rule `missions.made_pays` does not touch them: whoever runs the world chose the mod, and the mod
  says what it does.
