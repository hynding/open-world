# 1116: Half of those stuck on a cliff are fetched with ropes

Date: 2026-12-31. Status: accepted.

## Context

Everybody stuck on a cliff was fetched by a helicopter. Where a road runs along the top, a crew
with ropes comes in real life.

## Decision

- `far_rescue.ropes_share` of the calls from a cliff, half, get two people with a rope if there is
  level ground they can walk on within 70 m, 3 to 60 m higher up. One goes down the face at
  `far_rescue.climbs_m_s`, and brings up whoever is stuck; the other holds the rope.
- For the badly hurt, and where nobody can stand on top, the helicopter comes as before.
- They are moved by rule and not by physics, like the other crews (0850).

## Consequences

- Checks that wait for a helicopter set `far_rescue.ropes_share` to 0.
- They come on foot from a little way off. No engine is parked at the top.
