# 2221: A world gives the tide of its own coast

Status: accepted
Date: 2027-01-02

## Context

Decision record 1380 left three facts of Santa Monica in the framework. The plainest was the
tide: fifteen constituents of the gauge on Santa Monica Pier, a constant in `ow-ocean`. Any other
world had the high water of Santa Monica.

## Decision

- `ow_ocean::TidePart` is one swing of the sea as tide gauges publish it, and `Tide` is a place's
  parts under a world's `TideRules`.
- `ow_weather::Climate::tide` holds the parts, beside the coast and the sea's warmth. So they reach
  the server, the viewer and a replay the way the climate does already.
- `SAMPLE_TIDE`, six rounded parts, is for tests, checks and worlds that give none.
- The gauge's figures and the test against the published king tide are in open-world-earth,
  `earth-places`.

## Consequences

- Play in open-world-earth is the same to the byte, as the same numbers are added in the same order.
- Code that asked `TideRules::default()` for the tide now has to say whose tide it means.
- Still here: where house numbers count from, and the tilt of the street grid in car parks. Both are
  read deep in the making of meshes, which also runs on other threads and in web workers.
- The default height of the sea between the tides (`tide.mean_m`) is a rule a world can set.
