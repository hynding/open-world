# 0205: Water mains burst under the road, and lifts go on without the mains

Date: 2026-12-26. Status: accepted.

## Context

The events plan lists a water main break and a lift failure among the failures of the
town's networks. Broken hydrants already send water up (0200), the power can be cut
(0040) and tall buildings have lifts (0203).

## Decision

- A water main bursts at the edge of a road near a player: now and then by itself
  (`water_main.a_day`), in an earthquake that moves the ground fast enough
  (`water_main.quake_m_s`), and when a script's `burst_main()` or a tool's `BurstMain`
  asks for it.
- Its water is that of a broken hydrant, lower and in the way of drivers, who go round
  it as they do round a landslide. It runs until somebody has turned it off.
- A lift whose power goes stands still for a few seconds and then goes on slowly, on
  standby power, to where it was going (`lift.standby_after_s`, `lift.standby_share`).
- People walk round water that comes up, two metres from the middle of it, a hydrant's
  too. They leave their way little by little and come back to it.

## Consequences

- Nothing new is sent: the client draws and sounds it as a hydrant without its head.
- The map has no pipes, so any road can have one; hydrants near a burst main do not go dry.
- Nobody comes to mend the road.
