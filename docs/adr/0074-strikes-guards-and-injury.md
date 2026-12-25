# 0074: Strikes, guards and injury

Date: 2026-12-25. Status: accepted.

## Context

People could be pushed over and run down, but nobody could strike, block or
be hurt anywhere in particular. The decision log sets a teen level: nobody
bleeds and nobody dies of it.

## Decision

- R strikes whoever stands just in front, at the legs while crouching; X held
  keeps a guard up. A striker turns to where they look. The blow is judged by
  the server a moment after it is begun, against where the player was shown
  the others, as a push is.
- Head, chest, arms and legs are each hurt from 0 to 1. Sore legs limp and
  sore arms strike weaker. A head or a chest hurt enough puts someone on the
  ground for nine seconds, after which they come round. A blow never takes
  the last tenth of a player's health.
- A guard stops most of a blow that comes from in front, takes it on the
  arms, and slows whoever holds it.
- People bolder than a set trait strike back until they have had enough, the
  player is down or has gone; the rest run, as do those who saw it. The law
  hears of every blow that lands.
- What hurts mends by itself, and sooner with food. Use beside someone on the
  ground gives them first aid if the player carries a kit, which also takes
  off some of the law's attention, and otherwise helps them up.
- Hard landings hurt the legs, and vehicles the legs and chest. A vehicle now
  costs a player health, and never the last of it.
- Players hurt each other only with `strike.players` set to 1. Conflict
  switched off switches this off too. All of it is in the `strike` rules.
- Nobody under 18 is on the street: a student is now at least 18.
- Play messages are version 18. The share of speed lost is sent, so that a
  player's own machine leads them at the right pace.

## Consequences

- `check_strike` fights bold and timid people and gives first aid.
- What hurts is kept for a player who drops out and comes back. It is not in
  a save or a handover, so a player arrives on a neighbouring server sound.
- Whoever strikes back goes straight at the player and stands on the ground
  there; they do not go round a wall.

## Not yet done

- Grapples, tools as weapons, ranged equipment, cover and protective gear.
