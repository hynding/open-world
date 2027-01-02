# 0042: People cross where the cars stop

Date: 2026-12-25. Status: accepted.

## Context

People on the street walked beside a road to its very end, which is the
middle of a junction, and turned round there. Because they keep to the
right, turning round put them on the other side of the road in one tick.
Traffic has had lights and stop lines since ADR 0035, and nobody on foot
took any notice of them.

## Decision

- Whoever comes to a junction stops at the crosswalk, between the stop line
  and the road across, and crosses the road they walk beside. They go back
  along its other side.
- At lights they set off only while the road they cross has red for long
  enough to reach the other side with a second to spare. Everywhere, and
  when the power is out, they wait for a gap: no moving car may come within
  four metres of them if everybody holds their speed.
- After a minute of waiting they turn round where they stand. So do people
  at the end of a road that meets no other.
- Drivers see whoever is crossing, both where they are and where they will
  be a second and a half later, and stop for them.
- Someone who runs for their life looks at nothing.

`ow-agents` holds the crossing itself (`Crossing`), `ow-traffic` says how
long a light stays red, and the runtime joins them.

## Consequences

- Nobody on the street jumps across a road any more.
- People still walk past the mouth of a side street, where cars wait at
  their stop line behind them, without the driver looking for them.
- People do not yet cross the main road to go on along the next street:
  each walks beside one road.
