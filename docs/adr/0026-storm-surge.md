# 0026: A storm surge

Status: accepted, 2026-12-19.

## Context

The events plan lists a storm surge among the what-ifs of phase 5. The
sea of play has one level (`OceanConfig::mean_level_m`), and
everything that asks how deep the water is, from swimming to the surf
and the dog, reads it each tick.

## Decision

- **A surge changes only the sea's level.** `ow_ocean::Surge` rises
  smoothly over `surge.rise_seconds` to its height, stands for
  `surge.hold_seconds` and falls back over `surge.fall_seconds`. The
  server adds its rise to the level the sea had when it began, and
  puts that level back when it is over. Nothing else is told about
  it, so people on the sand are afloat and the surf runs further up
  the beach, by the rules they already have.
- **It is a what-if, never weather.** It is asked for by a scenario's
  script (`surge(metres)`, and `flood()` to ask how far the sea stands
  over its level) or by a tool or check (the `Flood` resource). A
  height over `surge.most_m` is brought down to it; `surge.enabled 0`
  refuses all. One at a time: asking during one does nothing.
- **The townspeople run** when it begins, as they do from an
  earthquake.
- **Players are told** when the sea begins to rise and when it has
  gone back, and are shown the risen water as a thin dark sheet at the
  sea's height, 3 km across, around the first player. It hides the
  ground lower than the sea and is hidden by the ground above it.
- `SurgeWatch` says how many there have been, how far the sea stands
  over its level, and whether the sheet is shown.

## Consequences

- No message changes: the sheet is an ordinary replicated shape.
- The client's own drawn sea stays at its level; only the sheet shows
  the rise. A client far from the first player sees no sheet.
- Buildings do not flood inside, nothing is carried by the water,
  the townspeople run but not to higher ground, traffic drives on,
  and no damage is done.
  These are owed.
- A surge is not saved: loading a save made during one finds the sea
  at its level.

## Check

`check_surge` in `ow-runtime` stands a player on the beach 2 m above
the sea, asks for 4 m, and expects them told, afloat, risen with the
sea, set down again unhurt, a second surge refused meanwhile,
nothing at all with surges switched off, and people running in a
town.
