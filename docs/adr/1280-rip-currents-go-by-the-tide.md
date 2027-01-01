# 1280: Rip currents go by the tide

Date: 2026-12-31. Status: accepted. Builds on 0190 and 0235.

## Context

The sea has had its real tide since 0190 and the beaches their rip currents since 0235, but
the one did not know of the other: a rip ran as fast at high water as at low water. On a
real beach the tide is what decides when a rip is dangerous. At low water the waves break on
the bars, and all the water they throw over them has to leave by the few gaps. At high water
they pass over the bars unbroken. Townspeople and lifeguards did not feel a rip at all.

## Decision

- `ow_ocean::TideNow` says how the tide is at a moment: how far the sea is over its mean
  level, and how fast it rises. The server and the client each work it out from the date.
- `RipRules` has a rip run 1.5 times as fast at low water as between the tides and 0.4 times
  as fast at high water, and 15% faster while the tide falls than while it stands. All of
  these are rules. The review by MacMahan, Thornton and Reniers (2006,
  <https://data-ww3.ifremer.fr/BIB/MacMahan_etal_CE2006.pdf>) has rips strongest as the tide
  falls and at low water, and hardly there at high water. Its numbers for speed, 0.2 to
  0.65 m/s as a rule and up to 2 m/s, are those the rules keep to.
- A swimmer whom a rip has let go of is told so, and how to swim in from there.
- Townspeople who swim and get into difficulty do so mostly in a rip where there is one
  (`rescue.in_rip_share`, 0.7). It carries them out while they wait, and the lifeguard tows
  them aside, out of it, before swimming in.
- People adrift far out, whom a crew comes for, drift with the sea.

## Consequences

- `check_rip` has a swimmer lie in a rip at high and at low water of the same day, on every
  physics engine.
- A world with no tide has the rips of 0235.
- People who wade keep their feet: a rip takes only those who swim.
- The client's own guess of where its swimmer goes still does not know the currents. The
  server's word puts it right, as with 0235.
