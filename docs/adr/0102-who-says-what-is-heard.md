# 0102: Who says what is heard

Date: 2026-12-25. Status: accepted.

## Context

Clients see where everything is, but not why. A car that stops dead may have
braked or struck a wall. To send every engine and footstep would cost much and
say nothing new.

## Decision

- **The client works out what goes on.** Engines, tyres, steps, calls, rain,
  surf, the town and the rides follow from the snapshot, the player's status
  and the tiles, in `play::sound`. Animals, waves and thunder keep the clock
  everyone shares, so players side by side hear the same bird.
- **The server says what happened.** A message of its own, `Noises`, tells of
  what struck or broke with its materials and energy, of horns, doors, splashes,
  punches and falls. It goes only to players near enough to hear it and is not
  sent again when lost. Clients that do not know the message pass over it, so
  the version of the play messages stays 19.
- Drivers held up for two seconds sound the horn, all but one in three.
- `Around` is what the ear needs of the place: walls, echo, the ground
  underfoot, the shore, trees and fires. The viewer works it out from its tiles
  twice a second.
- At most 26 sounds go on at once and what is drowned is not played. Sound
  takes its time to arrive, so thunder and a crash far off come late.
- A player who cannot hear can have it in words, with the side it came from.
  Everything can also be played in the middle, for one ear.

## Consequences

- `check_sound` drives through a fence on every physics engine and asks what
  the player was told.
- What happens on a neighbouring server is not heard over the border, though
  its cars and people are.
- Thunder has no flash to go with it: lightning is not drawn yet.
- Cars have no radio yet.
- `NoiseWatch` counts what was made, for checks and tools.
