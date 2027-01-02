# 0059: Fences, hedges and power poles come down

Date: 2026-12-25. Status: accepted. Changes part of 0057.

## Context

Barriers were solid as one mesh with their tile (0057), so a car stopped at a
garden fence as at a concrete wall. The plan has fences fully destructible.
Trees, street lights and what stands along the streets already come down one
at a time and are remembered by number (0015, 0052).

## Decision

- A fence or a hedge is a row of panels up to 2.4 m long. Each panel, and each
  timber pole, has a number among what stands in its tile, past those of
  everything else, so the damage book, saves and messages stay as they are.
- `barriers_mesh` holds only what stays up: walls, retaining walls, guard rails
  and towers. Panels and timber poles get a body of their own near players and
  cars, as trees do, but not where a car already stands: it would be thrown
  over.
- What a car must break is 3 kg of wood for each square metre of fence, and
  8 kg of stems for each of hedge. A timber pole must break through its whole
  trunk, so only a very fast car brings one down.
- A panel leaves a gap in the drawing and two loose lengths. A pole takes the
  wires that hung from it, and the power of the town for `power.pole_cut_s`,
  90 seconds.

## Consequences

- `check_fence` drives a car through both.
- Walls and guard rails still do not break.
- The town has one mains, so one pole darkens all of it. The pole itself stays
  down when the power is back.
- Fire does not spread along a hedge.
