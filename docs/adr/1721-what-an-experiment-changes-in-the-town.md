# 1721: What an experiment changes in the town is a rule or a happening

Status: accepted
Date: 2027-01-01

## Context

Two runs of the town from the same start were the same to the last person, because who is out and
which car turns where is worked out from the place and the hour. Nothing could be said about
chance. Streets could not be shut either, and people walked as fast in a crowd as alone.

## Decision

- `chance.draw` (`ow_rules::ChanceRules`, 0 by default) is mixed into what is drawn for people and
  traffic. At 0 everything is as it was.
- `street.people` (1 by default) multiplies how many people are out.
- `street.crowding` (0 by default) says how much a crowd slows people down, after Weidmann's
  curve from walking speed to people on a square metre. It costs time, and the town without an
  experiment does not pay it.
- A street is shut by the happening `shut` of an experiment: lanes through the circle take no
  vehicle any more, drivers choose another way at the junction before it, and nobody parks there
  or sets out from there. It is not a rule of the game, and nothing tells a player of it.

Three faults came out by counting, and are mended for the game as well:

- Townspeople on a path over a pier walked on the sand beneath it. They now walk on its deck
  (`GroundTiles::walked_on_m`).
- With the lights out, a bus halfway across a junction could wait for a car that waited for the
  bus, for good. Whoever stands for eight seconds within a junction, or before one they were let go
  into, no longer keeps the others waiting.
- Cars that stood within a junction could each wait for the next in a ring. Downtown that made
  all traffic come to rest within about ten minutes, with the lights on. Whoever has stood there for
  fifteen seconds now works their way out past the vehicles that stand across it, never past a
  person or a player's car.

## Consequences

- Recordings made before are played differently where those faults showed.
- People are worked out only near somebody who looks, in an experiment near the places it watches.
