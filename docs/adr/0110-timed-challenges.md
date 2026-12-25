# 0110: Timed challenges

Date: 2026-12-25. Status: accepted. Adds to 0014.

## Context

A scenario was a list of steps to tick off. Nothing was at stake: there was
no clock, no way to lose, nothing to win and no second attempt. A scenario
could not bring a vehicle along either, so it had to begin where the world
happened to have one. A place to go to was told in words only.

## Decision

- **A scenario may be timed.** `limit S` gives an attempt so many seconds and
  `medal gold|silver|bronze S` says what a time earns. The clock starts when
  the first step is done, so the first step is the start line. A timed
  scenario has at least two steps.
- **An attempt that fails begins again** at the first step, and says why for
  a few seconds. One that is finished shows its time, its medal and the best
  time of the session for ten seconds, and then can be tried again.
- **A scenario may put vehicles out**, with `place KIND LAT LON HEADING` for a
  car, motorcycle, bicycle, boat or aeroplane. One that nobody is in goes back
  to its place when an attempt begins. The vehicles and loose things a
  session has around its start then stay away.
- **`start LAT LON HEADING [ALOFT_M]`** may begin in the sky.
  Whoever fails there is put back up, as they could not get there alone.
- **`stand LAT LON M`** is `reach` for somebody on their own feet: a landing
  counts and a flight over the place does not.
- **The next place to go to is marked** by a slim orange spindle 40 m high,
  and the text says how far it is and which way.
- **A script can remember and can fail an attempt.** It keeps values with
  `keep` and `kept`, reads the step and the clock, and calls `fail`. It is
  told with `again()` when an attempt begins again, and what it kept is then
  forgotten. The values are kept by the session, not by the script engine.

- **An automatic player attempts a scenario** and times every step
  (`attempt_scenario`). It heads straight for each place and plays by the same
  controls as anyone. A scenario that ships is shown to be possible by it.

## Consequences

- Steps, clock and kept values belong to one player. Vehicles and markers are
  shared, so two players in one challenge can take each other's bicycle.
- Best times last as long as the session. Nothing is written down.
- The marker is an ordinary entity, so every client draws it with no change
  to the messages. It is seen by everyone in a shared session.
- The first step should be a place to go to. A first step such as "get on the
  bicycle" is done at once by somebody still on it from the last attempt.
