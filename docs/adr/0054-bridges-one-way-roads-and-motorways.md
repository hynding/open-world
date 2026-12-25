# 0054: Bridges, one-way roads and motorways

Date: 2026-12-25. Status: accepted.

## Context

A built tile gave each road a line of points with heights and nothing more.
The heights followed the bare ground, so a street over a motorway dipped down
to it and met it there. No car drove on a motorway, because nothing said its
two sides go opposite ways, and a divided street had cars both ways on each
side.

## Decision

**The tile says two more things of a road**: whether its cars all go the way
its line runs, and which of its stretches are on bridges, by the places of
their first and last points. Both go at the end of the file for the few roads
that need them. This is version 3 of the format. Versions 1 and 2 still read,
with every road two-way and none on a bridge. The heights of a bridge's points
are the heights of its deck.

**`ow-built` makes the bridge**: a slab as wide as the road and what is beside
it, a parapet on each side that leaves a gap where another road joins, and
columns that keep off every road underneath. `streets_mesh` draws it.
`bridges_mesh` gives the same shape as something solid with its top at the
road's own height, and the server adds that to the buildings it already gives
the physics adapter for a tile, so there is no new kind of body.

**Whoever moves without physics asks `GroundTiles::surface_m`**, giving their
own height. They get the deck if they are on it or within a step of it, and
the terrain if not. Someone under a bridge stays under it. Cars in traffic,
people, officers, dogs and parked cars use it.

**Drivers ignore what is on another road above or below**, judged against the
slope of their own road, so a queue on a bridge does not stop the cars under
it and a car up a steep street is still seen. Paint and pavements stop only for
roads at their own level.

**Motorways carry traffic**, in every lane, at about 100 km/h. A driver there
looks 170 m along the lane and into the next one instead of straight ahead.
Where two roads lead into one lane, whoever is nearer goes first and the other
falls in behind. A ramp leaves from the lane by the edge. Nobody stops where
only motorways meet; where a ramp meets a street it gives way.

**A place where no two cars can want the same road needs no lights**, such as
where a street divides into one road for each way.

**Routes know both.** Roads that cross at different heights are not joined,
and a car is not sent against a one-way road unless there is no other way.

## Consequences

- Tiles must be rebuilt to have bridges. Old tiles work as before.
- What is under a bridge depends on the ground the tiles were built from. Where
  the survey smoothed a cutting, there is little room under the deck.
- Columns go a fixed way down and rely on the ground to hide the rest.
- `check_bridge` in `ow-runtime` drives over a bridge and watches the traffic
  over and under it. Every physics adapter runs it.
