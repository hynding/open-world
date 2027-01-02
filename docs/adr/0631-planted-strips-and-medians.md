# 0631: Planted strips beside streets, and medians

Status: accepted
Date: 2026-12-30

## Context

The pavement of a street with houses began at the kerb. Here nearly every such street has a strip
of grass or dry garden between the two, where its trees and lamps stand. Wide streets such as San
Vicente Boulevard have grass and trees between their two halves, and there was bare land.

## Decision

- A street with houses has a strip of 1.3 m past the kerb and a pavement of 1.5 m past that. The strip
  goes by pieces of about 15 m, one for each house: 62 in 100 are grass, 28 are bark or
  crushed stone with plants that need little water, and 10 are paved. It is worked out from where the
  street begins, so nothing of it is in the tiles.
- Where another street comes in the strip is paved. Drives and paths to doors go on over it.
- Lamps, hydrants, signs and the trees of the street stand in the middle of the strip, and
  people walk on the pavement beyond it.
- A tree in the pavement of a larger street has a square of earth round it.
- A median is a kind of paved ground in the tiles, `PavedKind::Median`, from kerb to kerb. The
  two roads beside it have no pavement on that side.
- Whoever has a first aid kit and is beside someone on the ground helps them first, and only then
  gets on what stands there. Bicycles left at the kerb are nearer to where people walk than before.

## Consequences

- The street takes 1.4 m more on each side. Front gardens are that much shorter, so a yard sale
  makes do with a path of 4.2 m.
- Blades of grass grow on the strips near the camera, but not on medians, whose land is as the
  picture of the ground has it.
- There is no way yet to say that a street has no strip. Lanes in the hills have one too.
