# 0225: The tall stairs of stations move

Date: 2026-12-26. Status: accepted.

## Context

The catalogue asks for escalators (STR-04). The map has none. It has raised stations,
whose platforms the pipeline gives a stair at either end, some 25 steps high.

## Decision

- A run of at least fifteen such steps is an escalator (`ow_built::escalators`). It is
  worked out from the tiles by the server and by each client, and nothing is sent.
- One that climbs to the east goes up and one that climbs to the west goes down, so a
  platform has one of each.
- The steps stay solid as they are. To someone who walks on them they are a slope, and
  the floor carries them along it (`Surroundings::floor_m_s`), at 0.5 m/s by the rules
  under `escalator`. Without power they stand still and can be walked on.
- All steps are drawn as one mesh that goes on by a step and begins again. The first and
  the last step stand still, and the others come out of the one and go into the other.

## Consequences

- Santa Monica has two, at the raised station on Bundy Drive, and downtown Los Angeles
  two at Chinatown.
- Townspeople do not use them: they wait only where they can walk on level ground.
- Things that lie on one are not carried.
