# 0098: Helicopters hold what their pilot asks

Date: 2026-12-25. Status: accepted.

## Context

The plan has helicopters among the first vehicles, and there were none. A
real one cannot be flown with keys that are either up or down: it takes small
movements of three controls at once, all the time.

## Decision

- `ow_flight::Helicopter` works the machine's physics out as real ones are:
  the power a rotor needs for its pull (Glauert), less of it on the move and
  over the cushion of air near the ground (Cheeseman and Bennett), and more to
  climb. The rotor takes time to come up to speed. When the engine cannot give
  what is asked, the machine sinks. With no engine a fall keeps the rotor
  turning, and it comes down at some 10 to 15 m/s.
- What the pilot asks for is a speed ahead, a turn and a climb, not the angle
  of the blades. With hands off it comes to a hover and holds its height.
  Low down it sinks more slowly, as a pilot would have it.
- W and S lean it, A and D turn it, Space climbs and C descends, as with the
  jetpack. The plan had W and S on the collective and the lean on the mouse,
  but the mouse looks round here.
- It stands on its skids 18 m behind the start's aeroplane, or in a town at
  the nearest place with 7 m clear of buildings, roads and trees. It lands on
  roofs and on any ground that is nearly level. It is wrecked by a hard landing, water, a
  steep slope, a wall at speed, and by its rotor touching anything, a ceiling
  included.
- The client flies its own shadow of it, as with the other craft. The rotor is
  drawn by the client and turns with the snapshot's tick. A second figure,
  `HelicopterRunning`, says that it turns.
- Helipads are street furniture of the built tiles (`FittingKind::Helipad`):
  a white disc of 6.5 m with a ring and an H, on the ground or on a flat roof,
  whose machines keep clear of it. Four in ten have a helicopter waiting,
  which anyone may take. A server puts them out within 450 m of a player,
  at most eight, and takes back those left alone beyond 650 m.
- Scenarios can put one out as `helicopter`, and it crosses between servers
  with its pilot. Its numbers are the rule set `helicopter`.

## Consequences

- `check_helicopter` takes off, hovers with hands off, flies, turns on the
  spot, lands and gets out, and with solid walls breaks a rotor on a building.
  It also counts the helicopters on a row of pads.
- It carries only its pilot, uses no fuel, and nobody else flies one yet.
- The wash of the rotor moves nothing.
