# 0732: Drivers differ, turn right on red and keep junctions clear

Date: 2026-12-30. Status: accepted.

## Context

Everybody in traffic kept the same distance, set off alike and waited out every red light, and
a queue beyond a junction filled the junction itself.

## Decision

- Each driver has a manner drawn from their number: how fast they like to go, how close they
  keep, how hard they set off and how long a gap they want before they pull out. Those in a hurry
  tend to all of it at once. `traffic.manners` says how much drivers differ; at 0 they are alike.
- At a red light a driver who turns right stops, looks and goes when nobody comes, as Californian
  law lets them. `traffic.right_on_red` turns that off for places where it is not allowed.
- A driver does not drive into a junction while whoever is last beyond it stands so near that they
  would have to stop in it. After half a minute they take their chance, so that nothing locks.
  `traffic.keeps_clear` turns that off.

## Consequences

- Corners where a sign forbids turning on red are not known, so none forbids it.
- Whoever stands still for good beyond a junction, such as a wreck, does not count: drivers go
  round it.
