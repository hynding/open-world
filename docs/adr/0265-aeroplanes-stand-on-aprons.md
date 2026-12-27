# 0265: Aeroplanes stand on aprons

Date: 2026-12-27. Status: accepted.

## Context

Santa Monica Airport has its aprons now (0264), and nothing stood on them but the one aeroplane
that every session puts by its start.

## Decision

- `ow_built::aircraft_stands` lays stands out on an apron: rows 24 m apart with a stand every
  14 m, clear of buildings, roads, trees, helipads and taxiways. Like the bays of a car park they are
  not in the tile, and everybody comes to the same ones.
- What puts helicopters on helipads puts aeroplanes on a little more than half of the
  stands, at most twelve at once, when a player comes within 450 m, and takes back those that still
  stand there once everybody has gone.
- They are the session's aeroplane in one of five colours: solid, and anybody can fly one off.
- Each stand has a yellow mark on the ground.

## Consequences

- `check_helicopter` finds aeroplanes on an apron beside its helipads.
- A stand near the edge of a tile does not know of a taxiway in the next.
