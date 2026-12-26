# 0186: The bay has seasons

Date: 2026-12-26. Status: accepted.

## Context

The sea held dolphins and pelicans and nothing else, the same all year (LIF-07,
EVT-10). Whales, sea lions and sharks are part of this coast, and so are the
nights when the surf glows.

## Decision

- Gray whales, sea lions and young white sharks are species like the others, in
  the same flocking and the same cells. `Species::in_season` says how many of one
  there are on a day of the year: whales pass from the middle of December to May,
  young sharks come from June to October.
- Each needs a depth of water, and turns back where it gets shallower. `commonness`
  shares the sea out between them, and leaves the land's animals where they were.
- What swims comes up in its own time and by its own amount: a dolphin rolls, a
  whale shows its back, a sea lion its head and a shark its fin. The breath of a
  whale and the foam round an animal that breaks the surface are worked out by the
  client from where it is.
- Sharks keep away from people. Nothing in the sea hurts anyone.
- `sea_glow` says from the date alone whether plankton blooms, for a week at a
  time in the warm half of the year; `glow.share` 1 has it glow every night. The
  server tells players how bright it is, and the client draws the foam of
  breakers, of wakes and round people who swim as light.
- An eye under the sea sees by the light the water leaves: red goes first, all of
  it dims with depth, and half of a thing is hidden at 8 m. The client works this
  out from where the camera is, not from what the player does, so a camera that
  goes below by itself sees the same.

## Consequences

- Play messages go to version 36: three figures and one byte more.
- The day a session is on now matters at sea. The default day, in September, has
  sharks and no whales.
- Sea lions do not haul out on the beach or on buoys, whales do not leap, and the
  water itself does not shine where nothing stirs it.
