# 0357. A flood is the sea itself

Date: 2026-12-31. Status: accepted.

## Context

A storm surge or a tsunami was shown as a flat board of one colour, three kilometres wide, round the
first player: no waves, foam or view through it, and none for players farther off.

## Decision

- **Players are told where the sea stands with the flood in it** (`PlayerStatus::sea_level_m`), and
  their sea rises to it. The board is gone.
- **The land beyond what the tide reaches gets water of its own** (`build_flood_mesh`): just those
  cells of a terrain tile that its sea leaves out, in the same material, made for two tiles a frame
  and taken away when the sea has gone back.
- The colour of a vertex now tells depths down to 6 metres over the sea at rest, for foam to lie
  along the edge of a flood.

## Consequences

- The flood floods whatever lies lower than the sea stands, as it always did for swimmers and boats.
- Berths, digging and carpentry still go by the sea without a surge.
