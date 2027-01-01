# 1282: Rip currents are seen from the beach

Date: 2026-12-31. Status: accepted.

## Context

A swimmer found out about a rip by being in it. On a real beach one can be read from the
sand: a gap where the waves break less, water brown with sand, foam that runs out to sea, and
on a guarded beach a sign and a flag.

## Decision

- All of it is drawn by the client from the rules, the date and the waves, which the client
  has. Nothing new is sent, and no version of messages, saves or tiles changes.
- `SeaDesc::rips` says how strong the rips are, 0 to 1, and green in the colours of a foam
  surface marks where they are. A renderer that knows it draws the water sandy there and
  holds the white of the surf back. Renderers that do not may leave it out.
- The server holds the breakers back in a rip as well, so that a surfer finds the same gap.
- Flecks of foam are carried out at the speed the rip has (`earth/rips.rs`), for the three
  rips nearest to the eye.
- By day a yellow and red sign stands on dry sand before each rip that runs 0.6 m/s or more,
  and the lifeguards' flags count a strong rip like higher waves.
- Kelp leans and its mats swing with the current of the tide.

## Consequences

- Where the sandy water is comes from the rules as shipped, because it is put into the
  tiles' surfaces when they are made. A world that changes how wide its rips are or where
  they lie gets foam and signs in the right places and no matching colour.
- A rip makes no sound of its own.
