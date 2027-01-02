# 0692: People stand, look about and walk in their own way

Date: 2026-12-30. Status: accepted.

## Context

Whoever stood still was a statue, and everybody walked alike.

## Decision

- `body/manner.rs` says how somebody carries themselves, from their number, their guise and the
  time alone, so nothing is sent and everybody sees the same.
- Whoever stands changes every 8 to 17 s how: which leg they rest on, and hands in pockets, on a
  hip, crossed, behind the back, at a strap, at the chin or at a phone they read. Hands that carry
  something or talk have fewer ways.
- Heads turn to whom they talk with, to others who come near, and about. People breathe, faster
  after a run, blink, and move their mouths as they talk. One in five greets another they come
  upon, with a wave or a nod, once.
- Walks differ in the length of the stride, the swing of the arms, how far the shoulders sway and
  the toes point out. The old stoop a little and take shorter steps. Short legs take more steps,
  so feet no longer slide under children.
- The player's own figure never reads a phone, waves or turns its head as it walks: it would seem
  to act by itself.
- Faces and breath are worked out within 18 m only.

## Consequences

- It is only seen: how fast somebody walks and where they stand is still the server's.
- Whoever moves is told to the renderer each frame; within 18 m that is now everybody.
