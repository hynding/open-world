# 1020: Others are drawn on a steady clock, as late as messages usually are

Date: 2026-12-31. Status: accepted.

## Context

Other people were drawn two updates behind the newest one that had arrived. Over a line on which
messages take now 40 and now 160 ms, every late one held the world up and every early one threw it
forward: in one frame of seven over bad wireless, and in two of five over a stream that loses
packets, a person walking evenly stood still or leapt.

## Decision

`ow_session::Arrivals` measures how long messages take: the least of late, and how much more nearly
all of them take at the most. `ClientView` keeps a clock of its own, set by those that come soonest,
and draws others one and a half updates and that spread behind it, at least two updates and at most
0.6 s. A change of either is slid into, so that nobody is seen to jump. The view measures too how
fast the server really goes, and runs as slowly as a server that has too much to do.

The status that places the player's own figure is used together with the update of the same tick.
Corrections of the player's own figure are slid at no more than 3 m/s and twice their speed.

## Consequences

Over an even line nothing is later than it was. Over an uneven one others are seen a little later
and move evenly. The numbers for each kind of line are in the check `check_poor_lines`.
