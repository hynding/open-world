# 0971: Shops sell things one can tell apart

Date: 2026-12-31. Status: accepted.

## Context

Goods in windows and on stands were coloured boxes. That does from across a street, and not at
arm's length. All goods as models would weigh too much for a browser's tab: one stand has some
10,000 triangles.

## Decision

- `Wares` says what a shop sells: clothes, groceries, bakes, a restaurant's bottles and plates,
  sport, tools, or a general store's mix. How stands and windows are set out follows from the
  shop's own number.
- Windows within 16 m of the eye and stands within 11 m are models; beyond that they are the
  boxes they were, in the same frames. What is near stays so for 1.3 times as far.
- A window has at most 8,000 triangles and a stand 12,000. Where there would be more, things
  stand farther apart.
- What is deeper than its shelf is drawn flatter, down to a third in a window.
- Shops too low for a window to the street have stands too, if a stand fits under the ceiling.
  About one shop in eight was empty for that reason.

## Consequences

- Goods only show, as before: nobody runs into them, and what is for sale is still a list.
- The five busy streets of the memory check take what they took, 234 to 247 of 288 MB.
