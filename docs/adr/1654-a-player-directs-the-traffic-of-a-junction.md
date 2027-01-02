# 1654: A player directs the traffic of a junction

Status: accepted
Date: 2027-01-01

## Context

The plan has a player direct traffic. Cars knew only lights, signs and each other.

## Decision

- **The lights of a junction a mission names are out** while it is asked for, and cars take turns.
- **Whoever stands in the middle** holds the street they look along, both ways, and lets the others go.
  The street nearest to where they look counts, as streets seldom run the way somebody happens to
  face and some meet at a narrow angle. After a turn the junction empties for a moment first.
- **Cars come there**: near such a junction the roads are busy whatever the hour, and cars that can
  turn towards it do. A quiet street needs nobody to direct it.
- **Cars pass close beside whoever directs.** A way across the junction that would lead over them
  bends aside, so a left turn cuts the corner.
- **Cars that went through** are counted under whoever stood there.

## Consequences

- At most six junctions are directed at a time.
- A car still brakes for anybody else in its way, so friends had better not all stand there.
