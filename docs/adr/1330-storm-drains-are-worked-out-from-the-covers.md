# 1330: Storm drains are worked out from the covers in the streets

Date: 2027-01-01. Status: accepted.

## Context

The streets have manhole covers, drawn from the tile as patches and arrows are. The map knows
nothing of what is under them, and a tunnel cut into the terrain would mean new tiles.

## Decision

- **`ow_built::manholes` says where the covers are and `drains_between` which are joined**, both
  from the tile, so server and clients agree and nothing new is sent or stored.
- **Under the ground a player walks in the plan of the drains, not in the solid world.** The
  server keeps them within chambers, drains and shafts (`Drains::kept_in`) with no terrain hole and
  no colliders. They count as at play (`On::Drain`), so nothing above strikes, sees or runs them
  over.
- **Only the client of whoever is below draws the drains**, near them, with lamps of their own; the
  sky, the rain and the street are left out as in a tunnel.
- **Heavy rain floods them**: nobody climbs down, and whoever is below is washed out at the nearest
  ladder for the price of a wet purse. Now and then somebody's purse lies in a chamber.

## Consequences

- Others see a player go in at a cover and come out of another, and nothing between.
- Covers keep their places for as long as `manholes` does: a change there moves every drain.
- Rules `drains.*`.

## Left out

Rats and raccoons, drowning, police who follow, and drains one can see into from the street.
