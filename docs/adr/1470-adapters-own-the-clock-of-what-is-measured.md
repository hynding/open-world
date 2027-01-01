# 1470: What the parts of a frame take is gathered here and timed by the adapter

Status: accepted.

## Context

`--timings` prints a table when the client closes. A player whose game is slow cannot see why, and a
slow version is only noticed by whoever measures again. Core crates read no clock.

## Decision

- **A core crate, `ow-speed`,** gathers spans and gauges (`Watch`), says what the last second was
  like (`Recent`), keeps how every value was spread (`Measured`) and reads and writes both as text.
  Whoever calls it says when things began and ended, in seconds. It depends on nothing.
- **`TelemetryPort` can be watched:** `watch(on)`, `recent()` and `measured()`. Each has a default
  that does nothing, so an adapter without a clock stays as it is. While nobody watches, a span
  costs no more than before.
- **The world's half marks its steps** as the client marks its frames, so "what a step takes" and
  "what a frame takes" are told in the same way.
- **The client's whole frame is one span, `game.frame`.** What is left of the time between two
  frames is drawing and waiting, which the game cannot tell apart.
- **The viewer opens one span after another** (`ClientPorts::next_span`) for sky, plants, small
  animals, sea and effects. They lie inside `earth_viewer`, which stays.

## Consequences

- F3 or Settings, Screen, More for the screen shows a page over the game: what each system takes,
  memory, how much there is of what, and how finely the world is drawn. Parts that take a quarter of
  a frame or more are red. On a small screen the lines that say least are left out.
- The same numbers can be written to a file, which says nothing of who plays.
- On somebody else's server the page has no world half: that runs elsewhere.
- A new system shows up under "Everything else" until it has a span and a line in
  `speed_page.rs`.
