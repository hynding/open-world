# 0812: Dolphins, whales, sharks and sea lions have bodies that bend

Date: 2026-12-30. Status: accepted.

## Context

Record 0650 gave the animals on land bodies with moving legs. Those that swim were still a
stiff spindle with flat fins.

## Decision

- `beasts/swimmers.rs` makes each kind from rings: a round body of its own outline, fins with
  a thickness, eyes, a mouth or gills, and a coat dark above and pale below.
- The tail is cut at three joints. A wave runs along them: up and down for those that breathe
  air, from side to side for the shark. How fast it beats follows from its speed and length.
- Flippers steer and, on a sea lion, row.
- How they live and what is sent about them does not change.

## Consequences

- The old `swimmer_mesh.rs` is gone.
- The tail bends in four stiff parts, rounded where they meet, and not as one skin.
