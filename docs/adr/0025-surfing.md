# 0025: Surfing

Status: accepted, 2026-12-19.

## Context

The decision log names surfing among the activities of phase 5. The
sea of play is flat: the swell of `ow_ocean::Ocean` is not switched on
in play because the drawn sea does not move with it. Surf needs waves
that are seen and can be ridden.

## Decision

- **The surf is its own thing, apart from the open sea**
  (`ow_ocean::SurfRules`, rules under `surf`). A breaker is a straight
  crest that travels toward `surf.toward_deg` at `surf.speed_m_s`, one
  every `surf.period_s`, laid out on a flat map around where the
  session starts. The same on every machine; nothing is random.
- **How tall a face stands follows from the depth under it**: nothing
  in deep water, `surf.height_m` where it breaks, dying away up the
  beach. The sea floor of the place therefore decides where there is
  surf.
- **Breakers are shown** as low pale ridges on the water near each
  player, as tall as their face. They move nobody who is not riding.
- **A surfboard is gear** (`GearKind::Board`, sold by sport shops and
  part of the starting gear). Someone carrying one paddles
  `surf.paddle_times` faster than they swim.
- **Catching a wave**: a player with a board, afloat in water between
  `surf.end_depth_m` and `surf.catch_depth_m` deep, paddling within
  `surf.catch_within_deg` of the breakers' direction when a crest comes
  within `surf.catch_within_m`, is picked up. Nobody catches the same
  wave twice.
- **The ride** (`ow_ocean::Ride`): carried with the crest, trimming
  along the face to either side at `surf.trim_m_s`, until the water is
  shallower than `surf.end_depth_m` or the player comes off by diving
  or pulling back. Nobody is hurt.
- There is a new activity, `Surfing`, and a new stand-in figure,
  `Surfer` (play messages version 8), and a `SurfWatch` resource.

## Consequences

- The breakers run one way everywhere: a beach that faces away from
  them has surf running along or off it.
- A ridge is a block, the same height along its length, and passes
  through boats, swimmers and the pier.
- A ride is not kept in a saved game.

## Not yet done

- Waves that peel, close out or come in sets, wind and tide on the
  surf, and wipe-outs.
- The surf moving swimmers, boats and the sand; its sound.
- Standing up as a skill, a leash, other surfers and right of way.
- Bodyboards, paddleboards and kites.
