# 1601: What is told keeps off lists, the map and the bars

Date: 2027-01-01. Status: accepted.

## Context

In a browser window of 960 by 540 a long offer ran over the small map, what the server said ran over
the bars of health and stamina, and "The connection is poor" lay over an open list. Each of them has
a place of its own, but no end to how wide it may become.

## Decision

- `Hud::break_lines` breaks an offer beside the map in either corner.
- `Hud::clear_talk` breaks what was said to the left of the bars, also in a usual window.
- `Hud::fit_lines` puts a notice beside the lines at the left, where there is room for it. On a
  phone there is none: that the connection is slow is left out while a list is open, for it can wait.
  That it was lost is always told.

## Consequences

- A new line of the interface that may be long goes through one of these three.
