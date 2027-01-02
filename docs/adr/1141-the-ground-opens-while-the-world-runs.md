# 1141: The ground opens while the world runs

Date: 2026-12-31. Status: accepted.

## Context

A sinkhole is a hole that was not there when the tiles were made. Tunnels, pools and caves are cut
out of the ground by the pipeline. Nothing could open it later: what is solid of a tile and what is
drawn of it are each made once, when the tile comes.

## Decision

- **A hole is its figure.** The server shows a `StandIn::Sinkhole` of a size at a place, and
  nothing else is sent. Its edge follows from how wide it is, so the server and every client cut
  the same one (`Opening`).
- **`ow_terrain::cut_out` cuts a polygon out of a mesh** and says which triangles are left and
  between which three vertices each new one lies. Colours, normals and texture coordinates are
  mixed by that.
- **The server makes the solid ground of the tile once more**, with the hole cut out and its floor
  and walls put in, and takes the old one away in the same tick. The road shows a hole only once
  there is something to fall into. `GroundTiles::height_m` is lower there.
- **A client asks for the tiles of a new hole once more**, and shows the old ones until the new
  are made. It cuts the ground, the roads and the light of street lamps. Coarse tiles that are
  drawn from far off stay whole.
- **It comes with a reason**: some minutes after a water main has burst, or when the ground is
  soaked. The road sags for six seconds first. On one side the earth has slipped, so that anybody
  can walk out. Drivers keep out of the lane, cones stand round it when nobody looks, and it is
  filled in when nobody has been near for forty minutes.

## Consequences

- It opens only where the road is nearly level, all of it lies in one tile, and no tunnel, bridge or
  building is near. Otherwise nothing happens.
- What is laid on the ground in ways of its own, such as grass near the eye, is not cut.

## Left out

Holes that swallow cars or houses, and holes that are kept when the server is started again.
