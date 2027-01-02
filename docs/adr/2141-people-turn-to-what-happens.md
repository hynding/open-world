# 2141: People turn to what happens near them

Date: 2027-01-02. Status: accepted.

## Context

A car ran into a wall, a bridge came down, hail fell, a goal was scored: whoever stood next to
it walked on with their arms at their sides. Only blows and gas that goes off had anybody run.

## Decision

- There are eight events that people turn to: a blast, a crash, something that comes down, a
  tree that falls, hail, a goal, somebody who is helped, and a theft. `ow-agents` knows how far
  off each is noticed, what somebody does about it and what they say; nothing in it is drawn or
  sent.
- What makes a noise is found by its noise, in `turn_to_noises`: whatever comes to make one of
  these noises later has people turn to it at once. What makes none is told to `Town::turn_to`.
- Everybody is as quick as they are, between 0.1 and 0.8 seconds. Whoever is near starts back,
  holds their hands over their head or before their mouth; whoever is farther off points. For a
  goal and a rescue they cheer and clap. The nearest one says what they think.
- The gestures are seven new kinds of figure. They lie over the walk, so that somebody covers
  their head while they run from the hail.
- People have it on their mind for five minutes, speak of it, and feel it: see 2142.

## Consequences

- The messages of the play have a new version, because there are new kinds of figure.
- The same event is not answered twice within 9 seconds and 45 metres (4 seconds for goals).
- Nobody under a roof turns to anything outside.
- A crash is steel that hits something other than a person with 14 kilojoules or more.
