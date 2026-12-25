# 0111: A replay is held to its course

Date: 2026-12-25. Status: accepted. Replaces in part 0014, which said that a
replay is exact only on the same build and physics adapter.

## Context

A recording holds what each player pressed. Played back on the same build it
gives the same world, bit for bit, and digests prove it. On another build, on
another kind of processor or on another physics engine a sum comes out
differently in its last digit, the difference grows, and a minute later the
player drives into a wall that the recording passed by.

Making every sum the same everywhere was not chosen. It would need our own
sines and square roots in every library an adapter uses, among them two
physics engines, and it would still break whenever a rule or a line of code
changed.

## Decision

- **A recording holds marks as well.** Twice a second it notes where each
  player, car and craft is, how it moves and faces, what a player sits in or
  hangs from, their health, stamina and money, and their scenario step.
- **A replay is compared first and held to the mark afterwards.** What is off
  by more than 0.25 m, or a vehicle turned by more than 0.1 radians, is put
  back. What is within that is left alone, so a replay on the same build is
  never touched and stays exact.
- **Digests are still compared before anything is put back.** A replay that
  matches is exact, and one that does not says so.
- **There are now three answers.** The replay matched; or it did not and yet
  kept to the course; or it left the course. It keeps to the course when at
  most one mark in twenty found someone in another vehicle or another state
  than the recording.
- **A recording names the build and the physics adapter it was made with**, so
  a reader can tell whether it ought to match. The same maker and a different
  world is still a fault.
- Recordings in the format before this one still read. They have no marks and
  so are exact or nothing.

## Consequences

- `check_course` records a drive, a walk, a ride, a wingsuit flight and a
  parachute landing and plays them back with other rules or on another
  physics adapter.
- Held to means corrected twice a second. A replay on another build can show
  a small jump, of at most the distance strayed in half a second.
- Only players and what they travel in are held. People on the street,
  animals, the traffic, loose crates and broken fences may come out
  differently.
- A replay on another build is good for watching and for checking that a
  scenario can still be finished. It is no proof that two builds agree.
