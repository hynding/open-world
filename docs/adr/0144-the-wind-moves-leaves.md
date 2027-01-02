# 0144: The wind moves leaves

Date: 2026-12-25. Status: accepted.

## Decision

- `MaterialDesc::sway_m` says how far a strong wind moves a surface where a
  vertex colour's alpha is 1. The alpha is in proportion: 1 at the tip of a
  blade of grass, a quarter in a tree's crown and 0 at the foot of a trunk.
- `SeaDesc::wind` says how the wind blows, along the world's axes. It goes with
  the time that waves are drawn at.
- A renderer that cannot do this leaves plants still.

## Consequences

- One mesh serves for calm and gale, and nothing is sent to the renderer for
  each plant.
- Trunks and shadows stay where they are.
