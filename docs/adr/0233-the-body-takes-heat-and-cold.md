# 0233: The body takes heat and cold

Date: 2026-12-27. Status: accepted.

## Context

The feature list asks for four stats of a person: health, stamina, air and temperature.
The first three were there. The sea off Santa Monica is 14 to 20 degrees, and the hills
reach 40 in a heat wave, and neither did anything to anyone.

## Decision

- `ow_character::Warmth` holds the temperature of the body and how wet someone is. It goes
  toward where the water, the air, the rain and hard running take it, by the "warmth" rules.
- Someone too cold or overheated gets their stamina back slowly, down to 30% of the usual
  pace. Nothing else happens: nobody loses health or dies of it.
- About six minutes in the sea of an ordinary month makes someone too cold, and a few
  minutes ashore put it right. Pools are heated. A car keeps the weather out.
- Clients are told one number, -1 for too cold and 1 for overheated, and say so on screen.
  It goes in the player's status, within play messages version 54.

## Consequences

- `check_warmth` covers it headless on every physics engine.
- A saved game does not keep it: whoever comes back is at ease.
- There is no clothing for the cold yet. `warmth.enabled` at 0 turns it all off.
