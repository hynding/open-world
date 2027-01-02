# 0410: Runs of a challenge are kept by the player who ran them

Date: 2026-12-29. Status: accepted. Builds on 0110 and 0111.

## Context

A timed challenge gave a medal and forgot it. The server remembered a best
time until it stopped, a tab in a browser forgot it on the next visit, and
there was nothing to run against but a clock.

A recording (0111) could show a run again, but it is a recording of the whole
session: it needs the world built up afresh and every tick played to reach the
run, and it cannot be laid over a world that is being played.

## Decision

- **The server says exactly how an attempt stands.** The status of a player in
  a timed scenario has which scenario it is, a digest of its text and of the
  rules it is played by, its clock and, once it is finished, the time and the
  medal. Before, the clock was only in a line of text, in whole seconds.
- **The client keeps the best and the last run of each challenge**, through the
  storage port, under the scenario's name and digest. A changed course or
  changed rules begin anew, so times are only compared where they can be. The
  server no longer remembers a best time.
- **A run is what there was to see, not what was pressed.** Ten times a second
  it notes where the player's figure is, what they ride or drive and whoever
  is aboard, and when each step was done. After 3,000 samples every other one
  goes and they are taken half as often, so that no run takes more than about
  120 kB: a browser keeps five million characters for a whole site.
- **Kinds of things are written by name**, so that a new kind between two
  others does not spoil the runs people have. A run that cannot be read is
  passed over.
- **Whoever finishes at the start line begins again when they come back to it**
  and not where they stand, or the next clock would start as the result goes
  from the screen.
- **An attempt that began before the client saw it is not kept**, and neither
  is one that failed.

## Consequences

- A best time belongs to a device and is taken on trust. It is no ranking
  between players; that would need the server to keep and check runs.
- What is carried, what is knocked loose and passers-by are not in a run.
- A run is the same whichever machine or physics engine it was run on.
